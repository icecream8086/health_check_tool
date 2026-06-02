mod config;
mod handler;
mod pipe;
mod script;
mod state;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info};

use config::{Cli, Config};
use pipe::read_pipe_loop;
use script::run_script_loop;
use state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cli = <Cli as clap::Parser>::parse();

    let content = std::fs::read_to_string(&cli.config).unwrap_or_else(|e| {
        error!("读取配置失败 {}: {}", cli.config.display(), e);
        std::process::exit(1);
    });

    let config: Config = serde_yaml::from_str(&content).unwrap_or_else(|e| {
        error!("解析 YAML 失败: {}", e);
        std::process::exit(1);
    });

    info!(
        "配置加载 OK  listen={}  condition={:?}  pipes={}  scripts={}",
        config.listen,
        config.condition,
        config.pipes.len(),
        config.scripts.len()
    );

    let state: Arc<RwLock<AppState>> = Arc::new(RwLock::new(AppState::from_config(&config)));

    // 启动管道监听器
    for cfg in &config.pipes {
        info!(
            "  pipe  {}  expect={:?}  mode={:?}  read={:?}  timeout={}s",
            cfg.path, cfg.expect, cfg.match_mode, cfg.read_mode, cfg.timeout_secs,
        );
        let s = state.clone();
        let c = cfg.clone();
        tokio::spawn(async move { read_pipe_loop(c, s).await });
    }

    // 启动脚本运行器
    for cfg in &config.scripts {
        info!(
            "  script  {}  args={:?}  interval={}s  timeout={}s",
            cfg.path, cfg.args, cfg.interval_secs, cfg.timeout_secs,
        );
        let s = state.clone();
        let c = cfg.clone();
        tokio::spawn(async move { run_script_loop(c, s).await });
    }

    let router = handler::router(state);

    let listener = tokio::net::TcpListener::bind(&config.listen)
        .await
        .unwrap_or_else(|e| {
            error!("监听 {} 失败: {}", config.listen, e);
            std::process::exit(1);
        });

    info!("HTTP 启动: http://{}/health", config.listen);
    axum::serve(listener, router).await.unwrap();
}
