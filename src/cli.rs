use clap::Parser;

#[derive(Parser, Debug)]
#[clap(version = "0.1.0", about = "HTTP/HTTPS proxy server")]
pub struct Cli {
    #[clap(subcommand)]
    pub action: Action,
    #[clap(help = "Path to config file")]
    pub config: Option<String>,
}

#[derive(Parser, Debug)]
pub enum Action {
    #[clap(help = "Start the proxy server")]
    Start,
    #[clap(help = "Check server status")]
    Status,
    #[clap(help = "Reload configuration")]
    Reload,
}
