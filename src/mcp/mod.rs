pub mod server;
pub mod handlers;
pub mod types;

pub use types::{McpRequest, McpResponse};
pub use server::run_mcp_server;  // <-- Exportar la función
