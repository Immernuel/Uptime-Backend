use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Monitor {
    pub id: i64,
    pub url: String,
    pub is_up: Option<bool>,
    pub status_code: Option<i32>,
    pub response_ms: Option<i32>,
    pub checked_sec_ago: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewMonitor {
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Up,
    Down,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Pending => "Pending",
            Status::Up => "Up",
            Status::Down => "Down",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Status::Pending => 0x9ca3af,
            Status::Up => 0x22c55e,
            Status::Down => 0xef4444,
        }
    }
}

impl Monitor {
    pub fn status(&self) -> Status {
        match self.is_up {
            None => Status::Pending,
            Some(var) => {
                if var == true {
                    Status::Up
                } else {
                    Status::Down
                }
            }
        }
    }

    pub fn details(&self) -> String {
        let Some(secs) = self.checked_sec_ago else {
            return "Waiting for the first check".to_string();
        };

        let ago = if secs < 60 {
            format!("{secs}s ago")
        } else {
            format!("{}m ago", secs / 60)
        };

        // computing for the response time
        match (self.status(), self.status_code) {
            (Status::Up, _) => format!("{} ms ' {ago}", self.response_ms.unwrap_or(0)),
            (Status::Down, Some(code)) => format!("HTTP {code}"),
            (Status::Down, None) => format!("no response {ago}"),
            (Status::Pending, _) => "Waiting for the first check.....".to_string(),
        }
    }
}

pub fn count_up(monitors: &[Monitor]) -> usize {
    monitors
        .iter()
        .filter(|monitor| monitor.status() == Status::Up)
        .count()
}
