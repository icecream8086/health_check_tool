use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

use crate::config::{ScriptConfig, ScriptTimeoutBehavior};
use crate::state::AppState;

pub async fn run_script_loop(cfg: ScriptConfig, app: Arc<RwLock<AppState>>) {
    loop {
        let output = Command::new(&cfg.path)
            .args(&cfg.args)
            .output()
            .await;

        match output {
            Ok(out) => {
                let code = out.status.code().unwrap_or(-1);
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_lowercase();
                let stderr = String::from_utf8_lossy(&out.stderr);

                let healthy = stdout.contains("true") || stdout.contains("ok");
                info!(
                    "[script {}] exit={} stdout={:?} healthy={}",
                    cfg.path, code, stdout, healthy
                );

                if !stderr.is_empty() {
                    warn!("[script {}] stderr: {}", cfg.path, stderr.trim());
                }

                let mut state = app.write().await;
                state.set_script(&cfg.path, stdout.clone(), healthy);
            }
            Err(e) => {
                match cfg.on_error {
                    ScriptTimeoutBehavior::Unhealthy => {
                        error!("[script {}] 执行失败: {}", cfg.path, e);
                        app.write().await.set_script_unhealthy(&cfg.path);
                    }
                    ScriptTimeoutBehavior::Exit => {
                        error!("[script {}] 执行失败, 退出: {}", cfg.path, e);
                        std::process::exit(1);
                    }
                    ScriptTimeoutBehavior::Warn => {
                        warn!("[script {}] 执行失败: {}", cfg.path, e);
                    }
                }
            }
        }

        tokio::time::sleep(Duration::from_secs(cfg.interval_secs)).await;
    }
}
