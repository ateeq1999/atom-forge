//! Forge-specific filters

use serde_json::Value;

pub mod currency {
    use super::*;

    pub fn filter(value: &Value, _args: &[Value]) -> Result<Value, String> {
        match value {
            Value::Number(n) => {
                let amount = n.as_f64().unwrap_or(0.0);
                Ok(Value::String(format!("${:.2}", amount)))
            }
            Value::String(s) => s
                .parse::<f64>()
                .map(|n| Value::String(format!("${:.2}", n)))
                .map_err(|_| "Invalid number".to_string()),
            _ => Err("Expected number or numeric string".to_string()),
        }
    }
}

pub mod file_size {
    use super::*;

    pub fn filter(value: &Value, _args: &[Value]) -> Result<Value, String> {
        let bytes = match value {
            Value::Number(n) => n.as_u64().unwrap_or(0),
            Value::String(s) => s.parse::<u64>().unwrap_or(0),
            _ => return Err("Expected number".to_string()),
        };

        let units = ["B", "KB", "MB", "GB", "TB"];
        let mut size = bytes as f64;
        let mut unit_idx = 0;

        while size >= 1024.0 && unit_idx < units.len() - 1 {
            size /= 1024.0;
            unit_idx += 1;
        }

        Ok(Value::String(format!("{:.1} {}", size, units[unit_idx])))
    }
}

pub mod time_ago {
    use super::*;

    pub fn filter(value: &Value, _args: &[Value]) -> Result<Value, String> {
        let secs = match value {
            Value::Number(n) => n.as_i64().unwrap_or(0),
            Value::String(s) => s.parse::<i64>().unwrap_or(0),
            _ => return Err("Expected number".to_string()),
        };

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let interval = now - secs;

        let result = if interval < 60 {
            "just now".to_string()
        } else if interval < 3600 {
            let mins = interval / 60;
            format!("{} minute{} ago", mins, if mins == 1 { "" } else { "s" })
        } else if interval < 86400 {
            let hours = interval / 3600;
            format!("{} hour{} ago", hours, if hours == 1 { "" } else { "s" })
        } else if interval < 2592000 {
            let days = interval / 86400;
            format!("{} day{} ago", days, if days == 1 { "" } else { "s" })
        } else if interval < 31536000 {
            let months = interval / 2592000;
            format!("{} month{} ago", months, if months == 1 { "" } else { "s" })
        } else {
            let years = interval / 31536000;
            format!("{} year{} ago", years, if years == 1 { "" } else { "s" })
        };

        Ok(Value::String(result))
    }
}
