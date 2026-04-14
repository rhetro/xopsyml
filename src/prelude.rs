//! The Xopsyml Prelude.
//!
//! import: `use xopsyml::prelude::*;`

pub use crate::serde_yaml::{self, Value};

// Import all macros exported at the xopsyml root (scope!, focus!)
pub use crate::*;
