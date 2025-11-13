// src/deepseek/client.rs
use anyhow::Result;
use serde::{Deserialize, Serialize};

// 1. Define un mensaje individual en la conversación
#[derive(Debug, Serialize, Deserialize, Clone)]  // Agregué Clone aquí
pub struct ChatMessage {
    pub role: String,      // "user" o "assistant"
    pub content: String,   // El texto del mensaje
}

// 2. Define la estructura COMPLETA del request a la API
#[derive(Debug, Serialize)]  // Asegurate que tenga Serialize
pub struct ChatRequest {
    pub model: String,           // "deepseek-chat"
    pub messages: Vec<ChatMessage>, // Historial de mensajes
    pub stream: bool,           // Agregué este campo que es requerido
}

// 3. Respuesta de la API
#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<Choice>,  // Array de posibles respuestas
}

// 4. Cada choice contiene un mensaje
#[derive(Debug, Deserialize)]
pub struct Choice {
    pub message: ChatMessage,  // La respuesta del modelo
}

// 5. Cliente que maneja la comunicación con DeepSeek
pub struct DeepSeekClient {
    api_key: String,
    client: reqwest::Client,
}

impl DeepSeekClient {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
        }
    }

    pub async fn chat(&self, prompt: &str) -> Result<String> {
        // Crear el mensaje del usuario
        let messages = vec![ChatMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        }];

        // Crear el request COMPLETO - FIJATE LOS CAMPOS
        let request = ChatRequest {
            model: "deepseek-chat".to_string(),
            messages,  // Esto es shorthand para messages: messages
            stream: false,  // Importantísimo: no queremos streaming
        };

        // Hacer la llamada HTTP POST a la API
        let response = self.client
            .post("https://api.deepseek.com/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")  // Agregué este header
            .json(&request)  // Serializa automáticamente a JSON
            .send()
            .await?;

        // Verificar si la request fue exitosa
        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(anyhow::anyhow!("API Error: {}", error_text));
        }

        // Parsear la respuesta JSON
        let chat_response: ChatResponse = response.json().await?;

        // Extraer el contenido de la primera respuesta
        if let Some(first_choice) = chat_response.choices.first() {
            Ok(first_choice.message.content.clone())
        } else {
            Err(anyhow::anyhow!("No choices in response"))
        }
    }
}