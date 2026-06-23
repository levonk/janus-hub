pub mod anthropic;
pub mod anthropic_to_openai;
pub mod cache;
pub mod model_mapping;
pub mod openai;
pub mod openai_to_anthropic;
pub mod plugin;

pub use anthropic::*;
pub use anthropic_to_openai::*;
pub use cache::*;
pub use model_mapping::*;
pub use openai::*;
pub use openai_to_anthropic::*;
pub use plugin::*;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum TranslationError {
    #[error("Invalid request format: {0}")]
    InvalidRequest(String),
    #[error("Unsupported model: {0}")]
    UnsupportedModel(String),
    #[error("Translation failed: {0}")]
    TranslationFailed(String),
    #[error("Missing required field: {0}")]
    MissingField(String),
}
