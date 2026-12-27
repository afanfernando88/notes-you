pub mod backup;
pub mod db;
pub mod error;
pub mod markdown;
pub mod models;
pub mod recurrence;
pub mod service;

pub use error::{CoreError, CoreResult};
pub use markdown::parse_markdown_blocks;
pub use models::*;
pub use service::NotesYouCore;

uniffi::setup_scaffolding!();
