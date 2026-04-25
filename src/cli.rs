use clap::Parser;

#[derive(Parser, Debug)]
#[clap(
    name = "rproxy2",
    version = "0.1.0",
    about = "HTTP/HTTPS proxy server",
    long_about = "
简单易用的 HTTP/HTTPS 代理服务器

命令格式:
  rproxy2 start [config_file]
  rproxy2 status
  rproxy2 reload

示例:
  rproxy2 start                    # 使用默认 config.toml 启动
  rproxy2 start /etc/rproxy2.toml  # 使用指定配置文件启动
  rproxy2 status                    # 检查服务状态
  rproxy2 reload                    # 重新加载配置
"
)]
pub struct Cli {
    #[clap(subcommand)]
    pub action: Action,
}

#[derive(Parser, Debug)]
pub enum Action {
    #[clap(
        about = "启动代理服务器",
        long_about = "
启动代理服务器

示例:
  rproxy2 start
  rproxy2 start /etc/rproxy2.toml
"
    )]
    Start {
        #[clap(help = "配置文件路径 (默认: config.toml)")]
        config: Option<String>,
    },
    
    #[clap(
        about = "检查服务状态",
        long_about = "
检查代理服务器运行状态

示例:
  rproxy2 status
"
    )]
    Status,
    
    #[clap(
        about = "重新加载配置",
        long_about = "
运行时重新加载配置文件

示例:
  rproxy2 reload
"
    )]
    Reload,
}

pub fn print_json_result<T: serde::Serialize>(result: &T) {
    match serde_json::to_string_pretty(result) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("{{\"error\": \"{}\"}}", e),
    }
}
