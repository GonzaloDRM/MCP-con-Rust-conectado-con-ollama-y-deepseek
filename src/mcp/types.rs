// src/mcp/types.rs
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct McpRequest {
    pub method: String,
    pub params: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct McpResponse {
    pub success: bool,
    pub message: String,
}

impl McpResponse {
    pub fn success(message: String) -> Self {
        Self { success: true, message }
    }

    pub fn error(message: &str) -> Self {
        Self { success: false, message: message.to_string() }
    }
}