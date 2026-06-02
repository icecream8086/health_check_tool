use std::fs;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

use crate::config::{MatchMode, NotFoundBehavior, PipeConfig, ReadMode, TimeoutBehavior};
use crate::state::AppState;

// ─── Matching ───────────────────────────────────────────────────────────────

fn matches_any(value: &str, candidates: &[String], mode: &MatchMode) -> bool {
    candidates.iter().any(|c| match mode {
        MatchMode::Exact => value == c,
        MatchMode::Contains => value.contains(c.as_str()),
        MatchMode::Regex => regex::Regex::new(c)
            .map(|re| re.is_match(value))
            .unwrap_or(false),
    })
}

// ─── Pipe Reader ────────────────────────────────────────────────────────────

pub async fn read_pipe_loop(cfg: PipeConfig, app: Arc<RwLock<AppState>>) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(cfg.timeout_secs);
    let mut logged_timeout = false;
    let healthy_vals = cfg.effective_healthy_values();

    loop {
        match fs::File::open(&cfg.path) {
            Ok(mut file) => {
                let mut buf = String::new();
                if let Err(e) = file.read_to_string(&mut buf) {
                    error!("[{}] 读取失败: {}", cfg.path, e);
                    tokio::time::sleep(Duration::from_millis(cfg.retry_interval_ms)).await;
                    continue;
                }

                let trimmed = buf.trim().to_owned();
                let ok = matches_any(&trimmed, &healthy_vals, &cfg.match_mode);
                info!(
                    "[{}] = {} (healthy={}, healthy_if={:?})",
                    cfg.path, trimmed, ok, healthy_vals
                );

                let mut state = app.write().await;
                state.set_pipe(&cfg.path, trimmed, ok);
            }
            Err(e) => {
                match cfg.on_not_found {
                    NotFoundBehavior::Wait => {
                        error!("[{}] 未找到: {}", cfg.path, e);
                        app.write().await.set_pipe_unhealthy(&cfg.path);
                        tokio::time::sleep(Duration::from_millis(cfg.retry_interval_ms)).await;
                    }
                    NotFoundBehavior::Exit => {
                        error!("[{}] 未找到, 退出: {}", cfg.path, e);
                        std::process::exit(1);
                    }
                }
                continue;
            }
        }

        // ── Timeout handling ──
        if tokio::time::Instant::now() > deadline && !logged_timeout {
            match cfg.on_timeout {
                TimeoutBehavior::Exit => {
                    error!("[{}] 超时 {}s, 退出", cfg.path, cfg.timeout_secs);
                    std::process::exit(1);
                }
                TimeoutBehavior::Warn => {
                    warn!("[{}] 超时 {}s, 未收到期望值", cfg.path, cfg.timeout_secs);
                }
                TimeoutBehavior::Unhealthy => {
                    warn!("[{}] 超时 {}s, 标记 unhealthy", cfg.path, cfg.timeout_secs);
                    app.write().await.set_pipe_unhealthy(&cfg.path);
                }
            }
            logged_timeout = true;
        }

        match cfg.read_mode {
            ReadMode::Blocking => { /* re‑open FIFO immediately — blocks if no writer */ }
            ReadMode::Polling => {
                tokio::time::sleep(Duration::from_millis(cfg.retry_interval_ms)).await;
            }
        }
    }
}
