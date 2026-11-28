//! Declarative validation engine (driven by `.jit/rules.toml` + built-in defaults).

pub mod desugar;
pub mod drift;
pub mod engine;
pub mod graph;
pub mod local;
pub(crate) mod record_fidelity;
pub mod report;
pub mod repository;
pub mod strictness;

#[cfg(test)]
mod selection_proptests;

pub use engine::{Finding, KeywordFactory, SchemaCompileError, SchemaEngine};
pub use local::{evaluate_local, LocalEvalError, LocalEvaluation};
pub use report::{ExplainReport, ReportedFinding, RuleOutcome, RuleReport};
pub use repository::{report, CapturedValidation, HistoryVerdicts, ReportInputs, ValidationReport};
pub(crate) use repository::{DecodedRecords, ImageInputs};
pub use strictness::Strictness;
