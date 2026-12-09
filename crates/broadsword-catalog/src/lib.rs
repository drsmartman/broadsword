//! Broadsword embedded lakehouse catalog with zero-copy branches.

mod catalog;
mod error;
mod sql;
mod types;

pub use catalog::Catalog;
pub use error::{CatalogError, Result};
pub use sql::{SqlRequest, SqlResponse};
pub use types::*;
