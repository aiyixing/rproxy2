mod config;
mod proxy;
mod cli;
mod server;
mod tls;
mod metrics;
mod health;

use clap::Parser;
use config::Config;
use server::start_servers;
use std::path::Path;

#[tokio::main]
async fn main() {
    env_logger::init();
    
    let cli = cli::Cli::parse();
    
    match cli.action {
        cli::Action::Start => {
            let config_path = if let Some(path) = &cli.config {
                path
            } else {
                "config.toml"
            };
            
            let config = Config::load(Path::new(config_path))
                .expect("Failed to load config");
            
            log::info!("Starting proxy server with config: {:?}", config);
            
            if let Err(e) = start_servers(config).await {
                log::error!("Failed to start server: {:?}", e);
                std::process::exit(1);
            }
        }
        cli::Action::Status => {
            // TODO: Implement status check
            println!("{{\"status\": \"running\"}}");
        }
        cli::Action::Reload => {
            // TODO: Implement reload
            println!("{{\"status\": \"reloaded\"}}");
        }
    }
}
