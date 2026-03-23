use crate::dataset_input::DatasetInput;
use crate::error::AnalysisError;

/// Trait implemented by each analysis provider crate.
pub trait AnalysisProvider {
    /// Identifier string for this provider (e.g. "first-10").
    fn name(&self) -> &'static str;

    /// Execute the analysis on the given dataset and optional JSON parameters.
    /// Returns a `serde_json::Value` representing tabular results.
    fn run(
        &self,
        dataset: DatasetInput,
        params: Option<&serde_json::Value>,
    ) -> Result<serde_json::Value, AnalysisError>;
}
