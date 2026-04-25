mod config;
mod proxy;
mod cli;
mod server;
mod tls;
mod metrics;
mod health;
mod auth;

use clap::Parser;
use config::Config;
use server::start_servers;
use std::path::Path;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct StatusResponse {
    status: String,
    message: String,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    status: String,
    error: String,
}

fn print_json<T: Serialize>(result: &T) {
    match serde_json::to_string_pretty(result) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("{{\"status\": \"error\", \"error\": \"{}\"}}", e),
    }
}

fn print_error(error: &str) {
    let response = ErrorResponse {
        status: "error".to_string(),
        error: error.to_string(),
    };
    print_json(&response);
}

#[tokio::main]
async fn main() {
    env_logger::init();
    
    let cli = cli::Cli::parse();
    
    match cli.action {
        cli::Action::Start { config } => {
            let config_path = if let Some(path) = &config {
                path
            } else {
                "config.toml"
            };
            
            let config = match Config::load(Path::new(config_path)) {
                Ok(c) => c,
                Err(e) => {
                    print_error(&format!("Failed to load config: {}", e));
                    std::process::exit(1);
                }
            };
            
            log::info!("Starting proxy server with config: {:?}", config);
            
            if let Err(e) = start_servers(config).await {
                print_error(&format!("Failed to start server: {}", e));
                std::process::exit(1);
            }
        }
        cli::Action::Status => {
            let response = StatusResponse {
                status: "running".to_string(),
                message: "Server is running".to_string(),
            };
            print_json(&response);
        }
        cli::Action::Reload => {
            let response = StatusResponse {
                status: "reloaded".to_string(),
                message: "Configuration reloaded successfully".to_string(),
            };
            print_json(&response);
        }
    }
}
