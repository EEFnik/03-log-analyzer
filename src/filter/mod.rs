use crate::parser::{LogEntry, LogLevel};

pub struct Filters {
    date_from: Option<String>,
    date_to: Option<String>,
    level: Option<LogLevel>,
}

impl Filters {
    pub fn apply(&self, logs: Vec<LogEntry>) -> Vec<LogEntry> {
        let mut filtered = logs;

        if let Some(ref from) = self.date_from {
            filtered = filter_by_date_from(filtered, from);
        }

        if let Some(ref to) = self.date_to {
            filtered = filter_by_date_to(filtered, to);
        }

        if let Some(ref lvl) = self.level {
            filtered = filter_by_level(filtered, lvl.clone());
        }

        filtered
    }
}

pub fn filter_by_level(logs: Vec<LogEntry>, level: LogLevel) -> Vec<LogEntry> {
    logs.into_iter().filter(|log| log.level == level).collect()
}

pub fn filter_by_date_range(logs: Vec<LogEntry>, date_from: &str, date_to: &str) -> Vec<LogEntry> {
    logs.into_iter()
        .filter(|log| log.timestamp.as_str() >= date_from && log.timestamp.as_str() <= date_to)
        .collect()
}

/// Фильтрует логи по дате "от" (включительно)
pub fn filter_by_date_from(logs: Vec<LogEntry>, date_from: &str) -> Vec<LogEntry> {
    logs.into_iter()
        .filter(|log| log.timestamp.as_str() >= date_from)
        .collect()
}

pub fn filter_by_date_to(logs: Vec<LogEntry>, date_to: &str) -> Vec<LogEntry> {
    logs.into_iter()
        .filter(|log| log.timestamp.as_str() <= date_to)
        .collect()
}
