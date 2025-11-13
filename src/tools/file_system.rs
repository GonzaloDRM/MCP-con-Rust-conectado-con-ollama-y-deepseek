// src/tools/file_system.rs
use std::fs;
use std::path::Path;
use anyhow::Result;

pub struct FileSystemTool;

impl FileSystemTool {
    pub fn new() -> Self {
        Self
    }

    pub fn create_directory(&self, path: &str) -> Result<String> {
        let path = Path::new(path);

        if path.exists() {
            return Ok(format!("La carpeta '{}' ya existe", path.display()));
        }

        fs::create_dir_all(path)?;
        Ok(format!("✅ Carpeta creada: {}", path.display()))
    }

    pub fn list_directory(&self, path: &str) -> Result<String> {
        let path = Path::new(path);

        if !path.exists() {
            return Ok(format!("❌ El path '{}' no existe", path.display()));
        }

        let entries: Vec<String> = fs::read_dir(path)?
            .filter_map(|entry| {
                let e = entry.ok()?;
                let name = e.file_name().to_string_lossy().to_string();
                let file_type = e.file_type().ok()?;

                Some(if file_type.is_dir() {
                    format!("📁 {}", name)
                } else {
                    format!("📄 {}", name)
                })
            })
            .collect();

        if entries.is_empty() {
            Ok("📁 Carpeta vacía".to_string())
        } else {
            Ok(entries.join("\n"))
        }
    }

    pub fn write_file(&self, path: &str, content: &str) -> Result<String> {
        if let Some(parent) = Path::new(path).parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(path, content)?;
        Ok(format!("✅ Archivo creado: {}", path))
    }
}