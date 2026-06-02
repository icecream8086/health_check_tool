use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ─── CLI ────────────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(name = "health_check_tool", version)]
pub struct Cli {
    #[arg(short, long, default_value = "config.yaml")]
    pub config: PathBuf,
}

// ─── Condition ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    All,
    Any,
}

impl Default for Condition {
    fn default() -> Self {
        Self::All
    }
}

// ─── Match / Read / Behavior enums ─────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchMode {
    Exact,
    Contains,
    Regex,
}

impl Default for MatchMode {
    fn default() -> Self {
        Self::Exact
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadMode {
    Blocking,
    Polling,
}

impl Default for ReadMode {
    fn default() -> Self {
        Self::Blocking
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeoutBehavior {
    Unhealthy,
    Exit,
    Warn,
}

impl Default for TimeoutBehavior {
    fn default() -> Self {
        Self::Unhealthy
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotFoundBehavior {
    Wait,
    Exit,
}

impl Default for NotFoundBehavior {
    fn default() -> Self {
        Self::Wait
    }
}

// ─── Pipe Config ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct PipeConfig {
    pub path: String,

    /// 期望值 (显示用, 不直接参与判断)
    #[serde(default)]
    pub expect: String,

    /// 视为 healthy 的值列表. 默认 [expect].
    /// 例: ["1", "-1"] 表示 1 和 -1 都算健康, 只有 0 不健康
    #[serde(default)]
    pub healthy_values: Vec<String>,

    #[serde(default)]
    pub match_mode: MatchMode,

    #[serde(default)]
    pub read_mode: ReadMode,

    #[serde(default = "default_retry")]
    pub retry_interval_ms: u64,

    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,

    #[serde(default)]
    pub on_timeout: TimeoutBehavior,

    #[serde(default)]
    pub on_not_found: NotFoundBehavior,
}

impl PipeConfig {
    /// 获取有效 healthy_values, 未配置时回退为 [expect]
    pub fn effective_healthy_values(&self) -> Vec<String> {
        if self.healthy_values.is_empty() {
            vec![self.expect.clone()]
        } else {
            self.healthy_values.clone()
        }
    }
}

fn default_retry() -> u64 {
    500
}

fn default_timeout() -> u64 {
    30
}

// ─── Script Config ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct ScriptConfig {
    /// 脚本路径 (如 ./curl/check.sh)
    pub path: String,

    /// 命令行参数
    #[serde(default)]
    pub args: Vec<String>,

    /// 执行间隔 (秒)
    #[serde(default = "default_script_interval")]
    pub interval_secs: u64,

    /// 执行超时 (秒)
    #[serde(default = "default_script_timeout")]
    pub timeout_secs: u64,

    /// 执行失败/超时行为
    #[serde(default)]
    pub on_error: ScriptTimeoutBehavior,
}

fn default_script_interval() -> u64 {
    10
}

fn default_script_timeout() -> u64 {
    5
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptTimeoutBehavior {
    Unhealthy,
    Exit,
    Warn,
}

impl Default for ScriptTimeoutBehavior {
    fn default() -> Self {
        Self::Unhealthy
    }
}

// ─── Root Config ────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_listen")]
    pub listen: String,

    #[serde(default)]
    pub condition: Condition,

    pub pipes: Vec<PipeConfig>,

    #[serde(default)]
    pub scripts: Vec<ScriptConfig>,
}

fn default_listen() -> String {
    "0.0.0.0:8080".into()
}
