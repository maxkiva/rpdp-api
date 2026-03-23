use polars::prelude::{DataFrame, LazyFrame};

/// The input dataset passed to an analysis provider.
/// Pass exactly one variant; mutual exclusivity is enforced by the type system.
pub enum DatasetInput {
    /// A fully materialised Polars DataFrame.
    Eager(DataFrame),
    /// A Polars LazyFrame that the provider will collect internally.
    Lazy(LazyFrame),
}
