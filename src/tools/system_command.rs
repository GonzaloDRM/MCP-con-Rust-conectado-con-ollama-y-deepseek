// src/tools/system_commands.rs
use anyhow::Result;

pub struct SystemCommandsTool;

impl SystemCommandsTool {
    pub fn new() -> Self {
        Self
    }

    // Podemos implementar esto después
    pub fn execute_command(&self, _command: &str) -> Result<String> {
        Ok("🚧 System commands no implementado aún".to_string())
    }
}