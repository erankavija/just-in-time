//! Addressable-item query operations (`jit item list/show/search/resolve`).

use super::*;
use crate::config::SourceOfTruth;
use crate::domain::identity::IssueIdPrefix;
use crate::domain::item::{
    index_items, index_project_sources, load_toml_scope_items, parse_kind_segmented_address,
    resolve_item_kinds, resolve_kind_alias, resolve_sugar_address, AddressableItem,
    IssueItemAddress, ItemError, ItemKind, ProjectSource, Scope, ISSUE_ADDRESS_SEGMENT,
    PROJECT_SCOPE_SENTINEL,
};
use crate::errors::{InvalidArgumentError, ItemNotFoundError};

pub enum ItemsKey {}

impl CollectionKey for ItemsKey {
    const KEY: &'static str = "items";
    const SCHEMA_NAME: Option<&'static str> = Some("ItemListResult");
}

pub type ItemListResult = ListEnvelope<ItemsKey, AddressableItem>;

/// Result of a `jit item show` / `resolve` query for one qualified id.
///
/// `issue_full_id` / `issue_title` are populated only for an issue-scoped item;
/// for a project-scoped item (`@/<kind>/<self-id>`) both are `None`, since no single
/// issue owns it (REQ-01).
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct ItemShowResult {
    /// The resolved addressable item.
    pub item: AddressableItem,
    /// Full id of the owning issue, or `None` for a project-scoped item.
    pub issue_full_id: Option<IssueId>,
    /// Title of the owning issue, or `None` for a project-scoped item.
    pub issue_title: Option<String>,
}

/// An address classified for project or issue item lookup.
enum ResolvedItemAddress {
    /// A project-scope address `@/<kind>/<self-id>` of an explicit kind.
    Project {
        kind: String,
        self_id: String,
    },
    Issue(IssueItemAddress),
}

pub struct ItemOps<'a, S: IssueStore> {
    pub(super) exec: &'a CommandExecutor<S>,
}

impl<S: IssueStore> CommandExecutor<S> {
    pub fn items(&self) -> ItemOps<'_, S> {
        ItemOps { exec: self }
    }
}

type Declarations = crate::repository_state::CapturedRepositoryDeclarations;

struct ItemCapture {
    declarations: Declarations,
    image: crate::repository_state::RepositoryImage,
}

impl<S: IssueStore + crate::storage::RepositoryStateStore> ItemOps<'_, S> {
    /// Capture the declarations and every project kind's source
    /// ([`project_source`]) in one snapshot. A declaration that does not parse,
    /// or a source path outside the repository, is reported as an invalid
    /// argument.
    fn capture(&self) -> Result<ItemCapture> {
        self.capture_kinds(&|_| true)
    }

    /// [`capture`](Self::capture) of the project sources of the kinds `select` admits.
    fn capture_kinds(&self, select: &dyn Fn(&ItemKind) -> bool) -> Result<ItemCapture> {
        let layout = self.exec.require_layout()?;
        self.exec
            .captured_declarations_with(|declarations| {
                Self::item_kinds(declarations)?
                    .iter()
                    .filter(|kind| select(kind))
                    .filter_map(project_source)
                    .map(|source| {
                        layout
                            .classify_repository_relative(source)
                            .map_err(|error| {
                                crate::errors::InvalidArgumentError::new(format!(
                                    "invalid item source '{source}': {error}"
                                ))
                                .into()
                            })
                    })
                    .collect()
            })
            .map(|(declarations, image)| ItemCapture {
                declarations,
                image,
            })
            .map_err(|error| {
                match error.downcast::<crate::repository_state::DeclarationParseError>() {
                    Ok(error) => configuration_argument_error(error).into(),
                    Err(error) => error,
                }
            })
    }

    /// The canonical addresses of project kind `kind`'s items, read from its
    /// declared source alone.
    pub fn project_kind_addresses(&self, kind: &str) -> Result<Vec<String>> {
        let select = |declared: &ItemKind| declared.name() == kind;
        let captured = self.capture_kinds(&select)?;
        Ok(self
            .project_items_of(&captured, &select)?
            .into_iter()
            .map(|item| item.qualified_id)
            .collect())
    }

    /// The canonical addresses of every project kind's items, by kind name,
    /// read from their declared sources: what a cache of link resolution
    /// compares to see whether a source changed.
    pub fn project_addresses(&self) -> Result<std::collections::BTreeMap<String, Vec<String>>> {
        self.kinds()?
            .iter()
            .filter(|kind| kind.kind_scope().is_project())
            .map(|kind| {
                Ok((
                    kind.name().to_string(),
                    self.project_kind_addresses(kind.name())?,
                ))
            })
            .collect()
    }

    /// The declared item kinds, in name order, from one capture of the
    /// declarations. An invalid `[item_kinds]` table is an invalid argument.
    pub fn kinds(&self) -> Result<Vec<ItemKind>> {
        Self::item_kinds(&self.exec.captured_declarations()?)
    }

    /// Resolve the effective item kinds from the captured `[item_kinds]` registry.
    ///
    /// The engine bakes in no kinds: with no `[item_kinds]` table the result is
    /// empty (see [`resolve_item_kinds`]). A profile package or repository-authored
    /// config can supply the table.
    fn item_kinds(declarations: &Declarations) -> Result<Vec<ItemKind>> {
        resolve_item_kinds(declarations.config().item_kinds.as_ref()).map_err(|err| {
            crate::errors::InvalidArgumentError::new(format!(
                "invalid [item_kinds] configuration: {err}"
            ))
            .into()
        })
    }

    /// Canonicalize a kind name or config-declared alias to the registry name it
    /// addresses ([`resolve_kind_alias`]), or return the input verbatim when it
    /// matches no configured kind.
    fn canonical_kind_name(declarations: &Declarations, name: &str) -> Result<String> {
        let kinds = Self::item_kinds(declarations)?;
        Ok(resolve_kind_alias(&kinds, name).unwrap_or(name).to_string())
    }

    /// Project-scope kinds read a config-declared file, not issue descriptions, so
    /// indexing an issue must apply only issue-scope kinds — otherwise a project
    /// kind's id-pattern could spuriously match an issue line and collide with an
    /// issue-scope self-id.
    fn issue_item_kinds(declarations: &Declarations) -> Result<Vec<ItemKind>> {
        Ok(Self::item_kinds(declarations)?
            .into_iter()
            .filter(|k| !k.kind_scope().is_project())
            .collect())
    }

    /// An unknown kind name yields an empty result (not an error) so callers can probe freely.
    pub fn list_items(&self, kind_filter: Option<&str>) -> Result<ItemListResult> {
        let captured = self.capture()?;
        let declarations = &captured.declarations;
        let canonical_filter: Option<String> = match kind_filter {
            Some(f) => Some(Self::canonical_kind_name(declarations, f)?),
            None => None,
        };
        let filter = canonical_filter.as_deref();
        let kinds: Vec<ItemKind> = Self::issue_item_kinds(declarations)?
            .into_iter()
            .filter(|k| filter.is_none_or(|f| k.name() == f))
            .collect();
        let repo_format = declarations.config().content_format();
        let mut issues = self.exec.storage.list_issues()?;
        issues.sort_by_key(|a| a.short_id());

        // Project-scope (`@`) items first, then issue-scope items in short-id
        // order, so both substrates surface through one list (REQ-01). The same
        // `kind_filter` applies to both substrates.
        let mut items = Vec::new();
        items.extend(
            self.project_items(&captured)?
                .into_iter()
                .filter(|i| filter.is_none_or(|f| i.kind == f)),
        );
        for issue in &issues {
            let parser = crate::document::content_parser_for(issue.content_format, repo_format)
                .map_err(|err| {
                    anyhow!(
                        "cannot parse description of issue {}: {err}",
                        issue.short_id()
                    )
                })?;
            let indexed = index_items(issue, &kinds, parser.as_ref())
                .with_context(|| format!("indexing items of issue {} failed", issue.short_id()))?;
            items.extend(indexed);
        }
        Ok(ItemListResult::new(items))
    }

    /// The items issue `id` declares, reading that one record.
    pub fn items_declared_by(&self, id: &IssueId) -> Result<ItemListResult> {
        let captured = self.capture()?;
        let issue = self.exec.storage.load_issue(id)?;
        Ok(ItemListResult::new(Self::issue_items(
            &captured.declarations,
            &issue,
        )?))
    }

    /// Search addressable items whose self-id or text contains `query`
    /// (case-insensitive), optionally narrowed to one kind.
    ///
    /// An empty `query` matches every item, so the `kind_filter` can be used
    /// alone.
    pub fn search_items(&self, query: &str, kind_filter: Option<&str>) -> Result<ItemListResult> {
        let q = query.to_lowercase();
        let all = self.list_items(kind_filter)?;
        let items: Vec<AddressableItem> = all
            .items
            .into_iter()
            .filter(|item| {
                q.is_empty()
                    || item.self_id.to_lowercase().contains(&q)
                    || item.text.to_lowercase().contains(&q)
                    || item.qualified_id.to_lowercase().contains(&q)
            })
            .collect();
        Ok(ItemListResult::new(items))
    }

    fn captured_source(&self, captured: &ItemCapture, rel: &str) -> Result<Option<String>> {
        let path = self
            .exec
            .require_layout()?
            .classify_repository_relative(rel)?;
        captured
            .image
            .file_bytes(&path)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| {
                bytes
                    .map(|bytes| String::from_utf8(bytes.to_vec()).map_err(anyhow::Error::from))
                    .transpose()
            })
            .with_context(|| format!("cannot read item source '{rel}'"))
    }

    /// An absent source contributes no items; an unreadable one is an error.
    fn project_items(&self, captured: &ItemCapture) -> Result<Vec<AddressableItem>> {
        self.project_items_of(captured, &|_| true)
    }

    /// [`project_items`](Self::project_items) of the kinds `select` admits,
    /// whose sources `captured` holds.
    fn project_items_of(
        &self,
        captured: &ItemCapture,
        select: &dyn Fn(&ItemKind) -> bool,
    ) -> Result<Vec<AddressableItem>> {
        let declarations = &captured.declarations;
        let mut sources = Vec::new();
        let mut registry_items = Vec::new();
        for kind in Self::item_kinds(declarations)?
            .into_iter()
            .filter(|kind| select(kind))
        {
            let Some(rel) = project_source(&kind) else {
                continue;
            };
            let Some(text) = self.captured_source(captured, rel)? else {
                continue;
            };
            match (kind.source_of_truth(), kind.toml_source()) {
                (SourceOfTruth::RegistryFirst, Some(descriptor)) => {
                    let rows = load_toml_scope_items(kind.name(), descriptor, &text).with_context(
                        || {
                            format!(
                                "cannot project toml source '{rel}' for item kind '{}'",
                                kind.name()
                            )
                        },
                    )?;
                    registry_items.extend(rows);
                }
                // `project_source` names a registry only through its descriptor.
                (SourceOfTruth::RegistryFirst, None) => {}
                (SourceOfTruth::MarkdownFirst, _) => sources.push(ProjectSource {
                    kind,
                    markdown: text,
                }),
            }
        }

        let repo_format = declarations.config().content_format();
        // Project-scope source files use the repo's content format (Markdown by
        // default); reuse the same parser selection as issue descriptions.
        let parser = crate::document::content_parser_for(None, repo_format)
            .map_err(|err| anyhow!("cannot parse project-scope source: {err}"))?;
        index_project_sources(&sources, registry_items, parser.as_ref())
            .map_err(|err| anyhow!("indexing project-scope items failed: {err}"))
    }

    /// Every minted qualified id (`@/<kind>/<self-id>` for project scope,
    /// `@/issue/<short-id>/<kind>/<self-id>` for issue scope) is itself an explicit
    /// kind-segmented address, so `jit item show` round-trips every id `jit item
    /// list` prints.
    ///
    /// A request for a kind that does not own the matched
    /// self-id in that scope is a descriptive not-found error, never a fallback to a
    /// different kind's item.
    pub fn show_item(&self, qualified: &str) -> Result<ItemShowResult> {
        let captured = self.capture()?;
        self.resolve_item(&captured, qualified)
            .map_err(|error| self.with_repair_hint(&captured, qualified, error))
    }

    /// The item `qualified` addresses in the captured image.
    /// The item `qualified` names, as [`resolve_item_address`] decides over a
    /// lookup backed by storage and `captured`; when it names none, the
    /// failure [`explain_unresolved`](Self::explain_unresolved) reports.
    fn resolve_item(&self, captured: &ItemCapture, qualified: &str) -> Result<ItemShowResult> {
        let declarations = &captured.declarations;
        let lookup = StoredItems {
            ops: self,
            captured,
            items: Default::default(),
        };
        let local = crate::config_manager::project_name_from_config(declarations.config());
        if let Ok(Some(address)) = crate::domain::item::resolve_item_address(
            qualified,
            &Self::item_kinds(declarations)?,
            local,
            &lookup,
        ) {
            return lookup.show(&address);
        }
        match self.explain_unresolved(captured, qualified) {
            Err(error) => Err(error),
            Ok(_) => {
                Err(ItemNotFoundError::new(format!("'{qualified}' names no single item")).into())
            }
        }
    }

    /// Why `qualified` names no item: a malformed address, an unresolvable
    /// issue scope, no item of that kind and self-id, or a self-id several
    /// kinds share. Reporting only; [`resolve_item`](Self::resolve_item) decides.
    fn explain_unresolved(
        &self,
        captured: &ItemCapture,
        qualified: &str,
    ) -> Result<ItemShowResult> {
        let declarations = &captured.declarations;
        match Self::resolve_item_address(declarations, qualified)? {
            ResolvedItemAddress::Project { kind, self_id } => {
                let item = self
                    .project_items(captured)?
                    .into_iter()
                    .find(|i| i.kind == kind && i.self_id == self_id)
                    .ok_or_else(|| {
                        ItemNotFoundError::new(format!(
                            "project scope '@' declares no addressable item of kind '{kind}' \
                             with self-id '{self_id}'"
                        ))
                    })?;
                Ok(ItemShowResult {
                    item,
                    issue_full_id: None,
                    issue_title: None,
                })
            }
            ResolvedItemAddress::Issue(IssueItemAddress {
                issue_ref,
                kind,
                self_id,
            }) => {
                let full_id = self
                    .exec
                    .storage
                    .resolve_issue_id(&issue_ref)
                    .with_context(|| {
                        format!(
                            "cannot resolve issue scope '{}' in '{qualified}'",
                            issue_ref.as_str()
                        )
                    })?;
                let issue = self.exec.storage.load_issue(&full_id)?;
                let items = Self::issue_items(declarations, &issue)?;

                // An explicit or unambiguously-inferred kind filters by kind AND
                // self-id; an open kind (pattern-ambiguous sugar) filters by self-id
                // alone and reports a genuine multi-kind collision rather than
                // silently picking one.
                let mut matched: Vec<AddressableItem> = items
                    .into_iter()
                    .filter(|i| kind.as_deref().is_none_or(|k| i.kind == k) && i.self_id == self_id)
                    .collect();

                let item = match matched.len() {
                    1 => matched.remove(0),
                    0 => {
                        return Err(ItemNotFoundError::new(match &kind {
                            Some(k) => format!(
                                "issue {} declares no addressable item of kind '{k}' \
                                 with self-id '{self_id}'",
                                issue.short_id()
                            ),
                            None => format!(
                                "issue {} declares no addressable item with self-id '{self_id}'",
                                issue.short_id()
                            ),
                        })
                        .into());
                    }
                    _ => {
                        let kinds_found: Vec<&str> =
                            matched.iter().map(|i| i.kind.as_str()).collect();
                        return Err(anyhow!(
                            "self-id '{self_id}' in issue {} is ambiguous across kinds ({}); \
                             use the explicit '@/issue/<short-id>/<kind>/<self-id>' address",
                            issue.short_id(),
                            kinds_found.join(", ")
                        ));
                    }
                };

                Ok(ItemShowResult {
                    item,
                    issue_full_id: Some(full_id),
                    issue_title: Some(issue.title),
                })
            }
        }
    }

    fn resolve_item_address(
        declarations: &Declarations,
        qualified: &str,
    ) -> Result<ResolvedItemAddress> {
        if !qualified.starts_with(PROJECT_SCOPE_SENTINEL) {
            if !qualified.contains('/') {
                return Err(InvalidArgumentError::new(format!(
                    "'{qualified}' is not a qualified id; expected '<short-id>/<self-id>'"
                ))
                .into());
            }
            return resolve_sugar_address(qualified, &Self::item_kinds(declarations)?)
                .map(ResolvedItemAddress::Issue)
                .map_err(|err| address_error(qualified, err));
        }

        match parse_kind_segmented_address(qualified) {
            Ok(addr) => {
                let kind = Self::canonical_kind_name(declarations, &addr.kind)?;
                let scope = addr
                    .scope
                    .bind_local(crate::config_manager::project_name_from_config(
                        declarations.config(),
                    ))
                    .map_err(|err| address_error(qualified, err))?;
                match scope {
                    Scope::Project => Ok(ResolvedItemAddress::Project {
                        kind,
                        self_id: addr.self_id,
                    }),
                    Scope::Issue(issue_ref) => Ok(ResolvedItemAddress::Issue(IssueItemAddress {
                        issue_ref,
                        kind: Some(kind),
                        self_id: addr.self_id,
                    })),
                }
            }
            Err(parse_err) => Err(address_error(qualified, parse_err)),
        }
    }

    fn issue_items(declarations: &Declarations, issue: &Issue) -> Result<Vec<AddressableItem>> {
        let kinds = Self::issue_item_kinds(declarations)?;
        let repo_format = declarations.config().content_format();
        let parser = crate::document::content_parser_for(issue.content_format, repo_format)
            .map_err(|err| {
                anyhow!(
                    "cannot parse description of issue {}: {err}",
                    issue.short_id()
                )
            })?;
        index_items(issue, &kinds, parser.as_ref())
            .with_context(|| format!("indexing items of issue {} failed", issue.short_id()))
    }

    /// The issue `issue_ref` names, or `None` when it names no single issue.
    fn find_issue(&self, issue_ref: &str) -> Result<Option<Issue>> {
        issue_ref
            .parse::<IssueIdPrefix>()
            .ok()
            .and_then(|prefix| self.exec.storage.resolve_issue_id(&prefix).ok())
            .map(|id| self.exec.storage.load_issue(&id))
            .transpose()
    }

    /// `error` with its message extended by the repair hint for `qualified`,
    /// keeping its type and so its error code. A hint is the qualified ids of
    /// indexed items, so every address it names resolves. An input
    /// [`repair_target`] does not recognize, or a hint that cannot be
    /// computed, leaves `error` as it is.
    fn with_repair_hint(
        &self,
        captured: &ItemCapture,
        qualified: &str,
        error: anyhow::Error,
    ) -> anyhow::Error {
        let hint = Self::item_kinds(&captured.declarations)
            .ok()
            .and_then(|kinds| {
                repair_target(&kinds, qualified).map(|target| self.repair_hint(captured, target))
            });
        match hint {
            Some(Ok(hint)) => {
                let message = format!("{error}; {hint}");
                error.context(message)
            }
            _ => error,
        }
    }

    fn repair_hint(&self, captured: &ItemCapture, target: RepairTarget<'_>) -> Result<String> {
        let project_items = |keep: &dyn Fn(&AddressableItem) -> bool| -> Result<Vec<String>> {
            Ok(self
                .project_items(captured)?
                .into_iter()
                .filter(|item| keep(item))
                .map(|item| item.qualified_id)
                .collect())
        };
        let hints: Vec<String> = match target {
            RepairTarget::Bare(value) => {
                let issue = self
                    .find_issue(value)?
                    .map(|issue| Self::issue_hint(&captured.declarations, value, &issue))
                    .transpose()?;
                let items = project_items(&|item| item.self_id == value)?;
                issue
                    .into_iter()
                    .chain((!items.is_empty()).then(|| resolving_addresses(&items)))
                    .collect()
            }
            RepairTarget::Issue(issue_ref) => self
                .find_issue(issue_ref)?
                .map(|issue| Self::issue_hint(&captured.declarations, issue_ref, &issue))
                .transpose()?
                .into_iter()
                .collect(),
            RepairTarget::IssueSelfId { issue_ref, self_id } => {
                let items = match self.find_issue(issue_ref)? {
                    Some(issue) => Self::issue_items(&captured.declarations, &issue)?
                        .into_iter()
                        .filter(|item| item.self_id == self_id)
                        .map(|item| item.qualified_id)
                        .collect(),
                    None => Vec::new(),
                };
                (!items.is_empty())
                    .then(|| resolving_addresses(&items))
                    .into_iter()
                    .collect()
            }
            RepairTarget::ProjectItem { kind, self_id } => {
                let items = project_items(&|item| item.kind == kind && item.self_id == self_id)?;
                (!items.is_empty())
                    .then(|| resolving_addresses(&items))
                    .into_iter()
                    .collect()
            }
        };
        Ok(if hints.is_empty() {
            NO_MATCHING_ITEM.to_string()
        } else {
            hints.join("; ")
        })
    }

    /// The hint for an issue named where an item address was expected: the
    /// command that shows it and the qualified id of every item it declares.
    fn issue_hint(declarations: &Declarations, issue_ref: &str, issue: &Issue) -> Result<String> {
        let short_id = issue.short_id();
        let items: Vec<String> = Self::issue_items(declarations, issue)?
            .into_iter()
            .map(|item| item.qualified_id)
            .collect();
        let declared = if items.is_empty() {
            format!("issue {short_id} declares no addressable items")
        } else {
            format!("its items: {}", items.join(", "))
        };
        Ok(format!(
            "'{issue_ref}' names issue {short_id}; show it with 'jit issue show {short_id}'; \
             {declared}"
        ))
    }
}

const NO_MATCHING_ITEM: &str = "no matching item exists";

fn resolving_addresses(addresses: &[String]) -> String {
    format!("addresses that resolve: {}", addresses.join(", "))
}

/// A failed item-address input shape that a repair hint answers.
enum RepairTarget<'a> {
    /// A value without `/`: an issue reference or a project item's self-id.
    Bare(&'a str),
    /// `@/issue/<issue-ref>`: an issue reference alone.
    Issue(&'a str),
    /// `@/issue/<issue-ref>/<self-id>`: an issue address without its kind.
    IssueSelfId {
        issue_ref: &'a str,
        self_id: &'a str,
    },
    /// `<kind>/<self-id>` whose first segment is a project kind or alias;
    /// `kind` is the registry name.
    ProjectItem { kind: &'a str, self_id: &'a str },
}

fn repair_target<'a>(kinds: &'a [ItemKind], address: &'a str) -> Option<RepairTarget<'a>> {
    if let Some(rest) = address.strip_prefix(PROJECT_SCOPE_SENTINEL) {
        let segments: Vec<&str> = rest.split('/').collect();
        return match segments[..] {
            ["", ISSUE_ADDRESS_SEGMENT, issue_ref] => Some(RepairTarget::Issue(issue_ref)),
            ["", ISSUE_ADDRESS_SEGMENT, issue_ref, self_id] => {
                Some(RepairTarget::IssueSelfId { issue_ref, self_id })
            }
            _ => None,
        };
    }
    match address.split_once('/') {
        None => Some(RepairTarget::Bare(address)),
        Some((kind, self_id)) => kinds
            .iter()
            .find(|candidate| candidate.kind_scope().is_project() && candidate.matches_name(kind))
            .map(|kind| RepairTarget::ProjectItem {
                kind: kind.name(),
                self_id,
            }),
    }
}

/// One scope's items and the issue owning them, `None` for the project scope.
type ScopeItems = (Option<Issue>, Vec<AddressableItem>);

/// The items an address names, read through storage: an issue scope's
/// items from that issue's description, a project kind's from the capture.
struct StoredItems<'o, 'e, S: IssueStore> {
    ops: &'o ItemOps<'e, S>,
    captured: &'o ItemCapture,
    /// Items per scope key (an issue id, or `@` for the project scope), with
    /// the owning issue, read once.
    items: std::cell::RefCell<std::collections::HashMap<String, ScopeItems>>,
}

impl<S: IssueStore + crate::storage::RepositoryStateStore> StoredItems<'_, '_, S> {
    /// The items under the scope `address` names, and the issue owning them.
    fn under(&self, address: &str) -> Option<ScopeItems> {
        let parsed = crate::domain::item::parse_kind_segmented_address(address).ok()?;
        let key = match &parsed.scope {
            crate::domain::item::AddressScope::Issue(prefix) => self
                .ops
                .exec
                .storage
                .resolve_issue_id(prefix)
                .ok()?
                .to_string(),
            _ => PROJECT_SCOPE_SENTINEL.to_string(),
        };
        if !self.items.borrow().contains_key(&key) {
            let read = match parsed.scope {
                crate::domain::item::AddressScope::Issue(_) => {
                    let issue = self.ops.exec.storage.load_issue(&key.parse().ok()?).ok()?;
                    let items =
                        ItemOps::<S>::issue_items(&self.captured.declarations, &issue).ok()?;
                    (Some(issue), items)
                }
                _ => (None, self.ops.project_items(self.captured).ok()?),
            };
            self.items.borrow_mut().insert(key.clone(), read);
        }
        self.items.borrow().get(&key).cloned()
    }

    /// The item at canonical `address`, with its owning issue.
    fn show(&self, address: &str) -> Result<ItemShowResult> {
        let (issue, items) = self.under(address).unwrap_or_default();
        let item = items
            .into_iter()
            .find(|item| item.qualified_id == address)
            .ok_or_else(|| ItemNotFoundError::new(format!("no item at '{address}'")))?;
        Ok(ItemShowResult {
            item,
            issue_full_id: issue.as_ref().map(|issue| issue.id.clone()),
            issue_title: issue.map(|issue| issue.title),
        })
    }
}

impl<S: IssueStore + crate::storage::RepositoryStateStore> crate::domain::item::ItemLookup
    for StoredItems<'_, '_, S>
{
    fn issue_scope(&self, prefix: &IssueIdPrefix) -> std::result::Result<IssueIdPrefix, ItemError> {
        self.ops
            .exec
            .storage
            .resolve_issue_id(prefix)
            .ok()
            .and_then(|id| id.short_id().parse().ok())
            .ok_or_else(|| ItemError::IssueScopeNotFound {
                prefix: prefix.clone(),
            })
    }

    fn names_item(&self, address: &str) -> bool {
        self.under(address)
            .is_some_and(|(_, items)| items.iter().any(|item| item.qualified_id == address))
    }
}

/// The repository-relative source a project kind reads its items from: the
/// markdown `source` of a markdown-first kind, the `.toml` registry of a
/// registry-first kind; `None` for an issue-scope kind. Kind resolution rejects
/// a project kind without the source its `source-of-truth` needs.
fn project_source(kind: &ItemKind) -> Option<&str> {
    if !kind.kind_scope().is_project() {
        return None;
    }
    match kind.source_of_truth() {
        SourceOfTruth::MarkdownFirst => kind.source(),
        SourceOfTruth::RegistryFirst => kind.toml_source().map(|d| d.toml.as_str()),
    }
}

/// The failure to resolve `qualified`, typed by the caller error `error` is:
/// a malformed address is an invalid argument, a refused issue prefix keeps
/// the code it reports on an issue command, and another project's address is
/// not found.
fn address_error(qualified: &str, error: ItemError) -> anyhow::Error {
    let message = format!("cannot resolve item address '{qualified}': {error}");
    match error {
        ItemError::InvalidAddress { .. } => InvalidArgumentError::new(message).into(),
        ItemError::InvalidIssuePrefix(prefix) => anyhow::Error::new(prefix).context(message),
        ItemError::NotResolvable { .. } => ItemNotFoundError::new(message).into(),
        other => anyhow::Error::new(other).context(message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::test_helpers::{seed_issue, MemoryDeclarations};
    use crate::storage::InMemoryStorage;
    use crate::test_harness::seed_memory_repository_file;

    fn issue_with_criteria(title: &str, body: &str) -> Issue {
        crate::test_utils::fixture_issue(title.to_string(), body.to_string())
    }

    const GLOSSARY_CONFIG: &str = "[item_kinds.glossary]\n\
        section = \"success_criteria\"\n\
        id-pattern = \"GLOSS-[0-9]+\"\n\
        markers = []\n\
        link-namespaces = [\"defines\"]\n\
        scope = \"project\"\n\
        source = \"project-items.md\"\n\
        source-of-truth = \"markdown-first\"\n";

    const TWO_PROJECT_KINDS_CONFIG: &str = "[item_kinds.custom-rule]\n\
        section = \"success_criteria\"\n\
        id-pattern = \"[a-z][a-z-]*\"\n\
        markers = []\n\
        link-namespaces = [\"governs\"]\n\
        scope = \"project\"\n\
        source = \"rules.md\"\n\
        source-of-truth = \"markdown-first\"\n\
        \n\
        [item_kinds.custom-gate]\n\
        section = \"success_criteria\"\n\
        id-pattern = \"[a-z][a-z-]*\"\n\
        markers = []\n\
        link-namespaces = [\"checks\"]\n\
        scope = \"project\"\n\
        source = \"gates.md\"\n\
        source-of-truth = \"markdown-first\"\n";

    const POLICY_CONFIG: &str = "[item_kinds.policy]\n\
        section = \"success_criteria\"\n\
        id-pattern = \"POL-[0-9]+\"\n\
        markers = []\n\
        link-namespaces = [\"enforces\"]\n\
        scope = \"project\"\n\
        source = { toml = \"policies.toml\", table = \"policies\", id-field = \"id\", \
        text-field = \"statement\", link-fields = { enforces = \"enforced-by\" } }\n\
        source-of-truth = \"registry-first\"\n";

    #[test]
    fn test_list_items_across_repo() {
        let a = issue_with_criteria(
            "A",
            "## Success Criteria\n\n- [hard] REQ-01: a one\n- [hard] REQ-02: a two\n",
        );
        let b = issue_with_criteria("B", "## Success Criteria\n\n- [hard] REQ-01: b one\n");
        let storage = InMemoryStorage::new();
        seed_issue(&storage, a);
        seed_issue(&storage, b);
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );

        let result = exec.items().list_items(None).unwrap();
        assert_eq!(result.items.len(), 3);
        let qids: Vec<&str> = result
            .items
            .iter()
            .map(|i| i.qualified_id.as_str())
            .collect();
        assert!(qids.iter().filter(|q| q.ends_with("/REQ-01")).count() == 2);
    }

    #[test]
    fn test_items_declared_by_lists_what_the_repository_list_attributes_to_that_issue() {
        let a = issue_with_criteria(
            "A",
            "## Success Criteria\n\n- [hard] REQ-01: a one\n- [hard] REQ-02: a two\n",
        );
        let b = issue_with_criteria("B", "## Success Criteria\n\n- [hard] REQ-01: b one\n");
        let a_id = a.id.clone();
        let storage = InMemoryStorage::new();
        seed_issue(&storage, a);
        seed_issue(&storage, b);
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );

        let scope = a_id.short_id().to_string();
        let expected: Vec<_> = exec
            .items()
            .list_items(None)
            .unwrap()
            .items
            .into_iter()
            .filter(|item| item.scope == scope)
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(
            exec.items().items_declared_by(&a_id).unwrap().items,
            expected
        );
    }

    #[test]
    fn test_list_items_kind_filter_unknown_is_empty() {
        let a = issue_with_criteria("A", "## Success Criteria\n\n- [hard] REQ-01: a\n");
        let storage = InMemoryStorage::new();
        seed_issue(&storage, a);
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        assert_eq!(
            exec.items()
                .list_items(Some("nonexistent"))
                .unwrap()
                .count(),
            0
        );
        assert_eq!(
            exec.items()
                .list_items(Some("requirement"))
                .unwrap()
                .count(),
            1
        );
    }

    #[test]
    fn test_list_items_kind_filter_excludes_items_of_other_shipped_kinds() {
        let a = issue_with_criteria(
            "A",
            "## Success Criteria\n\n- [hard] REQ-01: first\n- [hard] REQ-02: second\n",
        );
        let storage = InMemoryStorage::new();
        seed_issue(&storage, a);
        let config = crate::test_utils::shipped_item_kinds_toml();
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                gates: Some(TWO_GATES),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );

        let all = exec.items().list_items(None).unwrap();
        assert!(all.items.iter().any(|i| i.kind == "gate"));
        let requirements = exec.items().list_items(Some("requirement")).unwrap();
        assert_eq!(requirements.items.len(), 2);
        assert!(requirements.items.iter().all(|i| i.kind == "requirement"));
    }

    #[test]
    fn test_search_items_matches_text_and_id() {
        let a = issue_with_criteria(
            "A",
            "## Success Criteria\n\n- [hard] REQ-01: atomic writes\n- [hard] REQ-02: cycle check\n",
        );
        let storage = InMemoryStorage::new();
        seed_issue(&storage, a);
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        assert_eq!(
            exec.items().search_items("atomic", None).unwrap().count(),
            1
        );
        assert_eq!(
            exec.items().search_items("REQ-02", None).unwrap().count(),
            1
        );
        assert_eq!(exec.items().search_items("", None).unwrap().count(), 2);
    }

    #[test]
    fn test_show_item_resolves_by_qualified_id() {
        let a = issue_with_criteria("A", "## Success Criteria\n\n- [hard] REQ-01: a one\n");
        let short = a.short_id();
        let a_id = a.id.clone();
        let storage = InMemoryStorage::new();
        seed_issue(&storage, a);
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );

        let shown = exec.items().show_item(&format!("{short}/REQ-01")).unwrap();
        assert_eq!(shown.item.self_id, "REQ-01");
        assert_eq!(
            shown.item.qualified_id,
            format!("@/issue/{short}/requirement/REQ-01")
        );
        assert_eq!(shown.issue_title.as_deref(), Some("A"));
        assert_eq!(shown.issue_full_id.as_ref(), Some(&a_id));
    }

    #[test]
    fn test_show_item_resolves_project_scope() {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: all writes are atomic\n",
        );
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(GLOSSARY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );
        let shown = exec.items().show_item("@/glossary/GLOSS-01").unwrap();
        assert_eq!(shown.item.self_id, "GLOSS-01");
        assert_eq!(shown.item.qualified_id, "@/glossary/GLOSS-01");
        assert_eq!(shown.item.scope, "@");
        assert_eq!(shown.item.kind, "glossary");
        assert_eq!(shown.issue_full_id, None);
        assert_eq!(shown.issue_title, None);
    }

    #[test]
    fn test_show_item_project_scope_missing_self_id_errors() {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: x\n",
        );
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(GLOSSARY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@/glossary/GLOSS-99").unwrap_err();
        assert!(err.to_string().contains("project scope"));
        assert!(err.to_string().contains("no addressable item"));
    }

    #[test]
    fn test_show_item_project_scope_absent_source_is_graceful() {
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(GLOSSARY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@/glossary/GLOSS-01").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("project scope"));
        assert!(!msg.contains("resolve issue scope"));
    }

    #[test]
    fn test_show_item_same_self_id_distinct_scopes() {
        let issue = crate::test_utils::fixture_issue(
            "A".to_string(),
            "## Success Criteria\n\n- [hard] GLOSS-01: issue one\n".to_string(),
        );
        let short = issue.short_id();
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: project one\n",
        );
        seed_issue(&storage, issue);
        let config = format!(
            "{GLOSSARY_CONFIG}\n[item_kinds.issue-glossary]\n\
             section = \"success_criteria\"\n\
             id-pattern = \"GLOSS-[0-9]+\"\n\
             markers = [\"[hard]\"]\n\
             link-namespaces = [\"satisfies\"]\n\
             scope = \"issue\"\n\
             source-of-truth = \"markdown-first\"\n"
        );
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );

        let from_issue = exec
            .items()
            .show_item(&format!("{short}/GLOSS-01"))
            .unwrap();
        let from_project = exec.items().show_item("@/glossary/GLOSS-01").unwrap();
        assert!(from_issue.item.text.contains("issue one"));
        assert!(from_project.item.text.contains("project one"));
        assert_ne!(from_issue.item.qualified_id, from_project.item.qualified_id);
    }

    #[test]
    fn test_show_item_explicit_kind_disambiguates_same_self_id() {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "rules.md",
            "## Success Criteria\n\n- coverage-preview: the rule form\n",
        );
        seed_memory_repository_file(
            &storage,
            "gates.md",
            "## Success Criteria\n\n- coverage-preview: the gate form\n",
        );
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(TWO_PROJECT_KINDS_CONFIG),
                ..MemoryDeclarations::default()
            },
        );

        let rule = exec
            .items()
            .show_item("@/custom-rule/coverage-preview")
            .unwrap();
        assert_eq!(rule.item.kind, "custom-rule");
        assert_eq!(rule.item.self_id, "coverage-preview");
        assert!(rule.item.text.contains("rule form"));

        let gate = exec
            .items()
            .show_item("@/custom-gate/coverage-preview")
            .unwrap();
        assert_eq!(gate.item.kind, "custom-gate");
        assert_eq!(gate.item.self_id, "coverage-preview");
        assert!(gate.item.text.contains("gate form"));

        assert_ne!(rule.item.text, gate.item.text);
        assert_eq!(rule.item.qualified_id, "@/custom-rule/coverage-preview");
        assert_eq!(gate.item.qualified_id, "@/custom-gate/coverage-preview");
        assert_ne!(rule.item.qualified_id, gate.item.qualified_id);
    }

    #[test]
    fn test_show_item_wrong_kind_is_not_found() {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "rules.md",
            "## Success Criteria\n\n- only-rule: exists only as a rule\n",
        );
        seed_memory_repository_file(
            &storage,
            "gates.md",
            "## Success Criteria\n\n- other-gate: an unrelated gate\n",
        );
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(TWO_PROJECT_KINDS_CONFIG),
                ..MemoryDeclarations::default()
            },
        );

        let err = exec
            .items()
            .show_item("@/custom-gate/only-rule")
            .unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("no addressable item"), "message: {msg}");
        assert!(msg.contains("gate"), "message: {msg}");

        assert_eq!(
            exec.items()
                .show_item("@/custom-rule/only-rule")
                .unwrap()
                .item
                .kind,
            "custom-rule"
        );
    }

    #[test]
    fn test_show_item_named_project_matching_local_name_resolves_like_bare_at() {
        // REQ-03 (task a1b6b3da): `@<declared-name>/<kind>/<self-id>` routes
        // through `AddressScope::bind_local` and resolves identically to the
        // bare-`@/<kind>/<self-id>` form when the repo declares that name.
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: all writes are atomic\n",
        );
        let config = format!("[project]\nname = \"acme\"\n\n{GLOSSARY_CONFIG}");
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let named = exec.items().show_item("@acme/glossary/GLOSS-01").unwrap();
        let bare = exec.items().show_item("@/glossary/GLOSS-01").unwrap();
        assert_eq!(named.item, bare.item);
        assert_eq!(named.item.qualified_id, "@/glossary/GLOSS-01");
    }

    #[test]
    fn test_show_item_named_project_other_name_is_not_resolvable() {
        // REQ-03 (task a1b6b3da): a named-project address naming a project OTHER
        // than the locally declared one is syntactically valid but not
        // resolvable: the error names the unresolvable project and states
        // resolution is local-only.
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: all writes are atomic\n",
        );
        let config = format!("[project]\nname = \"acme\"\n\n{GLOSSARY_CONFIG}");
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec
            .items()
            .show_item("@other-project/glossary/GLOSS-01")
            .unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("other-project"), "got: {msg}");
        assert!(msg.contains("local-only"), "got: {msg}");
    }

    #[test]
    fn test_show_item_named_project_no_declared_name_is_not_resolvable() {
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec
            .items()
            .show_item("@acme/requirement/REQ-01")
            .unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("acme"), "got: {msg}");
        assert!(msg.contains("local-only"), "got: {msg}");
    }

    #[test]
    fn test_show_item_named_project_address_without_kind_reports_invalid_address() {
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@acme/GLOSS-01").unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("segments"),
            "an `@<name>/<self-id>` address is reported as an invalid address: {msg}"
        );
        assert!(!msg.contains("no addressable item"), "got: {msg}");
    }

    #[test]
    fn test_list_items_includes_project_scope() {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: project gloss\n",
        );
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(GLOSSARY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );
        let result = exec.items().list_items(None).unwrap();
        let qids: Vec<&str> = result
            .items
            .iter()
            .map(|i| i.qualified_id.as_str())
            .collect();
        assert!(qids.contains(&"@/glossary/GLOSS-01"));
    }

    #[test]
    fn test_project_items_rejects_path_traversal_source() {
        // Path-safety: a `..`-traversal source path is rejected before capture,
        // so `@/<kind>/<id>` resolution surfaces a typed invalid-argument error
        // rather than reading a file outside the repository.
        let config = "[item_kinds.glossary]\n\
            section = \"success_criteria\"\n\
            id-pattern = \"GLOSS-[0-9]+\"\n\
            markers = []\n\
            link-namespaces = [\"defines\"]\n\
            scope = \"project\"\n\
            source = \"../escape.md\"\n\
            source-of-truth = \"markdown-first\"\n";
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(config),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@/glossary/GLOSS-01").unwrap_err();
        assert!(
            err.downcast_ref::<crate::errors::InvalidArgumentError>()
                .is_some(),
            "expected a typed invalid-path rejection, got: {err:#}"
        );
    }

    #[test]
    fn test_project_items_rejects_absolute_source() {
        let config = "[item_kinds.glossary]\n\
            section = \"success_criteria\"\n\
            id-pattern = \"GLOSS-[0-9]+\"\n\
            markers = []\n\
            link-namespaces = [\"defines\"]\n\
            scope = \"project\"\n\
            source = \"/etc/passwd\"\n\
            source-of-truth = \"markdown-first\"\n";
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(config),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@/glossary/GLOSS-01").unwrap_err();
        assert!(
            err.downcast_ref::<crate::errors::InvalidArgumentError>()
                .is_some(),
            "expected a typed invalid-path rejection, got: {err:#}"
        );
    }

    const TWO_POLICIES: &str = "\
[[policies]]
id = \"POL-01\"
statement = \"All writes are atomic.\"
enforced-by = [\"cargo-ci\", \"jit-validate\"]

[[policies]]
id = \"POL-02\"
statement = \"Every dependency edge stays acyclic.\"
";

    #[test]
    fn test_project_items_indexes_custom_toml_registry_kind() {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(&storage, "policies.toml", TWO_POLICIES);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(POLICY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );

        let first = exec.items().show_item("@/policy/POL-01").unwrap();
        assert_eq!(first.item.self_id, "POL-01");
        assert_eq!(first.item.qualified_id, "@/policy/POL-01");
        assert_eq!(first.item.scope, "@");
        assert_eq!(first.item.kind, "policy");
        assert!(first.item.text.contains("atomic"));
        assert_eq!(
            first.item.links,
            vec![
                "enforces:cargo-ci".to_string(),
                "enforces:jit-validate".to_string()
            ]
        );
        assert_eq!(first.issue_full_id, None);

        let second = exec.items().show_item("@/policy/POL-02").unwrap();
        assert_eq!(second.item.self_id, "POL-02");
        assert!(second.item.links.is_empty());

        let listed = exec.items().list_items(Some("policy")).unwrap();
        assert_eq!(listed.items.len(), 2);
    }

    #[test]
    fn test_project_items_propagates_a_non_regular_registry_source_error() {
        use crate::repository_state::{CaptureError, VirtualPath};

        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(POLICY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );
        seed_memory_repository_file(exec.storage(), "policies.toml/child", "");

        let error = exec.items().list_items(None).unwrap_err();
        assert_eq!(
            error.downcast_ref::<CaptureError>(),
            Some(&CaptureError::UnsafeCapturedOccupant(
                VirtualPath::worktree("policies.toml").unwrap()
            ))
        );
    }

    #[test]
    fn test_project_items_propagates_a_non_regular_markdown_source_error() {
        use crate::repository_state::{CaptureError, VirtualPath};

        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(GLOSSARY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );
        seed_memory_repository_file(exec.storage(), "project-items.md/child", "");

        let error = exec.items().list_items(None).unwrap_err();
        assert_eq!(
            error.downcast_ref::<CaptureError>(),
            Some(&CaptureError::UnsafeCapturedOccupant(
                VirtualPath::worktree("project-items.md").unwrap()
            ))
        );
    }

    #[test]
    fn test_project_items_read_markdown_and_registry_sources_from_one_captured_image() {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(&storage, "policies.toml", TWO_POLICIES);
        seed_memory_repository_file(
            &storage,
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-01: captured\n",
        );
        let config = format!("{POLICY_CONFIG}\n{GLOSSARY_CONFIG}");
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let items = exec.items();
        let captured = items.capture().unwrap();

        seed_memory_repository_file(
            exec.storage(),
            "policies.toml",
            "[[policies]]\nid = \"POL-99\"\nstatement = \"Replaced after capture.\"\n",
        );
        seed_memory_repository_file(
            exec.storage(),
            "project-items.md",
            "## Success Criteria\n\n- GLOSS-99: replaced after capture\n",
        );

        let mut self_ids: Vec<String> = items
            .project_items(&captured)
            .unwrap()
            .into_iter()
            .map(|item| item.self_id)
            .collect();
        self_ids.sort();
        assert_eq!(self_ids, ["GLOSS-01", "POL-01", "POL-02"]);
    }

    #[test]
    fn test_project_items_custom_toml_absent_file_is_graceful() {
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(POLICY_CONFIG),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@/policy/POL-01").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("project scope"), "got: {msg}");
        assert!(!msg.contains("resolve issue scope"), "got: {msg}");
    }

    const TWO_INVARIANTS: &str = "\
[[invariants]]
id = \"sample-invariant\"
statement = \"Every dependency edge stays acyclic.\"
kind = \"enforced\"
enforced-by = \"dag-no-cycles\"

[[invariants]]
id = \"second-invariant\"
statement = \"Issues prefer functional style.\"
kind = \"advisory\"
";

    #[test]
    fn test_list_items_kind_invariant_returns_registry_entry() {
        let config = crate::test_utils::shipped_item_kind_tables(&["invariant"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                invariants: Some(TWO_INVARIANTS),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let result = exec.items().list_items(Some("invariant")).unwrap();
        assert_eq!(result.items.len(), 2);
        let qids: Vec<&str> = result
            .items
            .iter()
            .map(|i| i.qualified_id.as_str())
            .collect();
        assert!(qids.contains(&"@/invariant/sample-invariant"));
        assert!(qids.contains(&"@/invariant/second-invariant"));
        let first = result
            .items
            .iter()
            .find(|i| i.self_id == "sample-invariant")
            .unwrap();
        assert_eq!(first.kind, "invariant");
        assert_eq!(first.scope, "@");
        assert_eq!(first.text, "Every dependency edge stays acyclic.");
    }

    #[test]
    fn test_show_item_resolves_invariant_by_qualified_id() {
        let config = crate::test_utils::shipped_item_kind_tables(&["invariant"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                invariants: Some(TWO_INVARIANTS),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let shown = exec
            .items()
            .show_item("@/invariant/second-invariant")
            .unwrap();
        assert_eq!(shown.item.self_id, "second-invariant");
        assert_eq!(shown.item.qualified_id, "@/invariant/second-invariant");
        assert_eq!(shown.item.kind, "invariant");
        assert_eq!(shown.item.scope, "@");
        assert_eq!(shown.issue_full_id, None);
        assert_eq!(shown.issue_title, None);
    }

    /// A single colon-free rule entry (`name`): a valid `.jit/rules.toml` row, since the command parses the
    /// declarations it reads.
    const ONE_RULE: &str = "\
[[rules]]
name = \"coverage-preview\"
origin = \"bracket\"
severity = \"error\"
enforce = true
assert = { require-section = { heading = \"Goals\" } }
";

    #[test]
    fn test_show_item_resolves_rule_by_qualified_id() {
        // REQ-03 (cdc33a0f): the generic resolver returns a colon-free
        // rule id (e.g. `coverage-preview`) as a project-scope `rule` item via
        // the kind-segmented `@/rule/<self-id>` address (story 71ebd1e8 REQ-01),
        // mirroring the invariant kind's resolution path above but sourced from
        // `.jit/rules.toml`'s `rules` table.
        let config = crate::test_utils::shipped_item_kind_tables(&["rule"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                rules: Some(ONE_RULE),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let shown = exec.items().show_item("@/rule/coverage-preview").unwrap();
        assert_eq!(shown.item.self_id, "coverage-preview");
        assert_eq!(shown.item.qualified_id, "@/rule/coverage-preview");
        assert_eq!(shown.item.kind, "rule");
        assert_eq!(shown.item.scope, "@");
        assert!(!shown.item.text.is_empty());
        assert_eq!(shown.issue_full_id, None);
        assert_eq!(shown.issue_title, None);
    }

    const TWO_GATES: &str = "\
[[gates]]
key = \"cargo-ci\"
title = \"Cargo CI (fmt + clippy + tests)\"
description = \"Full Rust CI pipeline: formatting check, zero-warning clippy, and the workspace test suite must all pass.\"
stage = \"postcheck\"
mode = \"manual\"

[[gates]]
key = \"tests\"
title = \"All Tests Pass\"
description = \"Full test suite must pass\"
stage = \"postcheck\"
mode = \"manual\"
";

    #[test]
    fn test_list_items_kind_gate_returns_registry_entries() {
        let config = crate::test_utils::shipped_item_kind_tables(&["gate"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                gates: Some(TWO_GATES),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let result = exec.items().list_items(Some("gate")).unwrap();
        assert_eq!(result.items.len(), 2);
        let qids: Vec<&str> = result
            .items
            .iter()
            .map(|i| i.qualified_id.as_str())
            .collect();
        assert!(qids.contains(&"@/gate/cargo-ci"));
        assert!(qids.contains(&"@/gate/tests"));
        let cargo_ci = result
            .items
            .iter()
            .find(|i| i.self_id == "cargo-ci")
            .unwrap();
        assert_eq!(cargo_ci.kind, "gate");
        assert_eq!(cargo_ci.scope, "@");
        assert_eq!(
            cargo_ci.text,
            "Full Rust CI pipeline: formatting check, zero-warning clippy, and the \
             workspace test suite must all pass."
        );
    }

    #[test]
    fn test_show_item_resolves_gate_by_qualified_id() {
        // Uses the kind-segmented address
        // (story 71ebd1e8 REQ-01).
        let config = crate::test_utils::shipped_item_kind_tables(&["gate"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                gates: Some(TWO_GATES),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let shown = exec.items().show_item("@/gate/cargo-ci").unwrap();
        assert_eq!(shown.item.self_id, "cargo-ci");
        assert_eq!(shown.item.qualified_id, "@/gate/cargo-ci");
        assert_eq!(shown.item.kind, "gate");
        assert_eq!(shown.item.scope, "@");
        assert_eq!(
            shown.item.text,
            "Full Rust CI pipeline: formatting check, zero-warning clippy, and the \
             workspace test suite must all pass."
        );
        assert_eq!(shown.issue_full_id, None);
        assert_eq!(shown.issue_title, None);
    }

    const COVERAGE_PREVIEW_GATE: &str = "\
[[gates]]
key = \"coverage-preview\"
title = \"Coverage Preview\"
description = \"Run scoped validation for the container resolved from the breakdown node's brackets label; blocks when a [hard] criterion is uncovered at plan time\"
stage = \"postcheck\"
mode = \"manual\"
";

    #[test]
    fn test_show_item_rule_and_gate_share_self_id_resolve_to_distinct_items() {
        // Load-bearing cross-kind collision (jit:42898915): `coverage-preview` is
        // BOTH a rule and a gate.
        let config = crate::test_utils::shipped_item_kind_tables(&["rule", "gate"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                gates: Some(COVERAGE_PREVIEW_GATE),
                rules: Some(ONE_RULE),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );

        let rule = exec.items().show_item("@/rule/coverage-preview").unwrap();
        assert_eq!(rule.item.kind, "rule");
        assert_eq!(rule.item.self_id, "coverage-preview");
        assert_eq!(rule.item.text, "coverage-preview");
        assert_eq!(rule.item.qualified_id, "@/rule/coverage-preview");

        let gate = exec.items().show_item("@/gate/coverage-preview").unwrap();
        assert_eq!(gate.item.kind, "gate");
        assert_eq!(gate.item.self_id, "coverage-preview");
        assert_eq!(gate.item.qualified_id, "@/gate/coverage-preview");
        assert_eq!(
            gate.item.text,
            "Run scoped validation for the container resolved from the breakdown \
             node's brackets label; blocks when a [hard] criterion is uncovered at \
             plan time"
        );
        assert_ne!(rule.item.text, gate.item.text);
        assert_ne!(rule.item.qualified_id, gate.item.qualified_id);

        let all = exec.items().list_items(None).unwrap();
        assert_eq!(all.items.len(), 2);
    }

    #[test]
    fn test_search_items_finds_invariant_by_statement() {
        let config = crate::test_utils::shipped_item_kind_tables(&["invariant"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                invariants: Some(TWO_INVARIANTS),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let hits = exec
            .items()
            .search_items("acyclic", Some("invariant"))
            .unwrap();
        assert_eq!(hits.items.len(), 1);
        assert_eq!(hits.items[0].qualified_id, "@/invariant/sample-invariant");
    }

    #[test]
    fn test_invariant_registry_is_authoritative_no_markdown_index() {
        let issue = crate::test_utils::fixture_issue(
            "A".to_string(),
            "## Success Criteria\n\n- [hard] missing-invariant: a markdown line that LOOKS like an invariant\n"
                .to_string(),
        );
        let storage = InMemoryStorage::new();
        seed_issue(&storage, issue);
        let config = crate::test_utils::shipped_item_kind_tables(&["invariant"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                invariants: Some(TWO_INVARIANTS),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );

        let invariants = exec.items().list_items(Some("invariant")).unwrap();
        let qids: Vec<&str> = invariants
            .items
            .iter()
            .map(|i| i.qualified_id.as_str())
            .collect();
        assert_eq!(invariants.items.len(), 2);
        assert!(qids.contains(&"@/invariant/sample-invariant"));
        assert!(qids.contains(&"@/invariant/second-invariant"));
        assert!(!qids.iter().any(|q| q.ends_with("/missing-invariant")));
        assert!(!qids.iter().any(|q| q.contains("missing-invariant")));
    }

    #[test]
    fn test_list_items_without_invariants_file_has_no_invariants() {
        let issue = issue_with_criteria("A", "## Success Criteria\n\n- [hard] REQ-01: a\n");
        let storage = InMemoryStorage::new();
        seed_issue(&storage, issue);
        let config = crate::test_utils::shipped_item_kind_tables(&["invariant"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        assert_eq!(
            exec.items().list_items(Some("invariant")).unwrap().count(),
            0
        );
    }

    #[test]
    fn test_invariant_config_resolves_through_its_toml_descriptor() {
        let config = crate::test_utils::shipped_item_kind_tables(&["invariant"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                invariants: Some(TWO_INVARIANTS),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        seed_issue(
            exec.storage(),
            issue_with_criteria(
                "A",
                "## Success Criteria\n\n- [hard] missing-invariant: looks like an invariant\n",
            ),
        );
        let result = exec.items().list_items(Some("invariant")).unwrap();
        let qids: Vec<&str> = result
            .items
            .iter()
            .map(|i| i.qualified_id.as_str())
            .collect();
        assert_eq!(result.items.len(), 2);
        assert!(qids.contains(&"@/invariant/sample-invariant"));
        assert!(qids.contains(&"@/invariant/second-invariant"));
        assert!(!qids.iter().any(|q| q.contains("missing-invariant")));
    }

    #[test]
    fn test_issue_scoped_registry_first_kind_indexes_issue_descriptions() {
        let issue = issue_with_criteria(
            "A",
            "## Success Criteria\n\n- sample-invariant: an issue-scoped invariant line\n",
        );
        let short = issue.short_id();
        let config = "[item_kinds.tenet]\n\
            section = \"success_criteria\"\n\
            id-pattern = \"[a-z][a-z0-9-]*\"\n\
            markers = []\n\
            link-namespaces = [\"enforces\"]\n\
            scope = \"issue\"\n\
            source-of-truth = \"registry-first\"\n";
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(config),
                invariants: Some(TWO_INVARIANTS),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        seed_issue(exec.storage(), issue);
        let result = exec.items().list_items(Some("tenet")).unwrap();
        assert_eq!(result.items.len(), 1);
        assert_eq!(
            result.items[0].qualified_id,
            format!("@/issue/{short}/tenet/sample-invariant")
        );
    }

    #[test]
    fn test_registry_first_project_kind_without_descriptor_is_typed_error() {
        let config = "[item_kinds.foo]\n\
            section = \"success_criteria\"\n\
            id-pattern = \"FOO-[0-9]+\"\n\
            markers = []\n\
            link-namespaces = [\"foos\"]\n\
            scope = \"project\"\n\
            source-of-truth = \"registry-first\"\n";
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(config),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().list_items(None).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("declares no 'source'") && msg.contains("foo"),
            "expected MissingProjectSource for 'foo', got: {msg}"
        );
        assert!(exec.items().list_items(Some("foo")).is_err());
    }

    #[test]
    fn test_show_item_missing_self_id_errors() {
        let a = issue_with_criteria("A", "## Success Criteria\n\n- [hard] REQ-01: a\n");
        let short = a.short_id();
        let storage = InMemoryStorage::new();
        seed_issue(&storage, a);
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec
            .items()
            .show_item(&format!("{short}/REQ-99"))
            .unwrap_err();
        assert!(err.to_string().contains("no addressable item"));
    }

    #[test]
    fn test_show_item_not_qualified_errors() {
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("REQ-01").unwrap_err();
        assert!(err.to_string().contains("not a qualified id"));
    }

    const TWO_ISSUE_KINDS_CONFIG: &str = "[item_kinds.goal]\n\
        section = \"success_criteria\"\n\
        id-pattern = \"SHARED-[0-9]+\"\n\
        markers = []\n\
        link-namespaces = [\"meets\"]\n\
        scope = \"issue\"\n\
        source-of-truth = \"markdown-first\"\n\
        \n\
        [item_kinds.risk]\n\
        section = \"success_criteria\"\n\
        id-pattern = \"SHARED-[0-9]+\"\n\
        markers = []\n\
        link-namespaces = [\"mitigates\"]\n\
        scope = \"issue\"\n\
        source-of-truth = \"markdown-first\"\n";

    fn repair_hint_executor(config: &str, issues: Vec<Issue>) -> CommandExecutor<InMemoryStorage> {
        let storage = InMemoryStorage::new();
        seed_memory_repository_file(
            &storage,
            "rules.md",
            "## Success Criteria\n\n- coverage-preview: the rule form\n",
        );
        seed_memory_repository_file(
            &storage,
            "gates.md",
            "## Success Criteria\n\n- coverage-preview: the gate form\n",
        );
        issues
            .into_iter()
            .for_each(|issue| seed_issue(&storage, issue));
        crate::commands::test_helpers::memory_executor_declaring(
            storage,
            MemoryDeclarations {
                config: Some(config),
                ..MemoryDeclarations::default()
            },
        )
    }

    #[test]
    fn test_show_item_issue_reference_alone_names_issue_show_and_every_declared_item() {
        let issue = issue_with_criteria(
            "A",
            "## Success Criteria\n\n- SHARED-01: first\n- SHARED-02: second\n",
        );
        let short = issue.short_id();
        let exec = repair_hint_executor(TWO_ISSUE_KINDS_CONFIG, vec![issue]);
        let declared: Vec<String> = exec
            .items()
            .list_items(None)
            .unwrap()
            .items
            .into_iter()
            .filter(|item| item.scope != PROJECT_SCOPE_SENTINEL)
            .map(|item| item.qualified_id)
            .collect();

        for input in [format!("@/issue/{short}"), short.to_string()] {
            let message = exec.items().show_item(&input).unwrap_err().to_string();
            assert!(
                message.contains(&format!("jit issue show {short}")),
                "{input}: {message}"
            );
            assert!(
                message.contains(&declared.join(", ")),
                "{input} must name {declared:?} in order: {message}"
            );
        }
    }

    #[test]
    fn test_show_item_issue_reference_alone_for_issue_without_items_states_it_declares_none() {
        let issue = issue_with_criteria("A", "## Success Criteria\n\n- prose only\n");
        let short = issue.short_id();
        let exec = repair_hint_executor(TWO_ISSUE_KINDS_CONFIG, vec![issue]);

        let message = exec
            .items()
            .show_item(&format!("@/issue/{short}"))
            .unwrap_err()
            .to_string();
        assert!(
            message.contains(&format!("jit issue show {short}")),
            "{message}"
        );
        assert!(
            message.contains(&format!("issue {short} declares no addressable items")),
            "{message}"
        );
    }

    #[test]
    fn test_show_item_kindless_issue_address_names_every_kind_carrying_the_self_id() {
        let issue = issue_with_criteria("A", "## Success Criteria\n\n- SHARED-01: both\n");
        let short = issue.short_id();
        let exec = repair_hint_executor(TWO_ISSUE_KINDS_CONFIG, vec![issue]);

        let message = exec
            .items()
            .show_item(&format!("@/issue/{short}/SHARED-01"))
            .unwrap_err()
            .to_string();
        ["goal", "risk"].iter().for_each(|kind| {
            assert!(
                message.contains(&format!("@/issue/{short}/{kind}/SHARED-01")),
                "{kind}: {message}"
            );
        });
    }

    #[test]
    fn test_show_item_project_kind_without_at_names_the_resolving_address() {
        let exec = repair_hint_executor(TWO_PROJECT_KINDS_CONFIG, Vec::new());

        let message = exec
            .items()
            .show_item("custom-rule/coverage-preview")
            .unwrap_err()
            .to_string();
        assert!(
            message.contains("@/custom-rule/coverage-preview"),
            "{message}"
        );
        assert!(!message.contains("@/custom-gate/"), "{message}");
        exec.items()
            .show_item("@/custom-rule/coverage-preview")
            .expect("the suggested address resolves");
    }

    #[test]
    fn test_show_item_bare_self_id_names_every_project_item_carrying_it() {
        let exec = repair_hint_executor(TWO_PROJECT_KINDS_CONFIG, Vec::new());

        let message = exec
            .items()
            .show_item("coverage-preview")
            .unwrap_err()
            .to_string();
        [
            "@/custom-rule/coverage-preview",
            "@/custom-gate/coverage-preview",
        ]
        .iter()
        .for_each(|address| assert!(message.contains(address), "{address}: {message}"));
    }

    #[test]
    fn test_show_item_repair_hint_states_no_matching_item_for_each_form_without_a_match() {
        let issue = issue_with_criteria("A", "## Success Criteria\n\n- coverage-preview: x\n");
        let short = issue.short_id();
        let exec = repair_hint_executor(TWO_PROJECT_KINDS_CONFIG, vec![issue]);

        [
            "@/issue/deadbeef".to_string(),
            "deadbeef".to_string(),
            "no-such-self-id".to_string(),
            format!("@/issue/{short}/REQ-99"),
            "@/issue/deadbeef/REQ-01".to_string(),
            "custom-rule/no-such-rule".to_string(),
        ]
        .iter()
        .for_each(|input| {
            let message = exec.items().show_item(input).unwrap_err().to_string();
            assert!(message.contains(NO_MATCHING_ITEM), "{input}: {message}");
            assert!(!message.contains("@/custom-"), "{input}: {message}");
        });
    }

    #[test]
    fn test_show_item_colon_in_project_address_self_id_surfaces_parser_error() {
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@/rule/foo:bar").unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("colon"), "got: {msg}");
    }

    #[test]
    fn test_show_item_kindless_at_address_is_parse_error_not_self_id_match() {
        let config = crate::test_utils::shipped_item_kind_tables(&["rule"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                rules: Some(ONE_RULE),
                after_initialization: true,
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("@/coverage-preview").unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("cannot resolve item address '@/coverage-preview'"),
            "got: {msg}"
        );
        assert!(
            msg.contains("not a valid kind-segmented address"),
            "got: {msg}"
        );
        assert!(!msg.contains("no addressable item"), "got: {msg}");
        assert_eq!(
            exec.items()
                .show_item("@/rule/coverage-preview")
                .unwrap()
                .item
                .kind,
            "rule"
        );
    }

    #[test]
    fn test_show_item_colon_in_sugar_self_id_surfaces_parser_error() {
        let config = crate::test_utils::shipped_item_kind_tables(&["requirement"]);
        let exec = crate::commands::test_helpers::memory_executor_declaring(
            InMemoryStorage::new(),
            MemoryDeclarations {
                config: Some(&config),
                ..MemoryDeclarations::default()
            },
        );
        let err = exec.items().show_item("56ab0224/REQ:01").unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("colon"), "got: {msg}");
    }
}
