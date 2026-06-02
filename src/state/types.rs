use serde::Serialize;

use crate::config::{Condition, Config};

// ─── Per‑pipe Runtime State ─────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct PipeState {
    pub path: String,
    pub healthy: bool,
    pub value: Option<String>,
    pub expected: String,
    pub healthy_values: Vec<String>,
}

// ─── Per‑script Runtime State ───────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct ScriptState {
    pub path: String,
    pub healthy: bool,
    pub last_output: Option<String>,
}

// ─── App Global State ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct AppState {
    pub healthy: bool,
    pub condition: Condition,
    pub pipes: Vec<PipeState>,
    pub scripts: Vec<ScriptState>,
}

impl AppState {
    pub fn from_config(config: &Config) -> Self {
        let pipes = config
            .pipes
            .iter()
            .map(|p| PipeState {
                path: p.path.clone(),
                healthy: false,
                value: None,
                expected: p.expect.clone(),
                healthy_values: p.effective_healthy_values(),
            })
            .collect();
        let scripts = config
            .scripts
            .iter()
            .map(|s| ScriptState {
                path: s.path.clone(),
                healthy: false,
                last_output: None,
            })
            .collect();
        Self {
            healthy: false,
            condition: config.condition,
            pipes,
            scripts,
        }
    }

    // ── pipe 操作 ──

    pub fn set_pipe(&mut self, path: &str, value: String, healthy: bool) {
        if let Some(p) = self.pipes.iter_mut().find(|p| p.path == path) {
            p.value = Some(value);
            p.healthy = healthy;
        }
        self.recalc();
    }

    pub fn set_pipe_unhealthy(&mut self, path: &str) {
        if let Some(p) = self.pipes.iter_mut().find(|p| p.path == path) {
            p.healthy = false;
        }
        self.recalc();
    }

    // ── script 操作 ──

    pub fn set_script(&mut self, path: &str, output: String, healthy: bool) {
        if let Some(s) = self.scripts.iter_mut().find(|s| s.path == path) {
            s.last_output = Some(output);
            s.healthy = healthy;
        }
        self.recalc();
    }

    pub fn set_script_unhealthy(&mut self, path: &str) {
        if let Some(s) = self.scripts.iter_mut().find(|s| s.path == path) {
            s.healthy = false;
        }
        self.recalc();
    }

    // ── 条件重算 ──

    fn recalc(&mut self) {
        let ok = match self.condition {
            Condition::All => {
                self.pipes.iter().all(|p| p.healthy) && self.scripts.iter().all(|s| s.healthy)
            }
            Condition::Any => {
                self.pipes.iter().any(|p| p.healthy) || self.scripts.iter().any(|s| s.healthy)
            }
        };
        self.healthy = ok;
    }
}
