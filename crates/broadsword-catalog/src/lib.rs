//! Broadsword embedded lakehouse catalog with zero-copy branches.

mod catalog;
mod error;
mod guard;
mod maintenance;
mod sql;
mod types;

pub use catalog::Catalog;
pub use error::{CatalogError, Result};
pub use guard::{is_write_sql, QuerySession};
pub use maintenance::{ExpireReport, RowDiff};
pub use sql::{SqlRequest, SqlResponse};
pub use types::*;
