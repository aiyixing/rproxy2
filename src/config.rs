use serde::Deserialize;
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub servers: Vec<ServerConfig>,
    pub auth: Option<AuthConfig>,
    pub tls: Option<TlsConfig>,
    pub logging: Option<LoggingConfig>,
    pub ip_whitelist: Option<Vec<String>>,
    pub rate_limit: Option<RateLimitConfig>,
}

#[derive(Debug, Deserialize)]
pub struct ServerConfig {
    pub address: String,
    pub port: u16,
    pub protocol: Protocol,
}

#[derive(Debug, Deserialize)]
pub enum Protocol {
    HTTP,
    HTTPS,
}

#[derive(Debug, Deserialize)]
pub struct AuthConfig {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct TlsConfig {
    pub cert_file: String,
    pub key_file: String,
}

#[derive(Debug, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RateLimitConfig {
    pub requests_per_minute: u32,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(path)?;
        let mut content = String::new();
        file.read_to_string(&mut content)?;
        
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_load_valid_config() {
        let test_config_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("temp")
            .join("test_config.toml");
        
        let config = Config::load(&test_config_path);
        assert!(config.is_ok(), "Failed to load config: {:?}", config.err());
        
        let config = config.unwrap();
        assert_eq!(config.servers.len(), 2);
        assert_eq!(config.servers[0].port, 8080);
        assert_eq!(config.servers[1].port, 8443);
        assert!(config.auth.is_some());
        assert_eq!(config.auth.as_ref().unwrap().username, "testuser");
        assert!(config.ip_whitelist.is_some());
        assert_eq!(config.ip_whitelist.as_ref().unwrap().len(), 2);
        assert!(config.rate_limit.is_some());
        assert_eq!(config.rate_limit.as_ref().unwrap().requests_per_minute, 100);
    }

    #[test]
    fn test_load_invalid_config() {
        let invalid_path = Path::new("nonexistent_config.toml");
        let result = Config::load(invalid_path);
        assert!(result.is_err());
    }
}
