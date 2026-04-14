#![doc = include_str!("../README.md")]

/// Xopsyml 🩺👁️
/// The Diagnostic Prism for YAML in Rust.
///
/// "Don't parse. Recognize."
///
/// Provides zero-allocation structural validation (Shape Validation)
/// and variable binding for complex YAML structures, including composite keys.
// Re-export serde_yaml to save the user from having to import it separately.
pub use serde_yaml::{self, Value};

pub mod prelude;

#[macro_use]
mod core;
