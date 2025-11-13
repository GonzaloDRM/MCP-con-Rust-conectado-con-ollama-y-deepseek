use crate::tools::file_system::FileSystemTool;
use crate::mcp::{McpRequest, McpResponse};
use crate::deepseek::DeepSeekClient;
use crate::ollama::OllamaClient;
use anyhow::Result;

// Función helper para ejecutar comandos sin recursión infinita
async fn handle_command(request: McpRequest) -> Result<McpResponse, anyhow::Error> {
    match request.method.as_str() {
        "filesystem/createDirectory" => {
            if let Some(path) = request.params.get("path") {
                let tool = FileSystemTool::new();
                match tool.create_directory(path) {
                    Ok(result) => Ok(McpResponse::success(result)),
                    Err(e) => Ok(McpResponse::error(&format!("Error: {}", e))),
                }
            } else {
                Ok(McpResponse::error("Falta parámetro 'path'"))
            }
        }
        "filesystem/listDirectory" => {
            if let Some(path) = request.params.get("path") {
                let tool = FileSystemTool::new();
                match tool.list_directory(path) {
                    Ok(result) => Ok(McpResponse::success(result)),
                    Err(e) => Ok(McpResponse::error(&format!("Error: {}", e))),
                }
            } else {
                Ok(McpResponse::error("Falta parámetro 'path'"))
            }
        }
        "filesystem/writeFile" => {
            if let (Some(path), Some(content)) = (request.params.get("path"), request.params.get("content")) {
                let tool = FileSystemTool::new();
                match tool.write_file(path, content) {
                    Ok(result) => Ok(McpResponse::success(result)),
                    Err(e) => Ok(McpResponse::error(&format!("Error: {}", e))),
                }
            } else {
                Ok(McpResponse::error("Faltan parámetros 'path' o 'content'"))
            }
        }
        _ => Ok(McpResponse::error("Comando no soportado en modo automático"))
    }
}

pub async fn handle_request(request: McpRequest, deepseek_api_key: String) -> Result<McpResponse, anyhow::Error> {
    println!("🎯 Método recibido: '{}'", request.method);
    println!("📋 Parámetros: {:?}", request.params);

    let response = match request.method.as_str() {
        "deepseek/chat" => {
            println!("🧠 Ejecutando deepseek/chat...");
            if let Some(prompt) = request.params.get("prompt") {
                let client = DeepSeekClient::new(deepseek_api_key.clone());
                match client.chat(prompt).await {
                    Ok(response) => McpResponse::success(response),
                    Err(e) => McpResponse::error(&format!("Error DeepSeek: {}", e)),
                }
            } else {
                McpResponse::error("Falta parámetro 'prompt'")
            }
        }

        "ollama/chat" => {
            println!("🦙 Ejecutando ollama/chat...");
            if let Some(prompt) = request.params.get("prompt") {
                let client = OllamaClient::new();
                match client.chat(prompt, "llama3:8b").await {
                    Ok(response) => McpResponse::success(response),
                    Err(e) => McpResponse::error(&format!("Error Ollama: {}", e)),
                }
            } else {
                McpResponse::error("Falta parámetro 'prompt'")
            }
        }
        "ollama/chat_auto" => {
            println!("🤖 Ejecutando ollama/chat_auto...");
            if let Some(prompt) = request.params.get("prompt") {
                let client = OllamaClient::new();
                // CAMBIAR ESTA LÍNEA:
                match client.chat_with_tools(prompt, "mistral:7b-instruct").await {
                    // ... el resto del código igual
                    Ok(json_response) => {
                        // Extraer la respuesta textual
                        let response_text = json_response["response"]
                            .as_str()
                            .unwrap_or("No response")
                            .to_string();

                        // Ejecutar comandos automáticamente
                        if let Some(commands) = json_response["commands"].as_array() {
                            let mut command_results = Vec::new();

                            for command in commands {
                                if let (Some(method), Some(params)) = (
                                    command["method"].as_str(),
                                    command["params"].as_object()
                                ) {
                                    println!("🔧 Ejecutando comando: {}", method);

                                    // Convertir params a HashMap
                                    let mut param_map = std::collections::HashMap::new();
                                    for (key, value) in params {
                                        if let Some(str_value) = value.as_str() {
                                            param_map.insert(key.clone(), str_value.to_string());
                                        }
                                    }

                                    // Crear request para el comando
                                    let command_request = McpRequest {
                                        method: method.to_string(),
                                        params: param_map,
                                    };

                                    // Ejecutar el comando
                                    match handle_command(command_request).await {
                                        Ok(result) => {
                                            command_results.push(format!("✅ {}: {}", method, result.message));
                                        }
                                        Err(e) => {
                                            command_results.push(format!("❌ {} falló: {}", method, e));
                                        }
                                    }
                                }
                            }

                            // Combinar respuesta textual con resultados de comandos
                            if !command_results.is_empty() {
                                let combined_response = format!("{}\n\nAcciones realizadas:\n{}",
                                                                response_text, command_results.join("\n"));
                                McpResponse::success(combined_response)
                            } else {
                                McpResponse::success(response_text)
                            }
                        } else {
                            McpResponse::success(response_text)
                        }
                    }
                    Err(e) => McpResponse::error(&format!("Error Ollama: {}", e)),
                }
            } else {
                McpResponse::error("Falta parámetro 'prompt'")
            }
        }

        "ollama/listModels" => {
            println!("📋 Listando modelos de Ollama...");
            let client = OllamaClient::new();
            match client.list_models().await {
                Ok(models) => {
                    let models_str = models.join(", ");
                    McpResponse::success(format!("Modelos disponibles: {}", models_str))
                }
                Err(e) => McpResponse::error(&format!("Error listando modelos: {}", e)),
            }
        }

        "filesystem/createDirectory" => {
            println!("✅ Ejecutando createDirectory...");
            if let Some(path) = request.params.get("path") {
                let tool = FileSystemTool::new();
                match tool.create_directory(path) {
                    Ok(result) => McpResponse::success(result),
                    Err(e) => McpResponse::error(&format!("Error: {}", e)),
                }
            } else {
                McpResponse::error("Falta parámetro 'path'")
            }
        }

        "filesystem/listDirectory" => {
            println!("✅ Ejecutando listDirectory...");
            if let Some(path) = request.params.get("path") {
                let tool = FileSystemTool::new();
                match tool.list_directory(path) {
                    Ok(result) => McpResponse::success(result),
                    Err(e) => McpResponse::error(&format!("Error: {}", e)),
                }
            } else {
                McpResponse::error("Falta parámetro 'path'")
            }
        }

        "filesystem/writeFile" => {
            println!("✅ Ejecutando writeFile...");
            if let (Some(path), Some(content)) = (request.params.get("path"), request.params.get("content")) {
                let tool = FileSystemTool::new();
                match tool.write_file(path, content) {
                    Ok(result) => McpResponse::success(result),
                    Err(e) => McpResponse::error(&format!("Error: {}", e)),
                }
            } else {
                McpResponse::error("Faltan parámetros 'path' o 'content'")
            }
        }

        _ => {
            println!("❌ Método NO SOPORTADO: '{}'", request.method);
            McpResponse::error("Método no soportado")
        }
    };

    Ok(response)
}