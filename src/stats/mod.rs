use crate::parser::{LogEntry, LogLevel};
use std::collections::HashMap;

use colored::*;

pub struct Statistics {
    pub total: usize,
    pub by_level: HashMap<LogLevel, usize>,
    pub top_messages: Vec<(String, usize)>,
}

impl Statistics {
    pub fn from_logs(logs: &[LogEntry]) -> Self {
        let mut counts: HashMap<LogLevel, usize> = HashMap::new();
        for log in logs {
            *counts.entry(log.level).or_insert(0) += 1;
        }

        let mut message_counts: HashMap<String, usize> = HashMap::new();
        for log in logs {
            *message_counts.entry(log.message.clone()).or_insert(0) += 1;
        }

        let mut top_messages: Vec<(String, usize)> = message_counts.into_iter().collect();
        top_messages.sort_by(|a, b| b.1.cmp(&a.1));
        top_messages.truncate(5);

        Statistics {
            total: logs.len(),
            by_level: counts,
            top_messages,
        }
    }

    fn percentage(count: usize, total: usize) -> f64 {
        if total == 0 {
            0.0
        } else {
            (count as f64 / total as f64) * 100.0
        }
    }

    pub fn print(&self) {
        println!("\n=== LOG STATISTICS ===");
        println!("Total logs: {}", self.total);
        println!("───────────────────────");

        let levels = [
            LogLevel::Error,
            LogLevel::Warn,
            LogLevel::Info,
            LogLevel::Debug,
        ];

        for level in &levels {
            let count = self.by_level.get(level).unwrap_or(&0);
            let pct = Self::percentage(*count, self.total);

            let level_str = match level {
                LogLevel::Error => format!("{:5}", "ERROR").red().bold(),
                LogLevel::Warn => format!("{:5}", "WARN").yellow().bold(),
                LogLevel::Info => format!("{:5}", "INFO").green(),
                LogLevel::Debug => format!("{:5}", "DEBUG").blue(),
            };

            println!(
                "{:5} : {:3} ({:5.1}%)",
                format!("{}", level_str),
                count,
                pct
            );
        }
        println!("=== === === === ===\n");

        if !self.top_messages.is_empty() {
            println!("\n{}", "═══ TOP 5 MESSAGES ═══".yellow().bold());
            for (i, (message, count)) in self.top_messages.iter().enumerate() {
                let short_msg = if message.len() > 50 {
                    format!("{}...", &message[..47])
                } else {
                    message.clone()
                };
                println!(
                    "{}. {} ({}x)",
                    (i + 1).to_string().yellow(),
                    short_msg,
                    count.to_string().bold()
                );
            }
            println!("{}", "═══════════════════════".yellow());
        }
    }

    pub fn print_hourly_stats(logs: &[LogEntry]) {
        if logs.is_empty() {
            return;
        }

        println!("\n{}", "═══ HOURLY DISTRIBUTION ═══".magenta().bold());

        let mut hourly: HashMap<String, usize> = HashMap::new();

        for log in logs {
            // Извлекаем час из timestamp "2024-10-17 10:00:00"
            if let Some(hour) = log.timestamp.split(' ').nth(1) {
                if let Some(h) = hour.split(':').next() {
                    *hourly.entry(h.to_string()).or_insert(0) += 1;
                }
            }
        }

        let mut hours: Vec<(String, usize)> = hourly.into_iter().collect();
        hours.sort_by(|a, b| a.0.cmp(&b.0));

        let max_count = hours.iter().map(|(_, c)| *c).max().unwrap_or(1);

        for (hour, count) in hours {
            let bar_len = (count * 40 / max_count).max(1);
            let bar = "█".repeat(bar_len);

            println!(
                "{}:00 {} {} ({})",
                hour.cyan(),
                bar.green(),
                count.to_string().bold(),
                "logs".dimmed()
            );
        }

        println!("{}\n", "═══════════════════════════".magenta());
    }

    pub fn print_extended_stats(logs: &[LogEntry]) {
        if logs.is_empty() {
            return;
        }

        // Собираем IP адреса
        let mut ip_counts: HashMap<String, usize> = HashMap::new();
        let mut http_methods: HashMap<String, usize> = HashMap::new();
        let mut status_codes: HashMap<u16, usize> = HashMap::new();

        for log in logs {
            if let Some(ref ext) = log.extended {
                for ip in &ext.ip_adresses {
                    *ip_counts.entry(ip.clone()).or_insert(0) += 1;
                }

                if let Some(ref method) = ext.http_method {
                    *http_methods.entry(method.clone()).or_insert(0) += 1;
                }

                if let Some(status) = ext.status_code {
                    *status_codes.entry(status).or_insert(0) += 1;
                }
            }
        }

        if !ip_counts.is_empty() {
            println!("\n{}", "═══ TOP IP ADDRESSES ═══".cyan().bold());
            let mut ips: Vec<_> = ip_counts.into_iter().collect();
            ips.sort_by(|a, b| b.1.cmp(&a.1));
            ips.truncate(10);

            for (i, (ip, count)) in ips.iter().enumerate() {
                println!("{}. {} ({}x)", (i + 1).to_string().cyan(), ip.bold(), count);
            }
            println!("{}", "═══════════════════════".cyan());
        }

        if !http_methods.is_empty() {
            println!("\n{}", "═══ HTTP METHODS ═══".green().bold());
            for (method, count) in http_methods {
                println!("{}: {}x", method.bold(), count);
            }
            println!("{}", "════════════════════".green());
        }

        if !status_codes.is_empty() {
            println!("\n{}", "═══ HTTP STATUS CODES ═══".magenta().bold());
            let mut statuses: Vec<_> = status_codes.into_iter().collect();
            statuses.sort_by_key(|k| k.0);

            for (status, count) in statuses {
                let status_str = match status {
                    200..=299 => format!("{}", status).green(),
                    300..=399 => format!("{}", status).cyan(),
                    400..=499 => format!("{}", status).yellow(),
                    500..=599 => format!("{}", status).red(),
                    _ => format!("{}", status).normal(),
                };
                println!("{}: {}x", status_str.bold(), count);
            }
            println!("{}", "═════════════════════════".magenta());
        }
    }
}
