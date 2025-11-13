use anyhow::Result;
use tracing::{info, Level};
use dotenvy::dotenv;

mod mcp;
mod deepseek;
mod trading;
mod tools;
mod config;
mod ollama;

use crate::config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    // Setup logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    // Cargar variables .env
    dotenv().ok();
    info!("🔧 Cargando configuración...");

    // Cargar configuración
    let config = Config::from_env()?;
    info!("✅ Configuración cargada - Puerto: {}", config.mcp_port);

    // Iniciar servidor MCP
    info!("🚀 Iniciando MCP Trader Server...");
    mcp::run_mcp_server(config.mcp_port, config.deepseek_api_key).await;

    Ok(())
}