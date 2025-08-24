use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, Error)]
#[error("API error (code: {err_code}): {err_msg}")]
pub struct ToolyError {
    pub err_code: i32,
    pub err_msg: String,
}

impl ToolyError {
    pub fn new(err_msg: &str) -> Self {
        Self {
            err_code: 0,
            err_msg: err_msg.to_string(),
        }
    }
}

impl From<&str> for ToolyError {
    fn from(value: &str) -> Self {
        ToolyError::new(value)
    }
}

impl From<String> for ToolyError {
    fn from(value: String) -> Self {
        ToolyError::new(&value)
    }
}
