use std::env;

pub struct Config {
    pub deepseek_api_key: String,
    pub mcp_port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        Ok(Config {
            deepseek_api_key: env::var("DEEPSEEK_API_KEY")?,
            mcp_port: env::var("MCP_PORT")
                .unwrap_or("3000".to_string())
                .parse()
            .unwrap_or(3000),
        })
    }
}