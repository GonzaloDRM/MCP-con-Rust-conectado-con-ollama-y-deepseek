use warp::Filter;
use crate::mcp::handlers::handle_request;
use crate::mcp::McpRequest;
use tracing::{info, error};

pub async fn run_mcp_server(port: u16, deepseek_api_key: String) {
    info!("🚀 Iniciando servidor MCP en puerto {}...", port);

    // Clonar la API key para el closure
    let api_key = deepseek_api_key.clone();

    let mcp_route = warp::path("mcp")
        .and(warp::post())
        .and(warp::body::json())
        .and_then(move |request: McpRequest| {
            let api_key = api_key.clone();
            async move {
                handle_mcp_request(request, api_key).await
            }
        });

    let health_route = warp::path("health")
        .map(|| "✅ Servidor MCP funcionando");

    // Servir archivos estáticos del frontend
    let static_files = warp::path("static")
        .and(warp::fs::dir("public/"));

    let index_route = warp::path::end()
        .and(warp::get())
        .and(warp::fs::file("public/index.html"));

    let routes = mcp_route
        .or(health_route)
        .or(static_files)
        .or(index_route)
        .with(warp::cors().allow_any_origin());

    info!("🌐 Servidor web listo en http://localhost:{}/", port);
    warp::serve(routes)
        .run(([127, 0, 0, 1], port))
        .await;
}

async fn handle_mcp_request(request: McpRequest, deepseek_api_key: String) -> Result<impl warp::Reply, warp::Rejection> {
    info!("📨 Request MCP recibido: {}", request.method);

    match handle_request(request, deepseek_api_key).await {
        Ok(response) => {
            info!("✅ Request procesado exitosamente");
            Ok(warp::reply::json(&response))
        }
        Err(e) => {
            error!("❌ Error procesando request: {}", e);
            Err(warp::reject::not_found())
        }
    }
}