/// Errors that can occur when running an analysis provider.
#[derive(Debug, thiserror::Error)]
pub enum AnalysisError {
    #[error("Polars error: {0}")]
    Polars(#[from] polars::prelude::PolarsError),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Invalid parameters: {0}")]
    InvalidParams(String),
}
