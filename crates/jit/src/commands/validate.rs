//! Validation and status operations

use super::*;
use crate::domain::type_taxonomy::{detect_validation_issues, generate_fixes, ValidationFix};
use crate::domain::EventBody;
use crate::repository_state::{
    MutationIntent, RepositoryAction, RepositoryDeclarations, RepositoryImage,
};
use anyhow::Context;

#[derive(Clone, Copy)]
enum BaseCapturePurpose<'a> {
    Validation,
    /// `planned` holds the precheck targets as the mutation plans them; the
    /// base also reads what their prechecks evaluate.
    Mutation {
        precheck_targets: &'a [IssueId],
        planned: &'a [Issue],
    },
    Repair,
    Archive,
}

/// The issues a capture parsed, each beside the JSON value it decoded from.
pub(crate) type ParsedRecords = (Vec<Issue>, Vec<serde_json::Value>);

/// A capture's [`ParsedRecords`], with the parse failure a validation base
/// reports as a finding; a repair decodes no record.
pub(crate) type ParsedIssues = (
    std::result::Result<Vec<Issue>, crate::repository_state::IssueRecordsError>,
    Vec<serde_json::Value>,
);

/// What a capture's start image already resolved, which the capture hands
/// back instead of resolving again.
#[derive(Default)]
struct KnownBase {
    issues: Option<ParsedIssues>,
    gates: Option<crate::declarations::GateRegistry>,
}

/// A proposed base and the configuration its discovery assembled.
pub(crate) type ProposedBase = (
    crate::repository_state::RepositoryImage,
    std::result::Result<JitConfig, crate::repository_state::ProducerError>,
);

/// A validation base, the configuration its discovery assembled, and the
/// issue records it decoded.
pub(crate) type DecodedBase = (
    crate::repository_state::RepositoryImage,
    std::result::Result<JitConfig, crate::repository_state::ProducerError>,
    ParsedIssues,
);

/// A captured base, its issues, the configuration its discovery assembled, the
/// gate registry discovery resolved from the base, when it resolved one, and
/// the planned issues' documents it derived.
type CapturedBase = (
    crate::repository_state::RepositoryImage,
    ParsedIssues,
    std::result::Result<JitConfig, crate::repository_state::ProducerError>,
    Option<crate::declarations::GateRegistry>,
    super::gate_check::DiscoveredDocuments,
);

/// The `--fix` count and messages and, unless the issue records do not parse,
/// the plan publishing them.
type DerivedFixes = (
    (usize, Vec<String>),
    Option<crate::repository_state::MaterializationPlan>,
);

struct CapturedRepairPlan {
    declarations: crate::repository_state::CapturedRepositoryDeclarations,
    plan: Option<crate::repository_state::MaterializationPlan>,
}

#[derive(Default)]
struct PlannedFixes {
    count: usize,
    messages: Vec<String>,
    intents: Vec<MutationIntent>,
    actions: Vec<RepositoryAction>,
}

impl PlannedFixes {
    fn merge(mut self, other: Self) -> Self {
        self.count += other.count;
        self.messages.extend(other.messages);
        self.intents.extend(other.intents);
        self.actions.extend(other.actions);
        self
    }

    fn skipped(class: &str, error: impl std::fmt::Display) -> Self {
        Self {
            messages: vec![format!("Skipped {class}: {error:#}")],
            ..Self::default()
        }
    }
}

/// Validation operations of a [`CommandExecutor`].
pub struct ValidationOps<'a, S: IssueStore> {
    exec: &'a CommandExecutor<S>,
}

impl<S: IssueStore> CommandExecutor<S> {
    /// The validation family.
    pub fn validation(&self) -> ValidationOps<'_, S> {
        ValidationOps { exec: self }
    }
}

impl<S: IssueStore + crate::storage::RepositoryStateStore> ValidationOps<'_, S> {
    /// Derive all repairs from one capture, publish once, then report the resulting repository.
    ///
    /// A dry run derives through the read driver and publishes nothing.
    pub fn validate_with_fix(
        &self,
        dry_run: bool,
    ) -> Result<(
        usize,
        Vec<String>,
        crate::validation::ValidationReport,
        crate::commands::DivergenceResponse,
    )> {
        let layout = self.exec.require_layout()?;
        let context = production_mutation_context();
        let (count, mut messages) = if dry_run {
            with_read_session(
                self.exec.storage(),
                &layout,
                "validation repair preview",
                |session| {
                    Ok(self
                        .derive_fixes(session, &layout, &context, dry_run)?
                        .map(|(fixes, _)| fixes))
                },
            )?
        } else {
            with_mutation_session(
                self.exec.storage(),
                &layout,
                "validation repair",
                |session| {
                    Ok(
                        match self.derive_fixes(session, &layout, &context, dry_run)? {
                            None => SessionStep::Retry,
                            Some((fixes, Some(plan))) if !plan.delta().actions().is_empty() => {
                                SessionStep::Apply(plan, fixes)
                            }
                            Some((fixes, _)) => SessionStep::Done(fixes),
                        },
                    )
                },
            )?
        };
        messages.push(if dry_run {
            format!("Dry run complete. {count} fixes would be applied.")
        } else if count > 0 {
            format!("Applied {count} fixes")
        } else {
            "No fixes applied".into()
        });
        let (report, divergences) = self.capture_validation_report()?;
        Ok((count, messages, report, divergences))
    }

    /// Every `--fix` repair from one validation capture; `None` is a retryable
    /// conflict.
    fn derive_fixes(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        layout: &crate::repository_state::RepositoryLayout,
        context: &crate::repository_state::MutationContext,
        dry_run: bool,
    ) -> Result<Option<DerivedFixes>> {
        use crate::repository_state::{finalize, MaterializationPlan, RepositoryDelta};
        let Some(captured) = self.capture_validation(session)? else {
            return Ok(None);
        };
        let (Ok(original), Ok(_)) = (&captured.issues, &captured.index) else {
            return Ok(Some(((0, Vec::new()), None)));
        };
        let image = &captured.image;
        let mut projected = original.to_vec();
        let mut fixes = match captured.declarations() {
            Ok(declarations) => {
                let fixes = self
                    .plan_hierarchy_fixes(declarations.config(), &mut projected, dry_run)?
                    .merge(plan_reduction_fixes(&mut projected)?);
                let graph = CapturedGraphEvidence {
                    declarations,
                    plan_content: plan_content_with_issues(
                        image,
                        declarations.config(),
                        &projected,
                    )?,
                    context,
                };
                let readiness = plan_readiness_fixes(original, &mut projected, &graph)?;
                let repairs = match graph.declarations.rules_load_error() {
                    Some(error) => PlannedFixes::skipped(
                        "derived-state repair",
                        format_args!("rules.toml could not be loaded: {error:#}"),
                    ),
                    None => plan_derived_state_fixes(image, context, graph.declarations.borrowed()),
                };
                fixes.merge(readiness).merge(repairs)
            }
            Err(error) => PlannedFixes::skipped(
                "hierarchy fixes, readiness repairs and derived-state repair",
                error,
            )
            .merge(plan_reduction_fixes(&mut projected)?),
        };
        fixes.intents.extend(
            projected
                .into_iter()
                .zip(original.iter())
                .filter(|(issue, before)| issue != *before)
                .map(|(issue, _)| MutationIntent::UpdateIssue {
                    issue: Box::new(issue),
                }),
        );
        let issues = finalize(layout, image, context, &fixes.intents, Some(original))?;
        let mut actions = issues.delta().actions().to_vec();
        for action in fixes.actions {
            if let RepositoryAction::AppendEvents { bytes, .. } = &action {
                if let Some(RepositoryAction::AppendEvents {
                    bytes: existing, ..
                }) = actions
                    .iter_mut()
                    .find(|action| matches!(action, RepositoryAction::AppendEvents { .. }))
                {
                    existing.extend_from_slice(bytes);
                    continue;
                }
            }
            actions.push(action);
        }
        let (count, messages) = (fixes.count, fixes.messages);
        let plan =
            MaterializationPlan::new(image, RepositoryDelta::new(layout, actions)?, context)?;
        Ok(Some(((count, messages), Some(plan))))
    }

    fn plan_hierarchy_fixes(
        &self,
        config: &crate::config::JitConfig,
        projected: &mut [Issue],
        dry_run: bool,
    ) -> Result<PlannedFixes> {
        let mut fixes = PlannedFixes::default();
        let hierarchy = match crate::domain::type_taxonomy::HierarchyConfig::from_declarations(
            &crate::config_manager::namespaces_from_config(config),
        ) {
            Ok(hierarchy) => hierarchy,
            Err(error) => {
                return Ok(PlannedFixes::skipped("hierarchy fixes", error));
            }
        };
        for issue in projected {
            let problems = detect_validation_issues(&hierarchy, &issue.id, &issue.labels);
            for fix in generate_fixes(&problems) {
                let ValidationFix::ReplaceType {
                    issue_id,
                    old_type,
                    new_type,
                } = fix;
                issue
                    .labels
                    .retain(|label| label != &label_utils::type_label(&old_type));
                issue.labels.push(label_utils::type_label(&new_type));
                fixes.messages.push(format!(
                    "{} type '{old_type}' with '{new_type}' for issue {issue_id}",
                    if dry_run { "Would replace" } else { "Replaced" }
                ));
                fixes.count += 1;
                fixes.intents.push(MutationIntent::RecordEvent {
                    phase: 0,
                    event: Box::new(EventBody::draft_issue_updated(
                        issue_id,
                        "issue-update".into(),
                        vec!["labels".into()],
                    )),
                });
            }
        }
        Ok(fixes)
    }

    /// Validate the exact repository through the closed-image pipeline.
    ///
    /// Declaration and rule passes share one validation capture; document references
    /// resolve in separate bounded images under the same session. Every pass
    /// reads captured evidence.
    pub fn validate_silent(&self) -> Result<()> {
        let (failure, rule_report) = self.validate_repository_report()?.into_parts();
        if let Some(error) = failure {
            // Callers render only the outermost message; it carries every cause.
            let message = format!("{error:#}");
            return Err(error.context(message));
        }
        if rule_report.has_errors() {
            let messages = rule_report
                .findings
                .iter()
                .filter(|finding| finding.is_error())
                .map(|finding| format!("[{}] {}", finding.rule, finding.message))
                .collect::<Vec<_>>()
                .join("\n");
            return Err(anyhow!(
                "Validation failed with {} rule error(s):\n{}",
                rule_report.error_count(),
                messages
            ));
        }
        Ok(())
    }
}

fn plan_reduction_fixes(projected: &mut [Issue]) -> Result<PlannedFixes> {
    let mut fixes = PlannedFixes::default();
    for intent in super::dependency::derive_reduced_graph_intents(projected, projected, None)? {
        match intent {
            MutationIntent::UpdateIssue { issue } => {
                if let Some(target) = projected.iter_mut().find(|target| target.id == issue.id) {
                    let removed = target.dependencies.len() - issue.dependencies.len();
                    fixes.count += removed;
                    fixes.messages.push(format!(
                        "Fixed {removed} redundant dependencies in issue {}",
                        issue.short_id()
                    ));
                    *target = *issue;
                }
            }
            event => fixes.intents.push(event),
        }
    }
    Ok(fixes)
}

fn plan_readiness_fixes(
    base: &[Issue],
    projected: &mut [Issue],
    graph: &CapturedGraphEvidence<'_>,
) -> Result<PlannedFixes> {
    let readiness = super::derive_readiness_intents(base, projected, graph, ReadinessScope::All)?;
    let mut fixes = PlannedFixes::default();
    for issue in readiness.intents.iter().filter_map(|intent| match intent {
        MutationIntent::UpdateIssue { issue } => Some(issue),
        _ => None,
    }) {
        let Some(target) = projected.iter_mut().find(|target| target.id == issue.id) else {
            continue;
        };
        fixes.messages.push(format!(
            "  → Transitioning {} to {}",
            issue.short_id(),
            issue.state.as_str()
        ));
        fixes.count += 1;
        *target = (**issue).clone();
    }
    fixes.intents = readiness
        .intents
        .into_iter()
        .filter(|intent| !matches!(intent, MutationIntent::UpdateIssue { .. }))
        .collect();
    if let Some(error) = readiness.error_after_apply {
        fixes.messages.push(format!(
            "Refused readiness repair for {}: {error}",
            error.issue_id().short_id()
        ));
    }
    Ok(fixes)
}

fn plan_derived_state_fixes(
    image: &RepositoryImage,
    context: &crate::repository_state::MutationContext,
    declarations: RepositoryDeclarations<'_>,
) -> PlannedFixes {
    use crate::repository_state::{derive_materialization, MaterializationRequest};
    match derive_materialization(
        image,
        context,
        MaterializationRequest::RepairDerivedState { declarations },
    ) {
        Ok(repair) => {
            let changed = repair
                .delta()
                .actions()
                .iter()
                .filter(|action| !matches!(action, RepositoryAction::CreateDirectory { .. }))
                .map(|action| action.path())
                .collect::<std::collections::BTreeSet<_>>();
            PlannedFixes {
                count: changed.len(),
                messages: changed
                    .into_iter()
                    .map(|path| format!("Repaired derived-state target {path:?}"))
                    .collect(),
                actions: repair.delta().actions().to_vec(),
                ..PlannedFixes::default()
            }
        }
        Err(error) => PlannedFixes::skipped("derived-state repair", error),
    }
}

impl<S: IssueStore + crate::storage::RepositoryStateStore> CommandExecutor<S> {
    /// One bounded capture round of the whole-repository validation base under an
    /// already-held session.
    ///
    /// Returns the captured PRE-overlay base (the caller applies any overlay for
    /// validation and reads it for its own delta), `Ok(None)` on a retryable
    /// read-set conflict, or an error otherwise. `overrides` scopes the closure to
    /// the proposed declarations (so a proposed init/profile state captures what
    /// its passes read); `extra_paths` discovers additional delta targets (init
    /// schema files, profile assets, directories) into the base so a
    /// subsequent `apply` finds each action's captured preimage; `start` is an
    /// image this session's round has already read, which the base grows from.
    /// The base is returned with the configuration its discovery assembled.
    /// Only rule-consumed plan documents enter here; other consuming passes
    /// extend their selected references through [`discover_document_references`].
    /// Sharing one held session lets a caller capture and apply under the same guard.
    pub(crate) fn capture_proposed_base(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        overrides: &std::collections::BTreeMap<
            crate::repository_state::VirtualPath,
            Option<Vec<u8>>,
        >,
        extra_paths: &[crate::repository_state::VirtualPath],
        start: Option<crate::repository_state::RepositoryImage>,
    ) -> Result<Option<ProposedBase>> {
        self.capture_proposed_base_inner(
            session,
            start,
            overrides,
            extra_paths,
            BaseCapturePurpose::Validation,
        )
        .map(|captured| captured.map(|(image, _, config, _, _)| (image, config)))
    }

    /// [`Self::capture_proposed_base`] with the issue records its validation
    /// base decoded, and from `start` with `known`, the records `start`
    /// already decoded.
    pub(crate) fn capture_proposed_base_decoded(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        extra_paths: &[crate::repository_state::VirtualPath],
        start: Option<crate::repository_state::RepositoryImage>,
        known: Option<ParsedIssues>,
    ) -> Result<Option<DecodedBase>> {
        self.capture_proposed_base_known(
            session,
            start,
            &std::collections::BTreeMap::new(),
            extra_paths,
            BaseCapturePurpose::Validation,
            KnownBase {
                issues: known,
                gates: None,
            },
        )
        .map(|captured| captured.map(|(image, records, config, _, _)| (image, config, records)))
    }

    /// The base an issue mutation derives from: the registries, every issue,
    /// the plan documents its transition rules read, and what the prechecks of
    /// `precheck_targets` read.
    pub(crate) fn capture_mutation_base(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        extra_paths: &[crate::repository_state::VirtualPath],
        precheck_targets: &[IssueId],
    ) -> Result<Option<MutationBase>> {
        self.capture_mutation_base_from(session, None, extra_paths, precheck_targets, &[], None)
    }

    /// [`Self::capture_mutation_base`] that also reads what the prechecks of
    /// `planned`, the precheck targets as the mutation plans them, evaluate.
    pub(crate) fn capture_precheck_mutation_base(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        extra_paths: &[crate::repository_state::VirtualPath],
        precheck_targets: &[IssueId],
        planned: &[Issue],
    ) -> Result<Option<MutationBase>> {
        self.capture_mutation_base_from(session, None, extra_paths, precheck_targets, planned, None)
    }

    /// [`Self::capture_mutation_base`] grown from `start`, an image this
    /// session's round has read, whose issues and gate registry `known`
    /// already resolved.
    pub(crate) fn extend_mutation_base(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        start: crate::repository_state::RepositoryImage,
        precheck_targets: &[IssueId],
        known: ParsedRecords,
        gates: crate::declarations::GateRegistry,
    ) -> Result<Option<MutationBase>> {
        self.capture_mutation_base_from(
            session,
            Some(start),
            &[],
            precheck_targets,
            &[],
            Some((known, gates)),
        )
    }

    fn capture_mutation_base_from(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        start: Option<crate::repository_state::RepositoryImage>,
        extra_paths: &[crate::repository_state::VirtualPath],
        precheck_targets: &[IssueId],
        planned: &[Issue],
        known: Option<(ParsedRecords, crate::declarations::GateRegistry)>,
    ) -> Result<Option<MutationBase>> {
        let (known, known_gates) = known.unzip();
        self.capture_proposed_base_known(
            session,
            start,
            &std::collections::BTreeMap::new(),
            extra_paths,
            BaseCapturePurpose::Mutation {
                precheck_targets,
                planned,
            },
            KnownBase {
                issues: known.map(|(issues, values)| (Ok(issues), values)),
                gates: known_gates,
            },
        )
        .and_then(|captured| {
            captured
                .map(|(image, (issues, values), config, gates, documents)| {
                    Ok(MutationBase::new(image, (issues?, values), config, gates)
                        .with_documents(documents))
                })
                .transpose()
        })
    }

    /// Capture the resolved target and lease policy before taking the claims guard.
    /// Extend to the mutation base when `needs_base` holds.
    pub(crate) fn capture_mutation_preflight(
        &self,
        session: &mut (dyn crate::storage::RepositoryMutationSession + '_),
        issue_id: &IssueId,
        needs_base: impl FnOnce(&Issue) -> bool,
    ) -> Result<Option<MutationPreflight>> {
        use crate::repository_state::{CaptureSpec, VirtualPath};

        let record = VirtualPath::issue_record(issue_id);
        let spec = CaptureSpec::new(
            [VirtualPath::CONFIG, record.clone()],
            MUTATION_CAPTURE_BUDGET,
        )?;
        let Some(image) = super::capture_discovering(session, spec, |_, _| Ok(()))? else {
            return Ok(None);
        };
        let candidates = match image.file_bytes(&record)? {
            Some(_) => vec![issue_id.clone()],
            None => Vec::new(),
        };
        let issues = crate::repository_state::parse_issue_records(
            &candidates,
            crate::repository_state::image_issue_bytes(&image),
        )?
        .into_iter()
        .map(|(issue, _)| issue)
        .collect::<Vec<_>>();
        let target_id = super::require_issue_in_capture(&issues, issue_id)?;
        let target = issues
            .into_iter()
            .find(|issue| issue.id == target_id)
            .ok_or_else(|| crate::storage::IssueNotFoundError::new(target_id.clone()))?;
        if !needs_base(&target) {
            return Ok(Some(MutationPreflight {
                image,
                target,
                base: None,
            }));
        }
        self.capture_proposed_base_inner(
            session,
            Some(image),
            &std::collections::BTreeMap::new(),
            &[],
            BaseCapturePurpose::Mutation {
                precheck_targets: std::slice::from_ref(issue_id),
                planned: &[],
            },
        )?
        .map(|(image, (issues, values), config, gates, _)| {
            Ok(MutationPreflight {
                image,
                target,
                base: Some(PreflightBase {
                    issues: issues?,
                    values,
                    config,
                    gates,
                }),
            })
        })
        .transpose()
    }

    /// The base an archive plan reads: the event log's length and tail, with
    /// a listing budget for every directory below the archive roots, and the
    /// configuration its discovery assembled.
    pub(crate) fn capture_archive_base(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    ) -> Result<
        Option<(
            crate::repository_state::RepositoryImage,
            std::result::Result<JitConfig, crate::repository_state::ProducerError>,
        )>,
    > {
        self.capture_proposed_base_inner(
            session,
            None,
            &std::collections::BTreeMap::new(),
            &[],
            BaseCapturePurpose::Archive,
        )
        .map(|captured| captured.map(|(image, _, config, _, _)| (image, config)))
    }

    /// One capture round of the base, from `start` when the caller has read
    /// part of it already.
    ///
    /// The round reads the registries, the event log's committed length and
    /// final-line tail, which determine the append offset, and the caller's
    /// paths (a `mutation` also parses issues strictly); then the closure those
    /// registries plan. Validation and mutation passes also read linked plan
    /// documents; a mutation's precheck targets add prompt files and gate-run
    /// results.
    /// Repair and archive omit these rule-evaluation inputs. The configuration
    /// the closure planning assembled is returned with the image.
    fn capture_proposed_base_inner(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        start: Option<crate::repository_state::RepositoryImage>,
        overrides: &std::collections::BTreeMap<
            crate::repository_state::VirtualPath,
            Option<Vec<u8>>,
        >,
        extra_paths: &[crate::repository_state::VirtualPath],
        purpose: BaseCapturePurpose<'_>,
    ) -> Result<Option<CapturedBase>> {
        self.capture_proposed_base_known(
            session,
            start,
            overrides,
            extra_paths,
            purpose,
            KnownBase::default(),
        )
    }

    /// [`Self::capture_proposed_base_inner`] over `known`, what `start` already
    /// decoded and resolved.
    fn capture_proposed_base_known(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        start: Option<crate::repository_state::RepositoryImage>,
        overrides: &std::collections::BTreeMap<
            crate::repository_state::VirtualPath,
            Option<Vec<u8>>,
        >,
        extra_paths: &[crate::repository_state::VirtualPath],
        purpose: BaseCapturePurpose<'_>,
        known: KnownBase,
    ) -> Result<Option<CapturedBase>> {
        use crate::repository_state::{
            validate_capture_closure, CaptureBudget, CaptureSpec, RepositoryImage, VirtualPath,
        };

        let mutation = matches!(purpose, BaseCapturePurpose::Mutation { .. });
        let (precheck_targets, planned) = match purpose {
            BaseCapturePurpose::Mutation {
                precheck_targets,
                planned,
            } => (precheck_targets, planned),
            _ => (&[][..], &[][..]),
        };
        // An archive rerun enumerates every directory below its existing
        // container destination, so it is allowed a listing per directory an
        // archive of the admitted size can hold rather than the handful a
        // registry scan needs.
        let budget = CaptureBudget {
            max_listings: if matches!(purpose, BaseCapturePurpose::Archive) {
                1 << 16
            } else {
                MUTATION_CAPTURE_BUDGET.max_listings
            },
            ..MUTATION_CAPTURE_BUDGET
        };
        let base = |spec: &mut CaptureSpec| -> Result<()> {
            spec.discover_paths(
                VirtualPath::DECLARATION_FILES
                    .into_iter()
                    .chain([VirtualPath::INDEX])
                    .chain(extra_paths.iter().cloned()),
            )?;
            spec.discover_listings([VirtualPath::ISSUES])?;
            spec.discover_tail(VirtualPath::EVENTS)?;
            Ok(())
        };
        let effective_virtual_path =
            |image: &RepositoryImage, path: &VirtualPath| -> Result<Option<Vec<u8>>> {
                match overrides.get(path) {
                    Some(value) => Ok(value.clone()),
                    None => super::image_virtual_bytes(image, path),
                }
            };
        let KnownBase {
            mut issues,
            gates: known_gates,
        } = known;
        let mut resolved_gates = start
            .as_ref()
            .zip(known_gates)
            .map(|(image, gates)| (image.token(), gates));
        let mut documents = super::gate_check::DiscoveredDocuments::default();
        let mut configuration = super::ConfigurationParse::new(|image: &RepositoryImage| {
            effective_configuration(image, overrides)
        });
        let mut add_base = start.is_some();
        let mut discover = |image: &RepositoryImage, spec: &mut CaptureSpec| -> Result<()> {
            if add_base {
                add_base = false;
                base(spec)?;
                if spec != image.capture_spec() {
                    return Ok(());
                }
            }
            // Closure planning is best-effort: a malformed registry cannot fail
            // the capture, because validation itself is the authority that
            // reports it. A bad config/listing/rules yields a conservative closure
            // (its projection, item-kind, issue, and schema entries drop out),
            // and the subsequent validation report surfaces the parse
            // error as a finding.
            let (config, default_schemas) = configuration.parse_or_default(image);
            let issue_ids =
                crate::repository_state::overlaid_issue_ids(image, overrides).unwrap_or_default();
            let rules = effective_virtual_path(image, &VirtualPath::RULES)?;
            // The memoized outcome: a parse failure plans no schema paths, and
            // the declaration parse reads the same failure to report it. Bytes
            // that do not decode fail the capture.
            let schema_requests =
                match crate::repository_state::schema_requests_of(image, rules.as_deref()) {
                    Err(crate::repository_state::ProducerError::RuleConfig(
                        error @ crate::declarations::rules::RuleConfigError::Utf8(_),
                    )) => return Err(error.into()),
                    outcome => outcome.unwrap_or_default(),
                };
            let closure = validate_capture_closure(
                image.layout(),
                config,
                &issue_ids,
                schema_requests.as_deref(),
                default_schemas.as_deref().map_err(Clone::clone)?,
            )?;
            let read = image.capture_spec();
            let closure_read = closure.paths.iter().all(|path| read.contains_path(path))
                && closure
                    .listings
                    .iter()
                    .all(|listing| read.listings().contains(listing));
            spec.discover_paths(closure.paths)?;
            spec.discover_listings(closure.listings)?;
            if !closure_read {
                return Ok(());
            }
            let gates = (!precheck_targets.is_empty() || !planned.is_empty())
                .then(|| match &resolved_gates {
                    Some((token, gates)) if *token == image.token() => Ok(gates.clone()),
                    _ => crate::repository_state::captured_gates(image),
                })
                .transpose()?;
            resolved_gates = gates.clone().map(|gates| (image.token(), gates));
            if issues.is_none() {
                // A mutation derives from exactly these issues, so they are
                // parsed once, with the strict reader, and handed back with the
                // image. Validation parses the overlaid set leniently and reports
                // defects as findings. Both keep each record's JSON value, which
                // record fidelity judges. Repair derives from the declarations
                // alone and decodes no record.
                let (parsed, values) = if mutation {
                    let (issues, values) =
                        super::captured_active_records(image)?.into_iter().unzip();
                    (Ok(issues), values)
                } else if matches!(purpose, BaseCapturePurpose::Repair) {
                    (Ok(Vec::new()), Vec::new())
                } else {
                    // Effective bytes: the override (create/replace or proposed
                    // absence) when present, otherwise the captured base bytes.
                    let base_bytes = crate::repository_state::image_issue_bytes(image);
                    match crate::repository_state::parse_issue_records(&issue_ids, |path| {
                        match overrides.get(path) {
                            Some(value) => Ok(value.as_deref()),
                            None => base_bytes(path),
                        }
                    }) {
                        Ok(records) => {
                            let (issues, values) = records.into_iter().unzip();
                            (Ok(issues), values)
                        }
                        Err(error) if matches!(purpose, BaseCapturePurpose::Validation) => {
                            (Err(error), Vec::new())
                        }
                        Err(error) => return Err(error.into()),
                    }
                };
                if matches!(
                    purpose,
                    BaseCapturePurpose::Validation | BaseCapturePurpose::Mutation { .. }
                ) {
                    discover_issue_closure(
                        image,
                        spec,
                        parsed.as_deref().unwrap_or_default(),
                        config,
                        gates.as_ref(),
                        precheck_targets,
                    )?;
                }
                issues = Some((parsed, values));
            }
            if let (Some(gates), Some((Ok(parsed), _))) = (&gates, &issues) {
                planned.iter().try_for_each(|issue| {
                    super::gate_check::discover_gate_inputs(
                        image,
                        spec,
                        &mut documents,
                        issue,
                        parsed,
                        &super::precheck_gates(issue, gates),
                        config,
                    )
                })?;
            }
            Ok(())
        };
        let image = match start {
            Some(image) => super::grow_discovering(session, image, &mut discover)?,
            None => {
                let mut spec = CaptureSpec::new([], budget)?;
                base(&mut spec)?;
                super::capture_discovering(session, spec, &mut discover)?
            }
        };
        Ok(image.zip(issues).map(|(image, issues)| {
            let config = configuration.into_config(&image);
            let gates = resolved_gates
                .filter(|(token, _)| *token == image.token())
                .map(|(_, gates)| gates);
            (image, issues, config, gates, documents)
        }))
    }
}

impl<S: IssueStore + crate::storage::RepositoryStateStore> ValidationOps<'_, S> {
    /// Capture the validation image and compute its whole-repository report.
    pub fn validate_repository_report(&self) -> Result<crate::validation::ValidationReport> {
        Ok(self.capture_validation_report()?.0)
    }

    /// Validate and derive advisory hierarchy divergences from one captured image.
    pub fn validate_repository_report_with_divergences(
        &self,
    ) -> Result<(
        crate::validation::ValidationReport,
        crate::commands::DivergenceResponse,
    )> {
        self.capture_validation_report()
    }

    fn capture_validation_report(
        &self,
    ) -> Result<(
        crate::validation::ValidationReport,
        crate::commands::DivergenceResponse,
    )> {
        let layout = self.exec.require_layout()?;
        let has_relocated_checkout = self
            .exec
            .require_worktree_paths()?
            .checkout_git_dir()
            .is_some();
        with_read_session(
            self.exec.storage(),
            &layout,
            "repository validation",
            |session| {
                let Some(captured) = self.capture_validation(session)? else {
                    return Ok(None);
                };
                let issues = captured.issues.as_deref().unwrap_or_default();
                let divergences = captured
                    .declarations()
                    .map_err(anyhow::Error::from)
                    .and_then(|declarations| captured_divergences(issues, declarations.config()))
                    .unwrap_or_else(|_| crate::commands::DivergenceResponse::new(Vec::new()));
                let Some(document_references) =
                    capture_document_reference_validation(session, issues, has_relocated_checkout)?
                else {
                    return Ok(None);
                };
                let Some(gate_run_references) = capture_gate_run_reference_validation(
                    session,
                    captured_gate_run_residence(&captured),
                    issues,
                )?
                else {
                    return Ok(None);
                };
                let Some(record_fidelity) = capture_record_fidelity_validation(session, &captured)?
                else {
                    return Ok(None);
                };
                let report = crate::validation::report(
                    &captured,
                    &crate::validation::ReportInputs {
                        document_references,
                        gate_run_references,
                        now: chrono::Utc::now(),
                        history: Some(crate::validation::HistoryVerdicts { record_fidelity }),
                    },
                );
                Ok(Some((report, divergences)))
            },
        )
    }

    /// Repair declaration-derived targets for `jit recover`, without decoding issue records.
    pub(crate) fn repair_derived_state(&self, dry_run: bool) -> Result<(usize, Vec<String>)> {
        use crate::repository_state::RepositoryAction;

        let layout = self.exec.require_layout()?;
        let context = production_mutation_context();
        with_mutation_session(
            self.exec.storage(),
            &layout,
            "derived-state repair",
            |session| {
                let Some(derived) = self.capture_repair_plan(session, &context)? else {
                    return Ok(SessionStep::Retry);
                };
                let mut captured = derived.map_err(|error| {
                    crate::errors::ValidationFailedError::new(format!("{error:#}"))
                })?;
                if let Some(error) = captured.declarations.take_rules_load_error() {
                    return Err(
                        crate::errors::ValidationFailedError::new(format!("{error:#}")).into(),
                    );
                }
                let plan = captured.plan.ok_or_else(|| {
                    anyhow!("derived-state repair has no plan for loadable declarations")
                })?;
                // One message per changed owned target. Include mode-only drift: a
                // target can have correct bytes but the wrong mode, and treating that
                // delta as empty would skip repair.
                let changed = plan
                    .delta()
                    .actions()
                    .iter()
                    .filter_map(|action| match action {
                        RepositoryAction::WriteFile { path, .. }
                        | RepositoryAction::DeleteFile { path, .. }
                        | RepositoryAction::SetMode { path, .. } => Some(path),
                        RepositoryAction::AppendEvents { .. } => Some(action.path()),
                        RepositoryAction::CreateDirectory { .. } => None,
                    })
                    .collect::<std::collections::BTreeSet<_>>();
                let messages = changed
                    .into_iter()
                    .map(|path| format!("Repaired derived-state target {path:?}"))
                    .collect::<Vec<_>>();
                if messages.is_empty() {
                    return Ok(SessionStep::Done((0, Vec::new())));
                }
                if dry_run {
                    return Ok(SessionStep::Done((messages.len(), messages)));
                }
                Ok(SessionStep::Apply(plan, (messages.len(), messages)))
            },
        )
    }

    /// Compute a report without history, resolving only `selection`'s documents.
    pub fn selection_report(
        &self,
        selection: &crate::validation::report::Selection,
    ) -> Result<crate::validation::ValidationReport> {
        let layout = self.exec.require_layout()?;
        let has_relocated_checkout = self
            .exec
            .require_worktree_paths()?
            .checkout_git_dir()
            .is_some();
        with_read_session(
            self.exec.storage(),
            &layout,
            "repository validation",
            |session| {
                let Some(captured) = self.capture_validation(session)? else {
                    return Ok(None);
                };
                // Selection retains authority over structural and lookup faults.
                let issues = match (captured.issues.as_ref(), captured.declarations()) {
                    (Ok(issues), Ok(declarations)) => {
                        let records = crate::domain::queries::IndexedIssues::new(
                            std::sync::Arc::clone(issues),
                        );
                        selection
                            .validation_issues(&records, &declarations.config().templates)
                            .unwrap_or_default()
                            .into_iter()
                            .cloned()
                            .collect::<Vec<_>>()
                    }
                    _ => Vec::new(),
                };
                let Some(document_references) = capture_document_reference_validation(
                    session,
                    &issues,
                    has_relocated_checkout,
                )?
                else {
                    return Ok(None);
                };
                let Some(gate_run_references) = capture_gate_run_reference_validation(
                    session,
                    captured_gate_run_residence(&captured),
                    &issues,
                )?
                else {
                    return Ok(None);
                };
                Ok(Some(crate::validation::report(
                    &captured,
                    &crate::validation::ReportInputs {
                        document_references,
                        gate_run_references,
                        now: chrono::Utc::now(),
                        history: None,
                    },
                )))
            },
        )
    }

    /// Capture the whole-repository validation base with the issue records and
    /// configuration its closure planning parsed.
    pub(super) fn capture_validation(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    ) -> Result<Option<crate::validation::CapturedValidation<'static>>> {
        Ok(self
            .exec
            .capture_proposed_base_inner(
                session,
                None,
                &std::collections::BTreeMap::new(),
                &[],
                BaseCapturePurpose::Validation,
            )?
            .map(|(image, (issues, values), config, _, _)| {
                crate::validation::CapturedValidation::with_records(
                    image,
                    issues.map_err(anyhow::Error::from),
                    values,
                    config,
                )
            }))
    }

    /// Capture the repository's own validation closure: its registries, its
    /// event log, and the paths they plan, with the declarations its
    /// discovery's configuration assembly yields.
    pub(super) fn capture_repair_base(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    ) -> Result<
        Option<(
            crate::repository_state::RepositoryImage,
            std::result::Result<
                crate::repository_state::CapturedRepositoryDeclarations,
                crate::repository_state::DeclarationParseError,
            >,
        )>,
    > {
        Ok(self
            .exec
            .capture_proposed_base_inner(
                session,
                None,
                &std::collections::BTreeMap::new(),
                &[],
                BaseCapturePurpose::Repair,
            )?
            .map(|(image, _, config, _, _)| {
                let declarations =
                    crate::repository_state::validation_declarations_with_config(&image, config);
                (image, declarations)
            }))
    }

    /// Capture the repair base and derive its exact repair plan.
    ///
    /// Repair derives from the declarations alone, so it restores what the
    /// repository declares and never a profile-owned target. The inner `Err` is a
    /// declaration or materialization failure.
    fn capture_repair_plan(
        &self,
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
        context: &crate::repository_state::MutationContext,
    ) -> Result<Option<Result<CapturedRepairPlan>>> {
        use crate::repository_state::{derive_materialization, MaterializationRequest};

        let Some((image, declarations)) = self.capture_repair_base(session)? else {
            return Ok(None);
        };
        let declarations = match declarations {
            Ok(declarations) => declarations,
            Err(error) => {
                return Ok(Some(Err(
                    anyhow!(error).context("declaration validation pass")
                )))
            }
        };
        let plan = declarations
            .rules_loaded()
            .then(|| {
                derive_materialization(
                    &image,
                    context,
                    MaterializationRequest::RepairDerivedState {
                        declarations: declarations.borrowed(),
                    },
                )
            })
            .transpose();
        Ok(Some(match plan {
            Ok(plan) => Ok(CapturedRepairPlan { declarations, plan }),
            Err(error) => Err(anyhow!(error).context("derived-materialization validation pass")),
        }))
    }
}

fn captured_divergences(
    issues: &[Issue],
    config: &JitConfig,
) -> Result<crate::commands::DivergenceResponse> {
    use crate::commands::DivergenceResponse;
    use crate::domain::type_taxonomy::HierarchyConfig;

    let namespaces = crate::config_manager::namespaces_from_config(config);
    let hierarchy = HierarchyConfig::from_declarations(&namespaces)?;
    Ok(DivergenceResponse::from_issues(issues, &hierarchy))
}

/// The parse of the configuration of `image` overlaid with `overrides`.
fn effective_configuration(
    image: &crate::repository_state::RepositoryImage,
    overrides: &std::collections::BTreeMap<crate::repository_state::VirtualPath, Option<Vec<u8>>>,
) -> std::result::Result<
    std::sync::Arc<crate::declarations::ParsedConfiguration>,
    crate::repository_state::ProducerError,
> {
    crate::repository_state::configuration_overlaid(image, |path| {
        overrides.get(path).map(Option::as_deref)
    })
}

/// Add what the captured `issues` name to `spec`: the plan documents, and each
/// precheck target's prompt files and, when one of its precheck gates consumes
/// run history, the runs its required gates' states name.
fn discover_issue_closure(
    image: &crate::repository_state::RepositoryImage,
    spec: &mut crate::repository_state::CaptureSpec,
    issues: &[Issue],
    config: &JitConfig,
    gates: Option<&crate::declarations::GateRegistry>,
    precheck_targets: &[IssueId],
) -> Result<()> {
    use crate::declarations::{GateChecker, GateMode, GateStage};

    spec.discover_paths(plan_document_paths(issues, config)?)?;
    let Some(gates) = gates else {
        return Ok(());
    };
    let ids = crate::domain::queries::IdIndex::new(issues);
    precheck_targets.iter().try_for_each(|target| {
        let issue = ids
            .get(issues, target)
            .ok_or_else(|| crate::storage::IssueNotFoundError::new(target.clone()))?;
        let automated = issue
            .gates_required
            .iter()
            .filter_map(|key| gates.gates.get(key))
            .filter(|gate| gate.stage == GateStage::Precheck && gate.mode == GateMode::Auto)
            .filter_map(|gate| gate.checker.as_ref())
            .collect::<Vec<_>>();
        spec.discover_paths(
            automated
                .iter()
                .filter_map(|checker| match checker {
                    GateChecker::Exec {
                        pass_context: true,
                        prompt_file: Some(path),
                        ..
                    } => Some(path),
                    _ => None,
                })
                .map(|path| {
                    image
                        .layout()
                        .classify_repository_relative(path)
                        .map_err(|_| {
                            anyhow!("prompt_file '{}' resolves outside the repository", path)
                        })
                })
                .collect::<Result<Vec<_>>>()?,
        )?;
        if automated
            .iter()
            .any(|checker| super::checker_consumes_run_history(checker))
        {
            spec.discover_paths(
                super::named_gate_run_records(issue)
                    .map(|(_, _, path)| path)
                    .collect::<Vec<_>>(),
            )?;
        }
        Ok(())
    })
}

/// Capture budget for mutation bases and preflights.
pub(super) const MUTATION_CAPTURE_BUDGET: crate::repository_state::CaptureBudget =
    crate::repository_state::CaptureBudget {
        max_listings: 256,
        max_bytes: super::CAPTURE_MAX_BYTES,
        max_depth: 32,
    };

/// Capture budget for the record-fidelity pass, which lists one gate-run
/// directory per issue; the byte limit bounds its growth.
const RECORD_FIDELITY_CAPTURE_BUDGET: crate::repository_state::CaptureBudget =
    crate::repository_state::CaptureBudget {
        max_listings: 65_536,
        ..MUTATION_CAPTURE_BUDGET
    };

/// The base an issue mutation derives from, from
/// [`CommandExecutor::capture_mutation_base`].
pub(crate) struct MutationBase {
    /// Registries, issues, and the plan documents transition rules read.
    pub(crate) image: crate::repository_state::RepositoryImage,
    /// Every issue the listing in `image` states, sorted by id.
    pub(crate) issues: Vec<Issue>,
    /// The JSON value each of `issues` decoded from, in order.
    pub(crate) values: Vec<serde_json::Value>,
    declarations: crate::repository_state::DeferredDeclarations,
    documents: super::gate_check::DiscoveredDocuments,
}

impl MutationBase {
    /// The base over `image` and its `issues`, with `config`, the
    /// configuration assembled from `image`, and `gates`, the registry
    /// discovery resolved from it.
    pub(crate) fn new(
        image: crate::repository_state::RepositoryImage,
        (issues, values): (Vec<Issue>, Vec<serde_json::Value>),
        config: std::result::Result<JitConfig, crate::repository_state::ProducerError>,
        gates: Option<crate::declarations::GateRegistry>,
    ) -> Self {
        Self {
            image,
            issues,
            values,
            declarations: crate::repository_state::DeferredDeclarations::new(
                crate::repository_state::declarations_seeded,
                Some(config),
            )
            .with_gates(gates.map(Ok)),
            documents: super::gate_check::DiscoveredDocuments::default(),
        }
    }

    /// This base over `documents`, the planned issues' document sets discovery
    /// derived from `image`.
    fn with_documents(self, documents: super::gate_check::DiscoveredDocuments) -> Self {
        Self { documents, ..self }
    }

    /// The documents discovery derived from `image` for its planned issues.
    pub(crate) fn documents(&self) -> &super::gate_check::DiscoveredDocuments {
        &self.documents
    }

    /// The declarations of `image`, from its [`DeferredDeclarations`].
    ///
    /// [`DeferredDeclarations`]: crate::repository_state::DeferredDeclarations
    pub(crate) fn declarations(
        &self,
    ) -> std::result::Result<
        &crate::repository_state::CapturedRepositoryDeclarations,
        std::sync::Arc<crate::repository_state::DeclarationParseError>,
    > {
        self.declarations.get(&self.image)
    }
}

/// The lease inputs and target issue a mutation reads before taking the claims
/// guard, from [`CommandExecutor::capture_mutation_preflight`].
pub(crate) struct MutationPreflight {
    /// Configuration and candidate issue, or the full mutation base
    /// when `base` is present.
    pub(crate) image: crate::repository_state::RepositoryImage,
    /// The issue the request names.
    pub(crate) target: Issue,
    /// What the base discovery read, when the preflight grew to the full base.
    pub(crate) base: Option<PreflightBase>,
}

/// The parts of a mutation base a grown preflight carries beside its image.
pub(crate) struct PreflightBase {
    /// Every listed issue.
    pub(crate) issues: Vec<Issue>,
    /// The JSON value each of `issues` decoded from, in order.
    pub(crate) values: Vec<serde_json::Value>,
    /// The configuration the base discovery assembled from the image.
    pub(crate) config: std::result::Result<JitConfig, crate::repository_state::ProducerError>,
    /// The gate registry the base discovery resolved from the image.
    pub(crate) gates: Option<crate::declarations::GateRegistry>,
}

/// Request only the references a consuming pass selects.
pub(super) fn discover_document_references<'a>(
    documents: impl IntoIterator<Item = &'a crate::domain::DocumentReference>,
    spec: &mut crate::repository_state::CaptureSpec,
) -> Result<()> {
    documents.into_iter().try_for_each(|document| {
        let requests = crate::document::DocumentReferenceRequests::for_reference(document)?;
        spec.discover_paths(requests.worktree().cloned())?;
        let (revision, path) = requests.pinned();
        Ok(spec.discover_pinned(revision, path)?)
    })
}

/// Request the kind of each record [`required_gate_run_records`] names, the
/// evidence [`gate_run_reference_findings`] reads.
///
/// [`required_gate_run_records`]: crate::validation::repository::required_gate_run_records
/// [`gate_run_reference_findings`]: crate::validation::repository::gate_run_reference_findings
pub(super) fn discover_gate_run_references<'a>(
    residence: crate::config::RecordResidence,
    issues: impl IntoIterator<Item = &'a Issue>,
    spec: &mut crate::repository_state::CaptureSpec,
) -> Result<()> {
    Ok(spec.discover_kinds(
        crate::validation::repository::required_gate_run_records(residence, issues)
            .map(|(_, _, _, path)| path),
    )?)
}

/// Where `captured`'s configuration puts gate run records; repository data
/// when the configuration does not load, which validation reports itself.
fn captured_gate_run_residence(
    captured: &crate::validation::CapturedValidation<'_>,
) -> crate::config::RecordResidence {
    captured
        .declarations()
        .map(|declarations| declarations.config().gate_run_records())
        .unwrap_or_default()
}

/// Judge the latest run each gate state of `issues` names from one capture of
/// those records' kinds, capturing nothing when no record is required. `None`
/// restarts the enclosing capture after a read conflict.
fn capture_gate_run_reference_validation(
    session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    residence: crate::config::RecordResidence,
    issues: &[Issue],
) -> Result<Option<Vec<crate::validation::report::ReportFinding>>> {
    let mut spec = crate::repository_state::CaptureSpec::new([], MUTATION_CAPTURE_BUDGET)?;
    discover_gate_run_references(residence, issues, &mut spec)?;
    if spec.paths().next().is_none() {
        return Ok(Some(Vec::new()));
    }
    super::capture_or_retry(session.capture(spec))?
        .map(|image| {
            crate::validation::repository::gate_run_reference_findings(&image, residence, issues)
        })
        .transpose()
}

/// Resolve each reference without retaining the other references' bytes.
/// `None` restarts the enclosing capture after a read conflict.
fn capture_document_reference_validation(
    session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    issues: &[Issue],
    has_relocated_checkout: bool,
) -> Result<Option<Vec<crate::validation::report::ReportFinding>>> {
    use crate::repository_state::CaptureSpec;

    let mut findings = Vec::new();
    for issue in issues {
        for document in &issue.documents {
            let mut spec = CaptureSpec::new([], MUTATION_CAPTURE_BUDGET)?;
            discover_document_references(std::iter::once(document), &mut spec)?;
            let Some(image) = super::capture_or_retry(session.capture(spec))? else {
                return Ok(None);
            };
            findings.extend(crate::validation::repository::document_reference_findings(
                &image,
                [(issue, document)],
                has_relocated_checkout,
            )?);
        }
    }
    Ok(Some(findings))
}

/// Whether the stored records of `records` and `events`, the event log,
/// reproduce what the writer would publish for `captured`.
fn record_fidelity_verdict(
    captured: &crate::validation::CapturedValidation<'_>,
    records: &crate::repository_state::RepositoryImage,
    events: Option<&[u8]>,
) -> Result<std::result::Result<(), String>> {
    let drift = crate::validation::record_fidelity::record_drift(captured, records, events)?;
    Ok(match drift.is_empty() {
        true => Ok(()),
        false => Err(format!(
            "{} stored record(s) do not reproduce what the writer would publish:\n  {}",
            drift.len(),
            drift.join("\n  ")
        )),
    })
}

/// The event log whole-repository validation judges, read in the session
/// that captured the image it judges.
#[derive(Debug, Clone)]
pub(crate) struct RepositoryHistory {
    events: Option<std::sync::Arc<[u8]>>,
}

impl RepositoryHistory {
    /// Read the event log through `session`.
    pub(crate) fn read(
        session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    ) -> Result<Self> {
        Ok(Self {
            events: session.read_history_log()?.map(std::sync::Arc::from),
        })
    }
}

/// Add whole-repository evidence to `spec`: every gate-run, verdict and
/// archive-evidence record, and every document reference and named latest
/// run of `issues` validation requires under `residence`.
pub(super) fn discover_repository_history(
    image: &crate::repository_state::RepositoryImage,
    spec: &mut crate::repository_state::CaptureSpec,
    issues: &[Issue],
    residence: crate::config::RecordResidence,
) -> Result<()> {
    spec.widen_budget(RECORD_FIDELITY_CAPTURE_BUDGET);
    super::discover_gate_records(image, spec)?;
    discover_archive_evidence_records(image, spec)?;
    discover_gate_run_references(residence, issues, spec)?;
    discover_document_references(issues.iter().flat_map(|issue| &issue.documents), spec)
}

/// The history verdicts of `captured`, whose image also holds what
/// [`discover_repository_history`] requests, judged against `history`.
pub(crate) fn history_verdicts(
    captured: &crate::validation::CapturedValidation<'_>,
    history: &RepositoryHistory,
) -> Result<crate::validation::HistoryVerdicts> {
    Ok(crate::validation::HistoryVerdicts {
        record_fidelity: record_fidelity_verdict(
            captured,
            &captured.image,
            history.events.as_deref(),
        )?,
    })
}

/// Capture every gate-run, verdict and archive-evidence record, read the whole
/// event log, and judge the stored records against `captured`.
/// Whole-repository validation pays these reads; no other capture does.
fn capture_record_fidelity_validation(
    session: &mut (dyn crate::storage::RepositoryReadSession + '_),
    captured: &crate::validation::CapturedValidation<'_>,
) -> Result<Option<std::result::Result<(), String>>> {
    let spec = crate::repository_state::CaptureSpec::new([], RECORD_FIDELITY_CAPTURE_BUDGET)?;
    let Some(records) = super::capture_discovering(session, spec, |image, spec| {
        super::discover_gate_records(image, spec)?;
        discover_archive_evidence_records(image, spec)
    })?
    else {
        return Ok(None);
    };
    let events = session.read_history_log()?;
    Ok(Some(record_fidelity_verdict(
        captured,
        &records,
        events.as_deref(),
    )?))
}

fn discover_archive_evidence_records(
    image: &crate::repository_state::RepositoryImage,
    spec: &mut crate::repository_state::CaptureSpec,
) -> Result<()> {
    use crate::repository_state::{RepositoryEntry, VirtualPath};

    let root = VirtualPath::ARCHIVE_EVIDENCE;
    spec.discover_paths([root.clone()])?;
    spec.discover_listing(root.clone())?;
    for (directory, listing) in image.directory_listings().iter().filter(|(path, _)| {
        path.root_class() == root.root_class()
            && (path == &&root
                || path.relative().as_path().parent() == Some(root.relative().as_path()))
    }) {
        let paths = listing
            .names()
            .iter()
            .filter(|name| directory == &root || name.ends_with(".json"))
            .map(|name| VirtualPath::data(directory.relative().as_path().join(name)))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        spec.discover_paths(paths)?;
    }
    spec.discover_listings(image.entries().iter().filter_map(|(path, entry)| {
        (path.root_class() == root.root_class()
            && path.relative().as_path().parent() == Some(root.relative().as_path())
            && matches!(entry, RepositoryEntry::Directory { .. }))
        .then_some(path.clone())
    }))?;
    Ok(())
}

/// Each breakable container's linked plan-document path.
pub(super) fn plan_document_paths(
    issues: &[Issue],
    config: &JitConfig,
) -> Result<Vec<crate::repository_state::VirtualPath>> {
    let by_id = issues.iter().map(|issue| (&issue.id, issue)).collect();
    issues
        .iter()
        .filter_map(|issue| crate::templates::plan_document_ref(issue, &by_id, &config.templates))
        .map(|plan| Ok(crate::repository_state::VirtualPath::from_repository_relative(&plan.path)?))
        .collect()
}

/// Plan content for the image's complete issue set under `config`, the
/// image's own configuration. Its closure holds every path
/// [`plan_document_paths`] derives.
pub(crate) fn plan_content_with_issues(
    image: &crate::repository_state::RepositoryImage,
    config: &crate::config::JitConfig,
    issues: &[Issue],
) -> Result<std::collections::HashMap<IssueId, String>> {
    crate::validation::repository::plan_content(
        &|path| super::image_repo_bytes(image, path),
        issues,
        issues,
        &config.templates,
    )
}

impl<S: IssueStore> ValidationOps<'_, S> {
    pub fn get_status(&self) -> Result<StatusSummary> {
        let issues = self.exec.storage.list_issues()?;
        let resolved = crate::domain::queries::build_issue_map(&issues);

        let backlog = issues.iter().filter(|i| i.state == State::Backlog).count();
        let ready = issues.iter().filter(|i| i.state == State::Ready).count();
        let in_progress = issues
            .iter()
            .filter(|i| i.state == State::InProgress)
            .count();
        let gated = issues.iter().filter(|i| i.state == State::Gated).count();
        let done = issues.iter().filter(|i| i.state == State::Done).count();
        let rejected = issues.iter().filter(|i| i.state == State::Rejected).count();
        let blocked = issues.iter().filter(|i| i.is_blocked(&resolved)).count();

        Ok(StatusSummary {
            backlog,
            ready,
            in_progress,
            done,
            rejected,
            blocked,
            gated,
            total: issues.len(),
        })
    }

    /// Validate that the branch still sits on top of `origin/main`.
    ///
    /// Compares the merge-base of HEAD and `origin/main` against the
    /// `origin/main` commit: they agree exactly when `origin/main` is an
    /// ancestor of HEAD. This is git branch drift, a concern separate from the
    /// membership-label-vs-DAG divergence that `jit query divergence` reports.
    ///
    /// # Returns
    /// Ok(()) when the branch is up-to-date, Err naming both commits and the
    /// rebase that reconciles them when it has drifted.
    pub fn validate_branch_drift(&self) -> Result<()> {
        use crate::storage::git::BaseComparison;

        let checkout = self
            .exec
            .require_worktree_paths()?
            .code_checkout()
            .context("branch drift validation requires a git repository")?;
        match checkout.compare_with_base("origin/main")? {
            BaseComparison::BaseUnresolved => {
                anyhow::bail!("origin/main does not resolve to a commit")
            }
            BaseComparison::NoMergeBase => {
                anyhow::bail!("HEAD shares no history with origin/main")
            }
            BaseComparison::Compared {
                merge_base,
                base_commit,
            } if merge_base != base_commit => {
                anyhow::bail!(
                    "Branch has diverged from origin/main\n\
                     Merge base: {}\n\
                     Main commit: {}\n\
                     Fix: git rebase origin/main",
                    merge_base.as_str(),
                    base_commit.as_str()
                )
            }
            BaseComparison::Compared { .. } => Ok(()),
        }
    }

    /// Validate all active leases are consistent and not stale.
    ///
    /// Checks every lease record for:
    /// - Expired leases (TTL exceeded)
    /// - Leases referencing non-existent worktrees
    /// - Leases referencing non-existent issues
    ///
    /// # Returns
    /// Vector of invalid lease descriptions with fix suggestions
    pub fn validate_leases(&self) -> Result<Vec<String>> {
        use crate::storage::claim_coordinator::read_leases;
        use chrono::Utc;
        use std::collections::HashSet;

        let leases = read_leases(self.exec.require_worktree_paths()?)?;

        let mut invalid_leases = Vec::new();
        let now = Utc::now();
        let recorded_worktrees = if leases.is_empty() {
            HashSet::new()
        } else {
            recorded_worktree_ids(self.exec.require_worktree_paths()?)?
        };

        for lease in &leases {
            // Check if lease has expired
            if lease.is_expired(now) {
                if let Some(expires_at) = lease.expires_at {
                    let duration = now.signed_duration_since(expires_at);
                    invalid_leases.push(format!(
                        "Lease {} (Issue {}): Expired {} ago\n  Fix: jit claim release {}",
                        lease.lease_id,
                        lease.issue_id.short_id(),
                        format_duration(duration),
                        lease.issue_id.short_id()
                    ));
                    continue;
                }
            }

            // Check if worktree still exists
            if !recorded_worktrees.contains(&lease.worktree_id) {
                invalid_leases.push(format!(
                    "Lease {} (Issue {}): Worktree {} no longer exists\n  Fix: {}",
                    lease.lease_id,
                    lease.issue_id.short_id(),
                    lease.worktree_id,
                    force_evict_remedy(lease)
                ));
                continue;
            }

            // Check if issue still exists (use storage layer for proper resolution)
            if self.exec.storage.load_issue(&lease.issue_id).is_err() {
                invalid_leases.push(format!(
                    "Lease {} (Issue {}): Issue no longer exists\n  Fix: {}",
                    lease.lease_id,
                    lease.issue_id.short_id(),
                    force_evict_remedy(lease)
                ));
            }
        }

        Ok(invalid_leases)
    }
}

/// The command that evicts `lease`; it resolves the issue among stored leases,
/// so it also reaches a lease whose issue was deleted.
fn force_evict_remedy(lease: &crate::storage::claim_coordinator::Lease) -> String {
    format!(
        "jit claim force-evict {} --reason \"<reason>\"",
        lease.issue_id.short_id()
    )
}

/// Format duration in human-readable form
fn format_duration(duration: chrono::Duration) -> String {
    let secs = duration.num_seconds();
    if secs < 60 {
        if secs == 1 {
            "1 second".to_string()
        } else {
            format!("{} seconds", secs)
        }
    } else if secs < 3600 {
        let mins = secs / 60;
        if mins == 1 {
            "1 minute".to_string()
        } else {
            format!("{} minutes", mins)
        }
    } else if secs < 86400 {
        let hours = secs / 3600;
        if hours == 1 {
            "1 hour".to_string()
        } else {
            format!("{} hours", hours)
        }
    } else {
        let days = secs / 86400;
        if days == 1 {
            "1 day".to_string()
        } else {
            format!("{} days", days)
        }
    }
}

/// The ids recorded by this repository's listed checkouts.
fn recorded_worktree_ids(
    paths: &crate::storage::worktree_paths::WorktreePaths,
) -> Result<std::collections::HashSet<crate::domain::identity::WorktreeId>> {
    let checkout = paths
        .write_checkout()
        .context("lease validation requires a git repository to check lease worktrees")?;

    // A checkout that is gone or whose identity is unreadable records no id.
    Ok(checkout
        .list_worktrees()?
        .into_iter()
        .map(|worktree| worktree.path().to_path_buf())
        .filter_map(|worktree_path| paths.for_worktree_root(worktree_path).ok().flatten())
        .filter_map(|checkout| {
            crate::storage::worktree_identity::read_worktree_id(&checkout)
                .ok()
                .flatten()
        })
        .collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_validate_branch_drift_uses_selected_code_checkout() {
        use crate::test_harness::git::GitRepository;
        let outer = tempfile::tempdir().unwrap();
        let data = GitRepository::init(outer.path().join("data"));
        let code = GitRepository::init(outer.path().join("code"));
        data.write("data", "data")
            .commit("data history without origin/main");
        code.write("code", "code").commit("code history");
        code.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        let paths = crate::storage::WorktreePaths::detect_for_data_root(
            &data.root().join(".jit"),
            data.root(),
        )
        .unwrap()
        .with_worktree_root(code.root())
        .unwrap();
        let executor = crate::commands::test_helpers::setup().with_worktree_paths(paths);
        assert!(executor.validation().validate_branch_drift().is_ok());
    }

    use super::*;
    use crate::commands::test_helpers::{seed_issue, MemoryDeclarations};
    use crate::repository_state::VirtualPath;
    use crate::storage::JsonFileStorage;
    use crate::validation::ValidationReport;
    use chrono::{Duration, Utc};
    use std::path::PathBuf;

    const DEFAULT_LABEL_ASSERTION: &str =
        "assert = { json-schema = \"schemas/default-label-format.json\" }";
    const STALE_LABEL_ASSERTION: &str =
        "assert = { require-label = { label = \"authored:*\", min = 99 } }";

    fn drift_default_assertion(rules: &str) -> (String, String) {
        let stale = format!(
            "# authored header remains byte-exact\n{}",
            rules
                .replacen(
                    "severity = \"error\"",
                    "severity = \"error\" # authored policy",
                    1,
                )
                .replacen(DEFAULT_LABEL_ASSERTION, STALE_LABEL_ASSERTION, 1)
        );
        let repaired = stale.replacen(STALE_LABEL_ASSERTION, DEFAULT_LABEL_ASSERTION, 1);
        (stale, repaired)
    }

    #[test]
    fn test_validate_silent_captures_archive_evidence_for_record_fidelity() {
        use crate::domain::artifact_plan::PlanTarget;
        use crate::repository_state::VirtualPath;
        let (_repo, executor) = crate::test_utils::setup_test_repo_with_config("").unwrap();
        for target in [
            PlanTarget::Document {
                path: "docs/plan.md".into(),
            },
            PlanTarget::Container {
                id: crate::test_utils::issue_id(1),
            },
        ] {
            let path = VirtualPath::archive_evidence_record(&target);
            let physical = executor.storage.root().join(path.relative().as_path());
            std::fs::create_dir_all(physical.parent().unwrap()).unwrap();
            std::fs::write(&physical, b"not json").unwrap();
            let error = executor.validation().validate_silent().unwrap_err();
            assert!(
                format!("{error:#}").contains(&path.repository_relative()),
                "{error:#}"
            );
            std::fs::remove_file(physical).unwrap();
        }
    }

    #[test]
    fn test_validate_silent_reads_gate_runs_of_more_issues_than_the_mutation_budget_lists() {
        use crate::repository_state::VirtualPath;
        let (_repo, executor) = crate::test_utils::setup_test_repo_with_config("").unwrap();
        let issues = (0..=MUTATION_CAPTURE_BUDGET.max_listings as u128)
            .map(crate::test_utils::issue_id)
            .collect::<Vec<_>>();
        for issue in &issues {
            let directory = VirtualPath::gate_run_issue_directory(issue);
            std::fs::create_dir_all(executor.storage.root().join(directory.relative().as_path()))
                .unwrap();
        }
        let corrupt = VirtualPath::gate_run_record(
            issues.last().unwrap(),
            &crate::test_utils::gate_run_id(1),
        );
        std::fs::write(
            executor.storage.root().join(corrupt.relative().as_path()),
            b"not json",
        )
        .unwrap();

        let error = executor.validation().validate_silent().unwrap_err();

        assert!(
            format!("{error:#}").contains(&corrupt.repository_relative()),
            "{error:#}"
        );
    }

    #[test]
    fn test_validate_silent_file_backend_reports_missing_index_through_captured_image() {
        let repo = tempfile::tempdir().unwrap();
        let storage = JsonFileStorage::new(repo.path().join(".jit"));
        std::fs::create_dir_all(repo.path().join(".jit/issues")).unwrap();
        std::fs::write(repo.path().join(".jit/config.toml"), "").unwrap();
        std::fs::write(
            repo.path().join(".jit/gates.toml"),
            crate::declarations::serialize_gate_registry(
                &crate::declarations::GateRegistry::default(),
            )
            .unwrap(),
        )
        .unwrap();
        std::fs::write(repo.path().join(".jit/events.jsonl"), "").unwrap();
        let layout =
            crate::storage::discover_repository_layout(repo.path(), storage.root()).unwrap();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();

        let error = executor.validation().validate_silent().unwrap_err();

        assert!(
            format!("{error:#}").contains("index.json"),
            "missing index must fail through captured-image validation: {error:#}"
        );
    }

    #[test]
    fn test_repair_derived_state_plans_without_decoding_issue_records() {
        let (repo, storage, taxonomy) = crate::test_utils::setup_test_repo_with_taxonomy().unwrap();
        let jit_dir = repo.path().join(".jit");
        let config = format!(
            "{}\n\
            {}\n\
            [projection.invariants]\nkind = \"invariant\"\nmode = \"region\"\ntarget = \"AGENTS.md\"\nstyle = \"id-anchor\"\n",
            taxonomy.config_fragment(),
            crate::test_utils::shipped_item_kinds_toml()
        );
        std::fs::write(jit_dir.join("config.toml"), config).unwrap();
        std::fs::write(
            repo.path().join("AGENTS.md"),
            "# Doc\n\n<!-- jit:invariants:begin -->\nSTALE\n<!-- jit:invariants:end -->\n",
        )
        .unwrap();
        // An undecodable record: planning that decoded it would fail.
        std::fs::write(
            jit_dir.join(format!("issues/{}.json", crate::test_utils::issue_id(1))),
            "{",
        )
        .unwrap();
        let layout =
            crate::storage::discover_repository_layout(repo.path(), storage.root()).unwrap();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();

        let (repaired, _) = executor.validation().repair_derived_state(true).unwrap();

        assert!(repaired >= 1, "the stale projection region must be planned");
    }

    #[test]
    fn test_validate_fix_repairs_stale_derived_projection_through_the_session() {
        let (repo, storage, taxonomy) = crate::test_utils::setup_test_repo_with_taxonomy().unwrap();
        let jit_dir = repo.path().join(".jit");
        let config = format!(
            "{}\n\
            {}\n\
            [projection.invariants]\nkind = \"invariant\"\nmode = \"region\"\ntarget = \"AGENTS.md\"\nstyle = \"id-anchor\"\n",
            taxonomy.config_fragment(),
            crate::test_utils::shipped_item_kinds_toml()
        );
        std::fs::write(jit_dir.join("config.toml"), config).unwrap();
        std::fs::write(
            repo.path().join(".jit/invariants.toml"),
            "[[invariants]]\nid = \"sample\"\nstatement = \"Stay acyclic.\"\nkind = \"advisory\"\n",
        )
        .unwrap();
        std::fs::write(
            repo.path().join("AGENTS.md"),
            "# Doc\n\n<!-- jit:invariants:begin -->\nSTALE\n<!-- jit:invariants:end -->\n",
        )
        .unwrap();
        let layout =
            crate::storage::discover_repository_layout(repo.path(), storage.root()).unwrap();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();

        let (fixes, _messages, _, _) = executor.validation().validate_with_fix(false).unwrap();
        assert!(fixes >= 1, "the stale projection region must be repaired");
        let agents = std::fs::read_to_string(repo.path().join("AGENTS.md")).unwrap();
        assert!(
            !agents.contains("STALE"),
            "the stale region must be rewritten: {agents}"
        );
        assert!(
            agents.contains("sample"),
            "the invariant must render into the repaired region: {agents}"
        );
        // A second --fix run is a no-op: the derived state is already coherent.
        let (again, _, _, _) = executor.validation().validate_with_fix(false).unwrap();
        assert_eq!(again, 0, "repair must be idempotent");
    }

    #[test]
    fn test_validate_fix_rejects_ambiguous_region_without_writing_other_repairs() {
        let repo = crate::test_utils::profiled_repository_fixture(
            "jit-dogfood",
            crate::test_utils::PROFILE_PACKAGE_SOURCES,
        )
        .unwrap();
        let storage = JsonFileStorage::new(repo.path().join(".jit"));

        let rules_path = repo.path().join(".jit/rules.toml");
        let agents_path = repo.path().join("AGENTS.md");
        let rules = std::fs::read_to_string(&rules_path).unwrap();
        let agents = std::fs::read_to_string(&agents_path).unwrap();
        std::fs::write(&rules_path, drift_default_assertion(&rules).0).unwrap();
        std::fs::write(
            &agents_path,
            agents.replacen(
                "<!-- jit:invariants:begin -->",
                "<!-- jit:invariants:begin -->\n<!-- jit:invariants:begin -->",
                1,
            ),
        )
        .unwrap();
        let before_rules = std::fs::read(&rules_path).unwrap();
        let before_agents = std::fs::read(&agents_path).unwrap();

        let layout =
            crate::storage::discover_repository_layout(repo.path(), storage.root()).unwrap();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();
        let (_, _, report, _) = executor.validation().validate_with_fix(false).unwrap();
        let error = report.structural_failure.unwrap();
        assert!(format!("{error:#}").contains("invariants"), "{error:#}");
        assert_eq!(std::fs::read(&rules_path).unwrap(), before_rules);
        assert_eq!(std::fs::read(&agents_path).unwrap(), before_agents);
    }

    #[test]
    fn test_validate_fix_rejects_ambiguous_region_without_memory_writes() {
        use crate::commands::test_helpers::memory_executor_declaring;
        use crate::storage::IssueStore;
        use crate::test_harness::seed_memory_repository_file;

        let (_source, storage) =
            crate::test_utils::profiled_in_memory_repository_fixture("jit-dogfood").unwrap();
        let rules =
            drift_default_assertion(&storage.read_repo_file(".jit/rules.toml").unwrap().unwrap()).0;
        let agents = storage
            .read_repo_file("AGENTS.md")
            .unwrap()
            .unwrap()
            .replacen(
                "<!-- jit:invariants:begin -->",
                "<!-- jit:invariants:begin -->\n<!-- jit:invariants:begin -->",
                1,
            );
        let executor = memory_executor_declaring(
            storage.clone(),
            MemoryDeclarations {
                rules: Some(&rules),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        seed_memory_repository_file(&storage, "AGENTS.md", &agents);

        let (_, _, report, _) = executor.validation().validate_with_fix(false).unwrap();
        let error = report.structural_failure.unwrap();
        assert!(format!("{error:#}").contains("invariants"), "{error:#}");
        assert_eq!(
            storage.read_repo_file(".jit/rules.toml").unwrap().unwrap(),
            rules
        );
        assert_eq!(
            storage.read_repo_file("AGENTS.md").unwrap().unwrap(),
            agents
        );
    }

    /// REQ-01: repository validation reports a drifted profile-owned target as
    /// nothing. The target is an ordinary repository value, and git shows it.
    #[test]
    fn test_validate_silent_accepts_a_drifted_profile_owned_target() {
        let repo = crate::test_utils::profiled_repository_fixture(
            "jit-dogfood",
            crate::test_utils::PROFILE_PACKAGE_SOURCES,
        )
        .unwrap();
        let storage = JsonFileStorage::new(repo.path().join(".jit"));
        let layout =
            crate::storage::discover_repository_layout(repo.path(), storage.root()).unwrap();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();
        executor
            .validation()
            .validate_silent()
            .expect("the coherent profiled repository validates");

        std::fs::write(
            repo.path().join(crate::test_utils::packaged_asset_target(
                "jit-dogfood",
                false,
            )),
            "EDITED PROFILE ASSET\n",
        )
        .unwrap();
        executor
            .validation()
            .validate_silent()
            .expect("a drifted profile-owned target is not a validation finding");
    }

    /// REQ-02: validation repair restores no profile-owned target, so a drifted
    /// one is left as the repository holds it.
    #[test]
    fn test_validate_fix_leaves_a_drifted_profile_owned_target_unrepaired() {
        let repo = crate::test_utils::profiled_repository_fixture(
            "jit-dogfood",
            crate::test_utils::PROFILE_PACKAGE_SOURCES,
        )
        .unwrap();
        let storage = JsonFileStorage::new(repo.path().join(".jit"));
        let layout =
            crate::storage::discover_repository_layout(repo.path(), storage.root()).unwrap();
        let executor = CommandExecutor::new(storage).with_layout(layout).unwrap();
        let asset = repo.path().join(crate::test_utils::packaged_asset_target(
            "jit-dogfood",
            false,
        ));
        std::fs::write(&asset, "EDITED PROFILE ASSET\n").unwrap();

        let (repaired, _, _, _) = executor.validation().validate_with_fix(false).unwrap();

        assert_eq!(repaired, 0, "no profile-owned target is a repair action");
        assert_eq!(
            std::fs::read_to_string(&asset).unwrap(),
            "EDITED PROFILE ASSET\n"
        );
    }

    #[test]
    fn test_validate_fix_reports_malformed_records_without_publishing_repairs() {
        use crate::commands::test_helpers::memory_executor;
        use crate::test_harness::seed_memory_repository_file;
        let storage = crate::storage::InMemoryStorage::new();
        let executor = memory_executor(storage.clone());
        let path = format!(".jit/issues/{}.json", crate::test_utils::issue_id(1));
        seed_memory_repository_file(&storage, &path, "{");
        let (count, _, report, _) = executor.validation().validate_with_fix(false).unwrap();
        assert_eq!(count, 0);
        assert!(report.structural_failure.is_some());
        assert_eq!(storage.read_repo_file(&path).unwrap().as_deref(), Some("{"));
    }

    #[test]
    fn test_validate_fix_skips_declaration_dependent_repairs_once_and_keeps_other_fixes() {
        use crate::commands::test_helpers::{memory_executor_declaring, seed_issue};
        use crate::test_harness::seed_memory_repository_file;
        let storage = crate::storage::InMemoryStorage::new();
        let executor = memory_executor_declaring(
            storage.clone(),
            MemoryDeclarations {
                config: Some("[worktree]\nenforce_leases = \"off\"\n[type_hierarchy.types]\ntask = 4\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n"),
                ..MemoryDeclarations::default()
            },
        );
        seed_memory_repository_file(&storage, ".jit/gates.toml", "not valid TOML");
        let mut leaf = crate::test_utils::fixture_issue("leaf".into(), String::new());
        leaf.state = State::Done;
        let mut middle = crate::test_utils::fixture_issue("middle".into(), String::new());
        middle.state = State::Done;
        middle.dependencies = vec![leaf.id.clone()];
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.state = State::Backlog;
        source.labels = vec!["type:taks".into()];
        source.dependencies = vec![middle.id.clone(), leaf.id.clone()];
        for issue in [&source, &middle, &leaf] {
            seed_issue(&storage, issue.clone());
        }

        let (_, messages, report, _) = executor.validation().validate_with_fix(false).unwrap();

        let skipped = messages
            .iter()
            .filter(|message| message.starts_with("Skipped"))
            .collect::<Vec<_>>();
        assert_eq!(skipped.len(), 1);
        assert!(skipped[0].contains("hierarchy") && skipped[0].contains("derived-state"));
        assert!(skipped[0].contains("readiness"));
        assert!(skipped[0].contains("gates.toml"));
        let fixed = storage.load_issue(&source.id).unwrap();
        assert_eq!(fixed.labels, source.labels);
        assert_eq!(fixed.dependencies, vec![middle.id]);
        assert_eq!(fixed.state, State::Backlog);
        assert!(report.structural_failure.is_some());
    }

    #[test]
    fn test_validate_fix_repairs_readiness_with_unloadable_rules_and_reports_the_finding() {
        use crate::commands::test_helpers::{memory_executor_declaring, seed_issue};
        let storage = crate::storage::InMemoryStorage::new();
        let executor = memory_executor_declaring(
            storage.clone(),
            MemoryDeclarations {
                rules: Some("not valid TOML"),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let mut issue = crate::test_utils::fixture_issue("unblocked".into(), String::new());
        issue.state = State::Backlog;
        seed_issue(&storage, issue.clone());

        let (count, messages, report, _) = executor.validation().validate_with_fix(false).unwrap();

        assert!(count > 0);
        assert_eq!(storage.load_issue(&issue.id).unwrap().state, State::Ready);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.reported.rule == "rules-file"));
        assert!(messages.iter().any(|message| {
            message.contains("Skipped derived-state repair") && message.contains("rules")
        }));
    }

    #[test]
    fn test_validate_fix_reports_a_graph_rule_refusing_a_readiness_promotion() {
        use crate::commands::test_helpers::{memory_executor_declaring, seed_issue};
        use crate::domain::EventBody;
        use crate::storage::IssueStore;
        let storage = crate::storage::InMemoryStorage::new();
        let executor = memory_executor_declaring(
            storage.clone(),
            MemoryDeclarations {
                rules: Some(
                    "[[rules]]\nname = \"ready-needs-design\"\nwhen = { type = \"epic\", state = \"ready\" }\nseverity = \"error\"\nenforce = true\nassert = { dependency-shape = { target = { type = \"design\" }, mode = \"must\" } }\n",
                ),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let mut issue = crate::test_utils::fixture_issue("unblocked".into(), String::new());
        issue.labels = vec!["type:epic".into()];
        issue.state = State::Backlog;
        seed_issue(&storage, issue.clone());

        let (_, messages, _, _) = executor.validation().validate_with_fix(false).unwrap();

        assert_eq!(storage.load_issue(&issue.id).unwrap().state, State::Backlog);
        assert!(storage.read_events().unwrap().iter().any(|event| matches!(
            event.body(),
            EventBody::TransitionBlocked { issue_id, target, rule, .. }
                if issue_id == &issue.id && *target == State::Ready && rule == "ready-needs-design"
        )));
        assert!(
            messages.iter().any(|message| {
                message.to_ascii_lowercase().contains("refused")
                    && message.contains(&issue.short_id())
                    && message.contains("ready-needs-design")
            }),
            "the fix report must name the refused repair: {messages:?}"
        );
    }

    #[test]
    fn test_validate_fix_publishes_every_fix_class_once_and_dry_run_publishes_nothing() {
        use crate::commands::test_helpers::{memory_executor_declaring, seed_issue};
        use crate::storage::{IssueStore, MutationPoint};
        use crate::test_harness::seed_memory_repository_file;
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        };
        #[derive(Default)]
        struct Publications(AtomicUsize);
        impl crate::storage::MutationInterruptionInjector for Publications {
            fn check(&self, point: &MutationPoint) -> std::io::Result<()> {
                if *point == MutationPoint::BeforeCommitCheck {
                    self.0.fetch_add(1, Ordering::SeqCst);
                }
                Ok(())
            }
        }
        let (_source, storage) =
            crate::test_utils::profiled_in_memory_repository_fixture("jit-dogfood").unwrap();
        let executor = memory_executor_declaring(
            storage.clone(),
            MemoryDeclarations {
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let mut leaf = crate::test_utils::fixture_issue("leaf".into(), String::new());
        leaf.state = State::Done;
        let mut middle = crate::test_utils::fixture_issue("middle".into(), String::new());
        middle.state = State::Done;
        middle.dependencies = vec![leaf.id.clone()];
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.labels = vec!["type:taks".into()];
        source.state = State::Backlog;
        source.dependencies = vec![middle.id.clone(), leaf.id.clone()];
        for issue in [&source, &middle, &leaf] {
            seed_issue(&storage, issue.clone());
        }
        let agents = storage.read_repo_file("AGENTS.md").unwrap().unwrap();
        seed_memory_repository_file(
            &storage,
            "AGENTS.md",
            &agents.replacen(
                "<!-- jit:invariants:begin -->",
                "<!-- jit:invariants:begin -->\nSTALE",
                1,
            ),
        );
        let publications = Arc::new(Publications::default());
        let storage = storage.with_mutation_interruption_view(publications.clone());
        let executor = CommandExecutor::new(storage.clone())
            .with_layout(executor.require_layout().unwrap())
            .unwrap();
        let (preview, _, _, _) = executor.validation().validate_with_fix(true).unwrap();
        assert_eq!(publications.0.load(Ordering::SeqCst), 0);
        assert_eq!(storage.load_issue(&source.id).unwrap(), source);
        let (fixed, _, _, _) = executor.validation().validate_with_fix(false).unwrap();
        assert_eq!(fixed, preview);
        assert_eq!(publications.0.load(Ordering::SeqCst), 1);
        let fixed = storage.load_issue(&source.id).unwrap();
        assert!(fixed.labels.contains(&"type:task".into()));
        assert_eq!(fixed.dependencies, vec![middle.id]);
        assert_eq!(fixed.state, State::Ready);
        assert!(!storage
            .read_repo_file("AGENTS.md")
            .unwrap()
            .unwrap()
            .contains("STALE"));
    }

    /// An executor whose one issue carries a dependency its other dependency
    /// already implies, a fix `--fix` derives.
    fn executor_with_redundant_dependency() -> CommandExecutor<crate::storage::InMemoryStorage> {
        let executor = crate::commands::test_helpers::setup();
        let leaf = crate::test_utils::fixture_issue("leaf".into(), String::new());
        let mut middle = crate::test_utils::fixture_issue("middle".into(), String::new());
        middle.dependencies = vec![leaf.id.clone()];
        let mut source = crate::test_utils::fixture_issue("source".into(), String::new());
        source.dependencies = vec![middle.id.clone(), leaf.id.clone()];
        [leaf, middle, source]
            .into_iter()
            .for_each(|issue| seed_issue(executor.storage(), issue));
        executor
    }

    #[test]
    fn test_validate_repository_report_completes_beside_a_held_mutation_session() {
        let executor = executor_with_redundant_dependency();
        let alone = executor.validation().validate_repository_report().unwrap();

        let beside = crate::commands::test_helpers::read_beside_held_mutation_session(
            executor.storage(),
            &executor.require_layout().unwrap(),
            || executor.validation().validate_repository_report().unwrap(),
        );

        let [alone, beside] = [alone, beside].map(|report| {
            let (failure, rules) = report.into_parts();
            (failure.map(|error| format!("{error:#}")), rules)
        });
        assert_eq!(beside, alone);
    }

    #[test]
    fn test_validate_repository_report_reads_a_write_raced_at_its_read_session_open() {
        use crate::commands::test_helpers::{
            with_open_race, SessionOpenCounter, SessionRaceAction,
        };
        use crate::storage::MutationPoint;

        let executor = crate::commands::test_helpers::setup();
        let mut raced = crate::test_utils::fixture_issue("Raced".into(), String::new());
        // A dangling dependency fails the integrity pass naming `raced`.
        raced.dependencies =
            vec![crate::test_utils::fixture_issue("Absent".into(), String::new()).id];
        let opens = SessionOpenCounter::new();
        let storage = with_open_race(
            executor
                .storage()
                .with_mutation_interruption_view(opens.clone()),
            MutationPoint::ReadSessionOpen,
            1,
            SessionRaceAction::Save(Box::new(raced.clone())),
        );
        let executor = CommandExecutor::new(storage)
            .with_layout(executor.require_layout().unwrap())
            .unwrap();

        let (failure, _) = executor
            .validation()
            .validate_repository_report()
            .unwrap()
            .into_parts();

        let failure = failure.map(|error| format!("{error:#}"));
        assert!(
            failure
                .as_deref()
                .is_some_and(|failure| failure.contains(raced.id.as_str())),
            "the read derives from the raced write: {failure:?}"
        );
        assert_eq!(
            opens.mutation_opens(),
            0,
            "the read opened a mutation session"
        );
    }

    #[test]
    fn test_validate_with_fix_dry_run_completes_beside_a_held_mutation_session() {
        let executor = executor_with_redundant_dependency();
        let (alone, _, _, _) = executor.validation().validate_with_fix(true).unwrap();

        let (beside, messages, _, _) =
            crate::commands::test_helpers::read_beside_held_mutation_session(
                executor.storage(),
                &executor.require_layout().unwrap(),
                || executor.validation().validate_with_fix(true).unwrap(),
            );

        assert!(beside > 0, "{messages:?}");
        assert_eq!(beside, alone);
    }

    #[test]
    fn test_validate_type_fix_is_noop_after_captured_repair() {
        use crate::storage::{InMemoryStorage, IssueStore};

        let storage = InMemoryStorage::new();
        let config = "[worktree]\nenforce_leases = \"off\"\n\
             [type_hierarchy.types]\ntask = 4\n\
             [namespaces.type]\ndescription = \"Issue type\"\nunique = true\n";
        let executor = crate::commands::test_helpers::memory_executor_declaring(
            storage.clone(),
            MemoryDeclarations {
                config: Some(config),
                ..MemoryDeclarations::default()
            },
        );
        let id = executor
            .issues()
            .create_issue(
                "Type fix no-op".to_string(),
                String::new(),
                Priority::Normal,
                Vec::new(),
                vec!["type:taks".to_string()],
                None,
                None,
                None,
                true,
            )
            .unwrap()
            .issue
            .id;

        let (first, _, _, _) = executor.validation().validate_with_fix(false).unwrap();
        assert!(first > 0);
        let repaired = storage.load_issue(&id).unwrap();
        assert!(repaired.labels.iter().any(|label| label == "type:task"));
        assert!(!repaired.labels.iter().any(|label| label == "type:taks"));

        let (second, _, _, _) = executor.validation().validate_with_fix(false).unwrap();
        assert_eq!(second, 0, "a captured type repair must not repeat");
    }

    #[test]
    fn test_validate_type_fix_repairs_another_agents_leased_issue_in_strict_mode() {
        use crate::commands::test_helpers::{
            plant_foreign_lease, seed_issue, setup_coordinated_with_enforcement,
        };
        use crate::storage::IssueStore;
        use crate::test_harness::seed_memory_repository_file;

        let executor = setup_coordinated_with_enforcement("strict");
        seed_memory_repository_file(
            executor.storage(),
            ".jit/config.toml",
            "[worktree]\nenforce_leases = \"strict\"\n\
             [type_hierarchy.types]\ntask = 4\n\
             [namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        );
        let mut issue =
            crate::test_utils::fixture_issue("Type fix lease".to_string(), String::new());
        issue.labels.push("type:taks".to_string());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        plant_foreign_lease(&executor, &issue_id);

        let (count, messages, _, _) = executor.validation().validate_with_fix(false).unwrap();

        assert!(count > 0, "{messages:?}");
        let repaired = executor.storage().load_issue(&issue_id).unwrap();
        assert!(repaired.labels.iter().any(|label| label == "type:task"));
        assert!(!repaired.labels.iter().any(|label| label == "type:taks"));
        assert!(messages.iter().all(|message| !message.contains("lease")));
    }

    #[test]
    fn test_validate_fix_rederives_and_preserves_concurrent_type_correction() {
        use crate::commands::test_helpers::{memory_executor, with_apply_race, SessionRaceAction};
        use crate::storage::{InMemoryStorage, IssueStore};

        let storage = InMemoryStorage::new();
        let executor = crate::commands::test_helpers::memory_executor_declaring(storage.clone(), MemoryDeclarations {
            config: Some("[worktree]\nenforce_leases = \"off\"\n[type_hierarchy.types]\ntask = 4\nstory = 3\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n"),
            ..MemoryDeclarations::default()
        });
        let id = executor
            .issues()
            .create_issue(
                "Type fix race".to_string(),
                String::new(),
                Priority::Normal,
                Vec::new(),
                vec!["type:taks".to_string()],
                None,
                None,
                None,
                true,
            )
            .unwrap()
            .issue
            .id;

        let mut issue = storage.load_issue(&id).unwrap();
        issue.labels = vec!["type:story".to_string()];
        let raced = with_apply_race(storage, SessionRaceAction::Save(Box::new(issue)));
        let executor = memory_executor(raced.clone());

        executor.validation().validate_with_fix(false).unwrap();

        assert_eq!(raced.load_issue(&id).unwrap().labels, ["type:story"]);
    }

    #[test]
    fn test_format_duration_seconds() {
        assert_eq!(format_duration(Duration::seconds(1)), "1 second");
        assert_eq!(format_duration(Duration::seconds(30)), "30 seconds");
        assert_eq!(format_duration(Duration::seconds(59)), "59 seconds");
    }

    #[test]
    fn test_format_duration_minutes() {
        assert_eq!(format_duration(Duration::seconds(60)), "1 minute");
        assert_eq!(format_duration(Duration::seconds(90)), "1 minute");
        assert_eq!(format_duration(Duration::seconds(120)), "2 minutes");
        assert_eq!(format_duration(Duration::seconds(3599)), "59 minutes");
    }

    #[test]
    fn test_format_duration_hours() {
        assert_eq!(format_duration(Duration::seconds(3600)), "1 hour");
        assert_eq!(format_duration(Duration::seconds(3700)), "1 hour");
        assert_eq!(format_duration(Duration::seconds(7200)), "2 hours");
        assert_eq!(format_duration(Duration::seconds(86399)), "23 hours");
    }

    #[test]
    fn test_format_duration_days() {
        assert_eq!(format_duration(Duration::seconds(86400)), "1 day");
        assert_eq!(format_duration(Duration::seconds(90000)), "1 day");
        assert_eq!(format_duration(Duration::seconds(172800)), "2 days");
        assert_eq!(format_duration(Duration::seconds(604800)), "7 days");
    }

    // --- dangling-item-link pass (REQ-08 clause i, REQ-03) --------------------

    use crate::domain::Issue;
    use crate::storage::{InMemoryStorage, IssueStore};

    const REGISTRY_TOML: &str = "\
[[invariants]]
id = \"sample-invariant\"
statement = \"Every dependency edge stays acyclic.\"
kind = \"enforced\"
";

    fn issue_with_labels(title: &str, body: &str, labels: &[&str]) -> Issue {
        let mut issue = crate::test_utils::fixture_issue(title.to_string(), body.to_string());
        issue.labels = labels.iter().map(|s| s.to_string()).collect();
        issue
    }

    #[test]
    fn test_validate_silent_fails_on_dangling_link() {
        // REQ-03 via the validate PATH: a dangling link makes `validate_silent`
        // (the gate / `jit validate` core) return an error mentioning the rule.
        let target =
            issue_with_labels("target", "## Success Criteria\n\n- [hard] REQ-01: a\n", &[]);
        let short = target.short_id();
        let node = issue_with_labels("node", "", &[&format!("satisfies:{short}/BOGUS")]);
        // Wire a dependency so the two issues are not isolated nodes (which would
        // fail integrity before the rule pass).
        let mut node = node;
        node.dependencies = vec![target.id.clone()];
        let mut target = target;
        target.state = State::Ready;
        // Register the `satisfies` namespace so the dangling-link pass — not the
        // namespace-registry local rule — is the validation failure.
        let config = format!(
            "[namespaces.type]\ndescription = \"issue type\"\nunique = true\n\
             [namespaces.satisfies]\ndescription = \"satisfied item\"\nunique = false\n\
             [namespaces.enforces]\ndescription = \"enforced invariant\"\nunique = false\n\
             {}",
            crate::test_utils::shipped_item_kind_tables(&["invariant", "requirement"])
        );
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                invariants: Some(REGISTRY_TOML),
                ..MemoryDeclarations::default()
            },
        );
        seed_issue(exec.storage(), target);
        seed_issue(exec.storage(), node);

        let err = exec.validation().validate_silent().unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains(crate::validation::report::BuiltInPass::DanglingItemLink.as_str())
                && msg.contains("BOGUS"),
            "expected dangling-link rule failure, got: {msg}"
        );
    }

    /// Shared bases exclude references; a consuming pass requests its own scope.
    #[test]
    fn test_capture_proposed_base_scopes_document_references_to_the_consuming_pass() {
        use crate::commands::test_helpers::{seed_issue, setup};
        use crate::repository_state::VirtualPath;
        use crate::storage::RepositoryStateStore;

        let executor = setup();
        let issue = crate::test_utils::fixture_issue("Doc".to_string(), String::new());
        let issue_id = issue.id.clone();
        seed_issue(executor.storage(), issue);
        executor
            .documents()
            .add_document_reference(&issue_id, "dev/notes.md", None, None, None, true)
            .unwrap();
        executor
            .documents()
            .add_document_reference(&issue_id, "dev/pinned.md", Some("HEAD"), None, None, true)
            .unwrap();
        let document = VirtualPath::worktree("dev/notes.md").unwrap();
        let layout = executor.require_layout().unwrap();
        let mut session = executor.storage().open_mutation_session(layout).unwrap();

        let (validation, _) = executor
            .capture_proposed_base(
                session.as_mut(),
                &std::collections::BTreeMap::new(),
                &[],
                None,
            )
            .unwrap()
            .expect("a settled capture");
        let mutation = executor
            .capture_mutation_base(session.as_mut(), &[], &[])
            .unwrap()
            .expect("a settled capture")
            .image;

        assert!(!validation.capture_spec().contains_path(&document));
        assert!(validation.capture_spec().pinned().is_empty());
        let mut selected = executor.storage().load_issue(&issue_id).unwrap();
        selected.documents.truncate(1);
        let scoped =
            super::super::grow_discovering(session.as_mut(), validation.clone(), |_, spec| {
                discover_document_references(&selected.documents, spec)
            })
            .unwrap()
            .expect("a settled scoped capture");
        assert!(scoped.capture_spec().contains_path(&document));
        assert!(scoped
            .capture_spec()
            .pinned()
            .contains(&("HEAD".into(), "dev/notes.md".into())));
        assert!(!scoped
            .capture_spec()
            .pinned()
            .contains(&("HEAD".into(), "dev/pinned.md".into())));
        assert!(!mutation.capture_spec().contains_path(&document));
        assert!(mutation.capture_spec().pinned().is_empty());
    }

    #[test]
    fn test_capture_proposed_base_inner_reads_only_the_event_log_tail_for_every_purpose() {
        use crate::commands::test_helpers::{seed_gate_registry, seed_issue, setup};
        use crate::declarations::{GateChecker, GateDefinition, GateMode, GateRegistry, GateStage};
        use crate::repository_state::{ReadMode, VirtualPath};
        use crate::storage::RepositoryStateStore;

        let executor = setup();
        let key: crate::domain::identity::GateKey = "whole-repository".parse().unwrap();
        let mut registry = GateRegistry::default();
        registry.gates.insert(
            key.clone(),
            GateDefinition {
                version: 1,
                key: key.clone(),
                title: "Whole repository".to_string(),
                description: String::new(),
                stage: GateStage::Precheck,
                mode: GateMode::Auto,
                checker: Some(GateChecker::RepositoryValidation),
                priority: 100,
                reserved: std::collections::HashMap::new(),
                inputs: None,
            },
        );
        seed_gate_registry(executor.storage(), &registry);
        let mut issue = crate::test_utils::fixture_issue("Target".to_string(), String::new());
        issue.gates_required = vec![key];
        let target = issue.id.clone();
        seed_issue(executor.storage(), issue);
        let layout = executor.require_layout().unwrap();
        let mut session = executor.storage().open_mutation_session(layout).unwrap();

        for (purpose, expected) in [
            (BaseCapturePurpose::Validation, ReadMode::Tail),
            (
                BaseCapturePurpose::Mutation {
                    precheck_targets: std::slice::from_ref(&target),
                    planned: &[],
                },
                ReadMode::Tail,
            ),
            (BaseCapturePurpose::Repair, ReadMode::Tail),
            (BaseCapturePurpose::Archive, ReadMode::Tail),
        ] {
            let (image, ..) = executor
                .capture_proposed_base_inner(
                    session.as_mut(),
                    None,
                    &std::collections::BTreeMap::new(),
                    &[],
                    purpose,
                )
                .unwrap()
                .expect("a settled capture");
            assert_eq!(
                image.capture_spec().read_mode(&VirtualPath::EVENTS),
                Some(expected)
            );
        }
    }

    const CUSTOM_PLAN_TEMPLATE: &str = r#"
[[template]]
name = "custom-plan"
applies_to = ["epic"]
[[template.nodes]]
role = "planning"
type = "planning"
doc = "receipts/large.log"
[[template.nodes]]
role = "breakdown"
type = "breakdown"
labels = ["scaffold:{container.short_id}"]
depends_on = ["planning"]
"#;

    #[test]
    fn test_capture_repair_plan_ignores_document_larger_than_capture_budget() {
        use crate::commands::test_helpers::{memory_executor_declaring, seed_issue};
        use crate::storage::{RepositoryMutationSession, RepositoryStateStore};
        use crate::test_harness::seed_memory_repository_file;

        let executor = memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some("[worktree]\nenforce_leases = \"off\"\n"),
                templates: Some(CUSTOM_PLAN_TEMPLATE),
                ..MemoryDeclarations::default()
            },
        );
        let mut issue = crate::test_utils::fixture_issue("Large receipt".into(), String::new());
        issue.labels = vec!["type:planning".into()];
        let mut document = crate::test_utils::document_reference("receipts/large.log");
        document.label = Some("plan".into());
        issue.documents.push(document);
        let mut container = crate::test_utils::fixture_issue("Container".into(), String::new());
        container.labels = vec!["type:epic".into()];
        let mut breakdown = crate::test_utils::fixture_issue("Breakdown".into(), String::new());
        breakdown.labels = vec![
            "type:breakdown".into(),
            format!("scaffold:{}", container.short_id()),
        ];
        breakdown.dependencies.push(issue.id.clone());
        container.dependencies.push(breakdown.id.clone());
        seed_issue(executor.storage(), issue);
        seed_issue(executor.storage(), container);
        seed_issue(executor.storage(), breakdown);
        let max_bytes = 64 * 1024;
        seed_memory_repository_file(
            executor.storage(),
            "receipts/large.log",
            &"x".repeat(max_bytes * 2),
        );
        seed_memory_repository_file(
            executor.storage(),
            ".jit/schemas/default-label-format.json",
            "false",
        );
        let mut session = crate::commands::test_helpers::LimitedCaptureSession {
            inner: executor
                .storage()
                .open_mutation_session(executor.require_layout().unwrap())
                .unwrap(),
            max_bytes: max_bytes as u64,
        };
        let captured = executor
            .validation()
            .capture_repair_plan(
                &mut session,
                &crate::repository_state::MutationContext::preview(),
            )
            .unwrap()
            .expect("settled capture")
            .unwrap();
        let plan = captured.plan.unwrap();
        assert!(!plan.image().capture_spec().contains_path(
            &crate::repository_state::VirtualPath::worktree("receipts/large.log").unwrap()
        ));
        assert!(plan.image().capture_spec().pinned().is_empty());
        assert!(
            !plan.delta().actions().is_empty(),
            "the stale schema needs repair"
        );
        session.apply(&plan).unwrap();
        assert_ne!(
            executor
                .storage()
                .read_repo_file(".jit/schemas/default-label-format.json")
                .unwrap()
                .as_deref(),
            Some("false")
        );
    }

    #[test]
    fn test_capture_document_reference_validation_bounds_each_reference_independently() {
        use crate::commands::test_helpers::{seed_issue, setup};
        use crate::storage::RepositoryStateStore;
        use crate::test_harness::seed_memory_repository_file;

        let executor = setup();
        let mut issue = crate::test_utils::fixture_issue("Receipts".into(), String::new());
        let max_bytes = 64 * 1024;
        let content = "x".repeat(max_bytes * 3 / 4);
        for path in ["receipts/first.log", "receipts/second.log"] {
            seed_memory_repository_file(executor.storage(), path, &content);
            issue
                .documents
                .push(crate::test_utils::document_reference(path));
        }
        assert!(issue.documents.len() * content.len() > max_bytes);
        seed_issue(executor.storage(), issue.clone());
        let mut session = crate::commands::test_helpers::LimitedCaptureSession {
            inner: executor
                .storage()
                .open_mutation_session(executor.require_layout().unwrap())
                .unwrap(),
            max_bytes: max_bytes as u64,
        };
        assert!(
            capture_document_reference_validation(&mut session, &[issue], false)
                .unwrap()
                .expect("settled captures")
                .is_empty(),
            "every reference resolves within its own budget"
        );
    }

    /// Preflight reads only the lease configuration and resolved issue.
    #[test]
    fn test_capture_mutation_preflight_reads_lease_inputs_and_target_only() {
        use crate::commands::test_helpers::{seed_issue, setup};
        use crate::repository_state::VirtualPath;
        use crate::storage::RepositoryStateStore;

        let executor = setup();
        let target = crate::test_utils::fixture_issue("Target".to_string(), String::new());
        let other = crate::test_utils::fixture_issue("Other".to_string(), String::new());
        let (target_id, other_id) = (target.id.clone(), other.id.clone());
        seed_issue(executor.storage(), target);
        seed_issue(executor.storage(), other);
        let layout = executor.require_layout().unwrap();
        let mut session = executor.storage().open_mutation_session(layout).unwrap();

        let preflight = executor
            .capture_mutation_preflight(session.as_mut(), &target_id, |_| false)
            .unwrap()
            .expect("a settled capture");

        let spec = preflight.image.capture_spec();
        assert_eq!(preflight.target.id, target_id);
        assert!(spec.contains_path(&VirtualPath::CONFIG));
        assert!(!spec.contains_path(&VirtualPath::GATES));
        assert!(!spec.contains_path(&VirtualPath::INVARIANTS));
        assert!(!spec.contains_path(&VirtualPath::EVENTS));
        assert!(!spec.contains_path(&VirtualPath::issue_record(&other_id)));
    }

    /// A session counting the capture rounds it opens.
    struct RoundCounter(Box<dyn crate::storage::RepositoryMutationSession>, usize);

    mod round_counter {
        use super::RoundCounter;
        use crate::repository_state::{CaptureSpec, MaterializationPlan, RepositoryImage};
        use crate::storage::{RepositoryApplyOutcome, RepositoryStateStoreError as Error};

        impl crate::storage::RepositoryReadSession for RoundCounter {
            fn layout(&self) -> &crate::repository_state::RepositoryLayout {
                self.0.layout()
            }

            fn capture(&mut self, spec: CaptureSpec) -> Result<RepositoryImage, Error> {
                self.1 += 1;
                self.0.capture(spec)
            }

            fn extend(
                &mut self,
                image: RepositoryImage,
                spec: CaptureSpec,
            ) -> Result<RepositoryImage, Error> {
                self.0.extend(image, spec)
            }

            fn read_history_log(&mut self) -> Result<Option<Vec<u8>>, Error> {
                self.0.read_history_log()
            }
        }

        impl crate::storage::RepositoryMutationSession for RoundCounter {
            fn recovery_report(&self) -> &crate::storage::RecoveryDispatchReport {
                self.0.recovery_report()
            }

            fn apply(
                &mut self,
                plan: &MaterializationPlan,
            ) -> Result<RepositoryApplyOutcome, Error> {
                self.0.apply(plan)
            }
        }
    }

    /// An executor holding a `Ready` target and another issue, the target's
    /// id, and a counter over a fresh session.
    fn counted_session() -> (
        CommandExecutor<crate::storage::InMemoryStorage>,
        IssueId,
        RoundCounter,
    ) {
        use crate::commands::test_helpers::{seed_issue, setup};
        use crate::storage::RepositoryStateStore;

        let executor = setup();
        let mut issues = ["Target", "Other"]
            .map(|title| crate::test_utils::fixture_issue(title.to_string(), String::new()));
        issues[0].state = crate::domain::State::Ready;
        let target_id = issues[0].id.clone();
        issues
            .into_iter()
            .for_each(|issue| seed_issue(executor.storage(), issue));
        let layout = executor.require_layout().unwrap();
        let session = executor.storage().open_mutation_session(layout).unwrap();
        (executor, target_id, RoundCounter(session, 0))
    }

    /// The base grows through the session's one round: what the registries
    /// name is read beside them, never in a round of its own.
    #[test]
    fn test_capture_mutation_base_reads_in_one_round() {
        let (executor, target_id, mut counter) = counted_session();

        let base = executor
            .capture_mutation_base(&mut counter, &[], std::slice::from_ref(&target_id))
            .unwrap()
            .expect("a settled capture");

        assert_eq!(base.issues.len(), 2);
        assert_eq!(counter.1, 1);
    }

    #[test]
    fn test_capture_mutation_preflight_reads_in_one_round() {
        let (executor, target_id, mut counter) = counted_session();

        executor
            .capture_mutation_preflight(&mut counter, &target_id, |_| false)
            .unwrap()
            .expect("a settled capture");

        assert_eq!(counter.1, 1);
    }

    /// A transition that runs prechecks grows its preflight to the full base
    /// within the preflight's one round.
    #[test]
    fn test_capture_mutation_preflight_precheck_transition_reads_base_in_one_round() {
        let (executor, target_id, mut counter) = counted_session();
        let start = crate::commands::CapturedLifecycleMutation::Claim {
            issue_id: target_id.clone(),
            assignee: "agent:worker".parse().unwrap(),
        };

        let preflight = executor
            .capture_mutation_preflight(&mut counter, &target_id, |target| {
                crate::commands::lifecycle_requires_prechecks(&start, target)
            })
            .unwrap()
            .expect("a settled capture");

        assert_eq!(preflight.base.map(|base| base.issues.len()), Some(2));
        assert_eq!(counter.1, 1);
    }

    fn seed_fixture_issue(
        executor: &mut crate::commands::CommandExecutor<JsonFileStorage>,
        title: &str,
        description: &str,
        labels: Vec<String>,
    ) {
        executor
            .issues()
            .create_issue(
                title.to_string(),
                description.to_string(),
                crate::domain::Priority::Normal,
                Vec::new(),
                labels,
                None,
                None,
                None,
                false,
            )
            .unwrap();
    }

    fn data_path(
        executor: &crate::commands::CommandExecutor<JsonFileStorage>,
        path: &VirtualPath,
    ) -> PathBuf {
        executor.require_layout().unwrap().resolve(path).unwrap()
    }

    fn issue_path(id: &IssueId) -> VirtualPath {
        VirtualPath::issue_record(id)
    }

    /// Read a repo-relative fixture file's bytes, or `None` when absent.
    fn read_fixture(
        executor: &crate::commands::CommandExecutor<JsonFileStorage>,
        repo_rel: &str,
    ) -> Option<Vec<u8>> {
        let layout = executor.require_layout().unwrap();
        let path = layout
            .resolve(&layout.classify_repository_relative(repo_rel).unwrap())
            .unwrap();
        std::fs::read(path).ok()
    }

    /// Capture and validate the live fixture repository.
    fn validate_live(
        executor: &crate::commands::CommandExecutor<JsonFileStorage>,
    ) -> std::result::Result<ValidationReport, ValidationReport> {
        split(executor.validation().validate_repository_report().unwrap())
    }

    fn capture_overlaid_image(
        executor: &crate::commands::CommandExecutor<JsonFileStorage>,
        overrides: &std::collections::BTreeMap<VirtualPath, Option<Vec<u8>>>,
        finish: impl Fn(&RepositoryImage) -> anyhow::Result<RepositoryImage>,
    ) -> RepositoryImage {
        with_mutation_session(
            executor.storage(),
            &executor.require_layout().unwrap(),
            "overlay fixture capture",
            |session| {
                let Some((base, _)) =
                    executor.capture_proposed_base(session, overrides, &[], None)?
                else {
                    return Ok(SessionStep::Retry);
                };
                let proposed = crate::repository_state::apply_overlay(&base, overrides.clone())?;
                Ok(SessionStep::Done(finish(&proposed)?))
            },
        )
        .unwrap()
    }

    /// Capture and validate the fixture overlaid with proposed final bytes/absence.
    fn validate_overlaid<P: Into<PathBuf>>(
        executor: &crate::commands::CommandExecutor<JsonFileStorage>,
        changes: impl IntoIterator<Item = (P, Option<Vec<u8>>)>,
    ) -> std::result::Result<ValidationReport, ValidationReport> {
        let overrides = crate::commands::overrides_from_repo_changes(
            &executor.require_layout().unwrap(),
            changes
                .into_iter()
                .map(|(path, value)| (path.into(), value)),
        )
        .unwrap();
        if overrides.is_empty() {
            return split(
                executor
                    .validation()
                    .selection_report(&crate::validation::report::Selection::Whole)
                    .unwrap(),
            );
        }
        let image = capture_overlaid_image(executor, &overrides, |proposed| Ok(proposed.clone()));
        split(crate::validation::report(
            &crate::validation::CapturedValidation::from_image(&image),
            &crate::validation::ReportInputs {
                document_references: Vec::new(),
                gate_run_references: Vec::new(),
                now: Utc::now(),
                history: None,
            },
        ))
    }

    /// Validate a semantic proposal together with the exact coupled derived-state
    /// writes the canonical materializer would publish for that proposal.
    fn validate_materialized_overlaid<P: Into<PathBuf>>(
        executor: &crate::commands::CommandExecutor<JsonFileStorage>,
        changes: impl IntoIterator<Item = (P, Option<Vec<u8>>)>,
    ) -> std::result::Result<ValidationReport, ValidationReport> {
        let layout = executor.require_layout().unwrap();
        let overrides = crate::commands::overrides_from_repo_changes(
            &layout,
            changes
                .into_iter()
                .map(|(path, value)| (path.into(), value)),
        )
        .unwrap();
        let image = capture_overlaid_image(executor, &overrides, |proposed| {
            let declarations = crate::repository_state::declarations_from_image(proposed)?;
            let plan = crate::repository_state::derive_materialization(
                proposed,
                &crate::repository_state::MutationContext::preview(),
                crate::repository_state::MaterializationRequest::RepairDerivedState {
                    declarations: declarations.borrowed(),
                },
            )?;
            Ok(crate::repository_state::apply_overlay(
                proposed,
                crate::repository_state::action_overrides(plan.delta().actions()),
            )?)
        });
        split(crate::validation::report(
            &crate::validation::CapturedValidation::from_image(&image),
            &crate::validation::ReportInputs {
                document_references: Vec::new(),
                gate_run_references: Vec::new(),
                now: Utc::now(),
                history: None,
            },
        ))
    }

    /// `Err` when `report` carries a structural failure.
    fn split(report: ValidationReport) -> std::result::Result<ValidationReport, ValidationReport> {
        match report.structural_failure {
            Some(_) => Err(report),
            None => Ok(report),
        }
    }

    /// A report's structural failure with its causes.
    fn failure(report: &ValidationReport) -> String {
        format!("{:#}", report.structural_failure.as_ref().unwrap())
    }

    /// A string-valued overlay change (create/replace with UTF-8 text).
    fn put(path: impl Into<String>, text: &str) -> (String, Option<Vec<u8>>) {
        (path.into(), Some(text.as_bytes().to_vec()))
    }

    /// Seed one issue holding an attested gate, and name its run.
    fn seed_attested_gate_run(
        executor: &mut crate::commands::CommandExecutor<JsonFileStorage>,
    ) -> (
        crate::domain::identity::IssueId,
        crate::domain::identity::GateRunId,
    ) {
        seed_fixture_issue(
            executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let key: GateKey = "attested".parse().unwrap();
        executor
            .gates()
            .define_gate(
                &key,
                "Attested".to_string(),
                String::new(),
                crate::declarations::GateStage::Postcheck,
                crate::declarations::GateMode::Manual,
                None,
                100,
            )
            .unwrap();
        let issue = executor.storage().list_issues().unwrap().remove(0);
        executor.gates().add_gate(&issue.id, &key).unwrap();
        executor
            .gates()
            .pass_gate(&issue.id, &key, Some("human:test".to_string()), false)
            .unwrap();
        let run_id = executor
            .storage()
            .load_issue(&issue.id)
            .unwrap()
            .gates_status[&key]
            .run_id
            .clone()
            .unwrap();
        (issue.id, run_id)
    }

    #[test]
    fn test_live_and_identity_overlay_preserve_validation_results() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let plain = validate_live(&executor).unwrap();
        let planned = validate_overlaid::<&str>(&executor, []).unwrap();
        assert_eq!(plain.passes, planned.passes);
        assert_eq!(plain.rule_report(), planned.rule_report());
        assert_eq!(plain.passes.len(), 8);
    }

    #[test]
    fn test_validate_live_reports_a_gate_run_that_does_not_reproduce() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        let (issue_id, run_id) = seed_attested_gate_run(&mut executor);
        let path = VirtualPath::gate_run_record(&issue_id, &run_id);
        let stored = read_fixture(&executor, &path.repository_relative()).unwrap();
        let mut raw: serde_json::Value = serde_json::from_slice(&stored).unwrap();
        raw["retired_key"] = serde_json::Value::Bool(true);
        raw["origin"] = serde_json::json!({ "kind": "not-a-recorded-origin" });
        std::fs::write(
            data_path(&executor, &path),
            serde_json::to_vec(&raw).unwrap(),
        )
        .unwrap();

        let error = failure(&validate_live(&executor).unwrap_err());

        assert!(
            error.contains("record-fidelity") && error.contains(run_id.as_str()),
            "{error}"
        );
    }

    #[test]
    fn test_validate_live_reports_a_verdict_record_that_does_not_reproduce() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        let (issue_id, run_id) = seed_attested_gate_run(&mut executor);
        let path = VirtualPath::gate_verdict_record(
            &"tests".parse().unwrap(),
            &crate::domain::repository_inputs::InputsDigest::try_from("d".repeat(64)).unwrap(),
        );
        let file = data_path(&executor, &path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let record = crate::domain::GateVerdictRecord { issue_id, run_id };
        std::fs::write(&file, serde_json::to_vec(&record).unwrap()).unwrap();

        let error = failure(&validate_live(&executor).unwrap_err());

        assert!(
            error.contains("record-fidelity") && error.contains(&path.repository_relative()),
            "{error}"
        );
    }

    #[test]
    fn test_overlay_validation_does_not_read_gate_run_records() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        let (issue_id, run_id) = seed_attested_gate_run(&mut executor);
        std::fs::write(
            data_path(&executor, &VirtualPath::gate_run_record(&issue_id, &run_id)),
            "not json",
        )
        .unwrap();

        validate_overlaid::<&str>(&executor, []).unwrap();
    }

    #[test]
    fn test_overlay_config_ignores_disagreeing_live_bytes() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        std::fs::write(data_path(&executor, &VirtualPath::CONFIG), "not toml = [").unwrap();
        assert!(validate_overlaid(
            &executor,
            [put(VirtualPath::CONFIG.repository_relative(), "[type_hierarchy.types]\ntask = 4\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n")],
        )
        .is_ok());
    }

    #[test]
    fn test_overlay_templates_ignore_disagreeing_live_bytes() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        std::fs::write(
            data_path(&executor, &VirtualPath::TEMPLATES),
            "not toml = [",
        )
        .unwrap();
        assert!(validate_overlaid(
            &executor,
            [put(
                VirtualPath::TEMPLATES.repository_relative(),
                "templates = []\n"
            )]
        )
        .is_ok());
        assert!(validate_live(&executor).is_err());
    }

    #[test]
    fn test_overlay_rules_ignore_disagreeing_live_bytes() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let rules = read_fixture(&executor, &VirtualPath::RULES.repository_relative()).unwrap();
        std::fs::write(data_path(&executor, &VirtualPath::RULES), "not toml = [").unwrap();
        assert!(validate_overlaid(
            &executor,
            [(VirtualPath::RULES.repository_relative(), Some(rules))]
        )
        .is_ok());
        assert!(validate_live(&executor)
            .unwrap()
            .rule_report()
            .findings
            .iter()
            .any(|finding| finding.rule == "rules-file"));
    }

    #[test]
    fn test_overlay_rules_and_referenced_schema_ignore_disagreeing_live_schema() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let schema_path = VirtualPath::schema("planned.json").unwrap();
        let rules = format!(
            "[[rules]]\nname = \"planned-schema\"\nseverity = \"error\"\nassert = {{ json-schema = {:?} }}\n",
            schema_path.relative().as_str(),
        );
        std::fs::create_dir_all(data_path(&executor, &VirtualPath::SCHEMAS)).unwrap();
        std::fs::write(data_path(&executor, &VirtualPath::RULES), &rules).unwrap();
        std::fs::write(data_path(&executor, &schema_path), "not json").unwrap();
        assert!(validate_materialized_overlaid(
            &executor,
            [
                put(VirtualPath::RULES.repository_relative(), &rules),
                put(schema_path.repository_relative(), "{}"),
            ],
        )
        .is_ok());
        assert!(validate_live(&executor)
            .unwrap()
            .rule_report()
            .findings
            .iter()
            .any(|finding| finding.rule == "rules-file"
                && finding.message.contains("not valid JSON")));
    }

    #[test]
    fn test_overlay_gate_registry_ignores_disagreeing_live_registry() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        std::fs::write(data_path(&executor, &VirtualPath::GATES), "not toml = [").unwrap();
        assert!(validate_overlaid(
            &executor,
            [put(VirtualPath::GATES.repository_relative(), "")]
        )
        .is_ok());
    }

    #[test]
    fn test_overlay_index_ignores_disagreeing_live_bytes() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let index = read_fixture(&executor, &VirtualPath::INDEX.repository_relative()).unwrap();
        std::fs::write(data_path(&executor, &VirtualPath::INDEX), "not json").unwrap();
        assert!(validate_overlaid(
            &executor,
            [(VirtualPath::INDEX.repository_relative(), Some(index))],
        )
        .is_ok());
    }

    #[test]
    fn test_validate_live_reports_an_unparseable_event_log() {
        let (_repo, executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        std::fs::write(data_path(&executor, &VirtualPath::EVENTS), "not jsonl\n").unwrap();

        let error = failure(&validate_live(&executor).unwrap_err());

        assert!(
            error.contains("record-fidelity")
                && error.contains(&VirtualPath::EVENTS.repository_relative())
                && error.contains("line 1"),
            "{error}"
        );
    }

    #[test]
    fn test_overlay_records_dag_and_gate_integrity_judge_planned_bytes() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let id = executor.storage().list_issues().unwrap().remove(0).id;
        let mut issue: Issue = serde_json::from_slice(
            &read_fixture(&executor, &issue_path(&id).repository_relative()).unwrap(),
        )
        .unwrap();
        issue.dependencies = vec![crate::test_utils::issue_id(
            0x424157f2ba6b7bb89e05938a9dbccee5,
        )];
        issue.gates_required = vec!["planned".parse().unwrap()];
        let bad = serde_json::to_vec_pretty(&issue).unwrap();
        let error = failure(
            &validate_overlaid(
                &executor,
                [
                    (issue_path(&id).repository_relative(), Some(bad)),
                    (
                        VirtualPath::GATES.repository_relative().to_string(),
                        Some(b"[[gates]]\nkey = \"planned\"\ntitle = \"p\"\ndescription = \"\"\nstage = \"postcheck\"\nmode = \"manual\"\n".to_vec()),
                    ),
                ],
            )
            .unwrap_err()
        );
        assert!(
            error.contains("repository-integrity")
                && error.contains(issue.dependencies[0].as_str()),
            "{error}"
        );
    }

    #[test]
    fn test_overlay_namespace_and_hierarchy_judge_planned_config() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let report = validate_materialized_overlaid(
            &executor,
            [put(
                VirtualPath::CONFIG.repository_relative(),
                "[type_hierarchy.types]\nepic = 2\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
            )],
        )
        .unwrap();
        assert!(report.rule_report().has_errors());
        assert!(report
            .rule_report()
            .findings
            .iter()
            .any(|finding| finding.rule == "type-hierarchy-known"));
    }

    #[test]
    fn test_overlay_item_links_judge_planned_registry_deletion() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let config = format!(
            "[type_hierarchy.types]\ntask = 4\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n[namespaces.enforces]\ndescription = \"Item link\"\nunique = false\n{}",
            crate::test_utils::shipped_item_kind_tables(&["invariant"])
        );
        let invariants = "[[invariants]]\nid = \"planned\"\nstatement = \"planned bytes win\"\nkind = \"advisory\"\n";
        std::fs::write(
            data_path(&executor, &VirtualPath::CONFIG),
            config.as_bytes(),
        )
        .unwrap();
        std::fs::write(data_path(&executor, &VirtualPath::INVARIANTS), invariants).unwrap();
        let id = &executor.storage().list_issues().unwrap().remove(0).id;
        let mut issue: Issue = serde_json::from_slice(
            &read_fixture(&executor, &issue_path(id).repository_relative()).unwrap(),
        )
        .unwrap();
        issue
            .labels
            .push("enforces:@/invariant/planned".to_string());
        std::fs::write(
            data_path(&executor, &issue_path(id)),
            serde_json::to_vec_pretty(&issue).unwrap(),
        )
        .unwrap();

        executor.validation().validate_with_fix(false).unwrap();
        let live = validate_live(&executor).unwrap();
        assert!(!live.rule_report().has_errors(), "{:?}", live.rule_report());
        let planned = validate_materialized_overlaid(
            &executor,
            [(VirtualPath::INVARIANTS.repository_relative(), None)],
        )
        .unwrap();
        assert!(planned.rule_report().findings.iter().any(|finding| {
            finding.rule == crate::validation::report::BuiltInPass::DanglingItemLink.as_str()
        }));
    }

    #[test]
    fn test_overlay_projection_rejects_stale_planned_target_despite_live_state() {
        let (_repo, mut executor) = crate::test_utils::setup_test_repo_with_config(
            "[type_hierarchy.types]\ntask = 4\n\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n",
        )
        .unwrap();
        executor.validation().validate_with_fix(false).unwrap();
        seed_fixture_issue(
            &mut executor,
            "Root",
            "## Success Criteria\n\n- [hard] REQ-01: planned bytes\n",
            vec!["type:task".to_string()],
        );
        let config = format!(
            "[type_hierarchy.types]\ntask = 4\n[namespaces.type]\ndescription = \"Issue type\"\nunique = true\n{}\n\
             [projection.invariants]\nkind = \"invariant\"\ntarget = \"INVARIANTS.md\"\nmode = \"separate-file\"\nstyle = \"full\"\n",
            crate::test_utils::shipped_item_kind_tables(&["invariant"])
        );
        let invariants = "[[invariants]]\nid = \"planned\"\nstatement = \"planned bytes win\"\nkind = \"advisory\"\n";
        let error = failure(
            &validate_overlaid(
                &executor,
                [
                    put(VirtualPath::CONFIG.repository_relative(), &config),
                    put(VirtualPath::INVARIANTS.repository_relative(), invariants),
                    put("INVARIANTS.md", "stale planned projection\n"),
                ],
            )
            .unwrap_err(),
        );
        assert!(
            error.contains("derived-materialization validation pass"),
            "{error}"
        );
    }

    /// The `gate-run-reference` findings `report` holds, as wire findings.
    fn gate_run_reference_findings(
        report: &crate::validation::RuleReport,
    ) -> Vec<&crate::validation::ReportedFinding> {
        report
            .findings
            .iter()
            .filter(|finding| {
                finding.rule == crate::validation::report::BuiltInPass::GateRunReference.as_str()
            })
            .collect()
    }

    #[test]
    fn test_validate_repository_report_reports_each_gate_state_naming_an_absent_run() {
        use crate::commands::test_helpers::{seed_issue_naming_absent_runs, setup};
        let executor = setup();
        let runs = [
            ("tests", crate::test_utils::gate_run_id(1)),
            ("review", crate::test_utils::gate_run_id(2)),
        ];
        let issue = seed_issue_naming_absent_runs(executor.storage(), 1, &runs);

        let report = executor
            .validation()
            .validate_repository_report()
            .unwrap()
            .rule_report();

        let findings = gate_run_reference_findings(&report);
        assert_eq!(findings.len(), runs.len(), "{findings:?}");
        for (key, run) in &runs {
            assert_eq!(
                findings
                    .iter()
                    .filter(|finding| finding.is_error()
                        && finding.issue_id.as_ref() == Some(&issue.id)
                        && finding.message.contains(issue.id.as_str())
                        && finding.message.contains(&format!("'{key}'"))
                        && finding.message.contains(run.as_str()))
                    .count(),
                1,
                "{findings:?}"
            );
        }
    }

    #[test]
    fn test_selection_report_issue_view_reports_its_issues_absent_run_finding() {
        use crate::commands::test_helpers::{seed_issue_naming_absent_runs, setup};
        use crate::validation::report::Selection;
        let executor = setup();
        let selected = seed_issue_naming_absent_runs(
            executor.storage(),
            1,
            &[("tests", crate::test_utils::gate_run_id(1))],
        );
        seed_issue_naming_absent_runs(
            executor.storage(),
            2,
            &[("tests", crate::test_utils::gate_run_id(2))],
        );
        let whole = executor
            .validation()
            .validate_repository_report()
            .unwrap()
            .rule_report();
        let selection = Selection::Issue(selected.id.as_str().parse().unwrap());

        let view = executor
            .validation()
            .selection_report(&selection)
            .unwrap()
            .select(&selection)
            .unwrap();

        let expected = gate_run_reference_findings(&whole)
            .into_iter()
            .filter(|finding| finding.issue_id.as_ref() == Some(&selected.id))
            .collect::<Vec<_>>();
        assert_eq!(expected.len(), 1, "{whole:?}");
        assert_eq!(gate_run_reference_findings(&view), expected);
    }

    #[test]
    fn test_validation_reports_no_absent_run_in_any_view_when_run_records_are_machine_local() {
        use crate::commands::test_helpers::{
            seed_issue_naming_absent_runs, setup_with_gate_run_records,
        };
        use crate::validation::report::Selection;
        let executor = setup_with_gate_run_records(crate::config::RecordResidence::MachineLocal);
        let issue = seed_issue_naming_absent_runs(
            executor.storage(),
            1,
            &[("tests", crate::test_utils::gate_run_id(1))],
        );
        let selection = Selection::Issue(issue.id.as_str().parse().unwrap());

        let whole = executor
            .validation()
            .validate_repository_report()
            .unwrap()
            .rule_report();
        let view = executor
            .validation()
            .selection_report(&selection)
            .unwrap()
            .select(&selection)
            .unwrap();

        for report in [&whole, &view] {
            assert!(gate_run_reference_findings(report).is_empty(), "{report:?}");
        }
    }

    #[test]
    fn test_discover_gate_run_references_requests_no_record_when_run_records_are_machine_local() {
        use crate::config::RecordResidence;
        let issue = crate::commands::test_helpers::seed_issue_naming_absent_runs(
            &crate::storage::InMemoryStorage::new(),
            1,
            &[("tests", crate::test_utils::gate_run_id(1))],
        );
        let requested = |residence| {
            let mut spec =
                crate::repository_state::CaptureSpec::new([], MUTATION_CAPTURE_BUDGET).unwrap();
            discover_gate_run_references(residence, [&issue], &mut spec).unwrap();
            spec.paths().count()
        };

        assert_eq!(requested(RecordResidence::MachineLocal), 0);
        assert_eq!(requested(RecordResidence::Repository), 1);
    }

    #[test]
    fn test_validate_repository_report_reports_no_absent_run_when_every_named_run_exists() {
        use crate::commands::test_helpers::{seed_issue, setup};
        let executor = setup();
        let key: GateKey = "tests".parse().unwrap();
        crate::test_harness::seed_memory_gate_keys(executor.storage(), std::slice::from_ref(&key));
        let issue = crate::domain::Issue::draft(
            crate::test_utils::issue_id(1),
            "Gated".to_string(),
            String::new(),
        );
        seed_issue(executor.storage(), issue.clone());
        executor.gates().add_gate(&issue.id, &key).unwrap();
        executor
            .gates()
            .pass_gate(&issue.id, &key, Some("human:test".to_string()), false)
            .unwrap();
        let stored = executor.storage().load_issue(&issue.id).unwrap();
        assert!(!stored.named_gate_runs().is_empty());

        let report = executor
            .validation()
            .validate_repository_report()
            .unwrap()
            .rule_report();

        assert!(
            gate_run_reference_findings(&report).is_empty(),
            "{report:?}"
        );
    }
}
