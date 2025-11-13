use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
    pub system: String,  // ← NUEVO campo para system prompt
}

#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    pub response: String,
}

pub struct OllamaClient {
    base_url: String,
    client: reqwest::Client,
}

impl OllamaClient {
    pub fn new() -> Self {
        Self {
            base_url: "http://localhost:11434".to_string(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn chat(&self, prompt: &str, model: &str) -> Result<String> {
        let request = ChatRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            stream: false,
            system: "".to_string(),  // ← Vacío para compatibilidad
        };

        println!("🔄 Enviando a Ollama - Modelo: {}, Prompt: {}", model, prompt);

        let response = self.client
            .post(&format!("{}/api/generate", self.base_url))
            .json(&request)
            .send()
            .await?;

        println!("📨 Status de respuesta Ollama: {}", response.status());

        if !response.status().is_success() {
            let error_text = response.text().await?;
            println!("❌ Error de Ollama: {}", error_text);
            return Err(anyhow::anyhow!("Ollama Error: {}", error_text));
        }

        let chat_response: ChatResponse = response.json().await?;
        println!("✅ Respuesta recibida de Ollama");

        Ok(chat_response.response)
    }

    pub async fn chat_with_tools(&self, prompt: &str, model: &str) -> Result<serde_json::Value, anyhow::Error> {
        let system_prompt = r#"RESPONDE EXCLUSIVAMENTE EN JSON. No agregues texto adicional fuera del JSON.

HERRAMIENTAS DISPONIBLES:
- filesystem/createDirectory: Crear carpeta → Parámetros: {"path": "ruta/completa/de/la/carpeta"}
- filesystem/listDirectory: Listar directorio → Parámetros: {"path": "ruta"}
- filesystem/writeFile: Crear archivo → Parámetros: {"path": "ruta/del/archivo", "content": "contenido"}

RUTAS ESPECÍFICAS:
- Escritorio: "/home/gonzamanj/Desktop/"
- Documentos: "/home/gonzamanj/Documents/"

FORMATO DE RESPUESTA OBLIGATORIO:
{
  "response": "tu respuesta textual al usuario",
  "commands": [
    {
      "method": "nombre_de_herramienta",
      "params": {
        "param1": "valor1"
      }
    }
  ]
}

EJEMPLOS:

Usuario: "crea una carpeta llamada proyectos en el escritorio"
{
  "response": "He creado la carpeta 'proyectos' en tu escritorio",
  "commands": [
    {"method": "filesystem/createDirectory", "params": {"path": "/home/gonzamanj/Desktop/proyectos"}}
  ]
}

Usuario: "crea una carpeta asd en el escritorio"
{
  "response": "Carpeta 'asd' creada en el escritorio",
  "commands": [
    {"method": "filesystem/createDirectory", "params": {"path": "/home/gonzamanj/Desktop/asd"}}
  ]
}

Usuario: "lista los archivos en el directorio actual"
{
  "response": "Aquí está el contenido del directorio actual",
  "commands": [
    {"method": "filesystem/listDirectory", "params": {"path": "."}}
  ]
}

Usuario: "hola como estas?"
{
  "response": "¡Hola! Estoy bien, gracias por preguntar",
  "commands": []
}

IMPORTANTE:
- Para carpetas en el ESCRITORIO, usa siempre: "/home/gonzamanj/Desktop/nombre_carpeta"
- Para el DIRECTORIO ACTUAL, usa: "." o "./"
- Si el usuario pide una acción que puedes realizar con las herramientas, USA LOS COMANDOS.
- NUNCA respondas con texto fuera del JSON.
"#;

        // Debug logging
        println!("🔄 Enviando prompt con tools a Ollama...");
        println!("📝 Modelo: {}", model);
        println!("📝 System prompt length: {} caracteres", system_prompt.len());
        println!("📝 User prompt: {}", prompt);

        let request = ChatRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),  // ← Solo el prompt del usuario
            system: system_prompt.to_string(),  // ← System prompt separado
            stream: false,
        };

        let response = self.client
            .post(&format!("{}/api/generate", self.base_url))
            .json(&request)
            .send()
            .await?;

        println!("📨 Status de respuesta Ollama: {}", response.status());

        if !response.status().is_success() {
            let error_text = response.text().await?;
            println!("❌ Error de Ollama: {}", error_text);
            return Err(anyhow::anyhow!("Ollama Error: {}", error_text));
        }

        let chat_response: ChatResponse = response.json().await?;

        println!("📨 Respuesta cruda de Ollama: {}", chat_response.response);

        // Intentar parsear como JSON - ESPECIFICAR EL TIPO aquí
        match serde_json::from_str::<serde_json::Value>(&chat_response.response) {
            Ok(parsed) => {
                println!("✅ JSON parseado correctamente");
                println!("📊 Response: {:?}", parsed["response"]);
                if let Some(commands) = parsed["commands"].as_array() {
                    println!("📊 Commands encontrados: {}", commands.len());
                    for (i, cmd) in commands.iter().enumerate() {
                        println!("  {}. Method: {:?}, Params: {:?}",
                                 i+1, cmd["method"], cmd["params"]);
                    }
                }
                Ok(parsed)
            }
            Err(e) => {
                println!("❌ Error parseando JSON: {}", e);
                println!("🔍 La respuesta NO es JSON válido, usando fallback");
                // Fallback: crear respuesta básica
                Ok(serde_json::json!({
                    "response": chat_response.response,
                    "commands": []
                }))
            }
        }
    }

    // Método adicional para listar modelos disponibles
    pub async fn list_models(&self) -> Result<Vec<String>> {
        let response = self.client
            .get(&format!("{}/api/tags", self.base_url))
            .send()
            .await?;

        if response.status().is_success() {
            #[derive(Debug, Deserialize)]
            struct ModelsResponse {
                models: Vec<ModelInfo>,
            }

            #[derive(Debug, Deserialize)]
            struct ModelInfo {
                name: String,
            }

            let models_response: ModelsResponse = response.json().await?;
            let model_names: Vec<String> = models_response.models
                .into_iter()
                .map(|m| m.name)
                .collect();

            Ok(model_names)
        } else {
            Err(anyhow::anyhow!("No se pudieron obtener los modelos"))
        }
    }
}