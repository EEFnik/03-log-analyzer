use super::log_entry::{LogEntry, LogLevel};
use super::regex_parser::ExtendedLogInfo;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref NGINX_REGEX: Regex =
        Regex::new(r#"^(\S+) - - \[([^\]]+)\] "(\S+) (\S+) HTTP/\S+" (\d{3}) (\d+)"#).unwrap();
    static ref APACHE_REGEX: Regex =
        Regex::new(r#"^(\S+) - - \[([^\]]+)\] "(\S+) (\S+) HTTP/\S+" (\d{3}) (\d+)"#).unwrap();
    static ref STANDARD_REGEX: Regex = Regex::new(r"^\[([^\]]+)\] (\w+) (.+)$").unwrap();
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LogFormat {
    Standard,
    Apache,
    Nginx,
}

impl LogFormat {
    pub fn detect(line: &str) -> Option<LogFormat> {
        if STANDARD_REGEX.is_match(line) {
            Some(LogFormat::Standard)
        } else if NGINX_REGEX.is_match(line) || APACHE_REGEX.is_match(line) {
            Some(LogFormat::Nginx)
        } else {
            None
        }
    }
}

pub fn parse_nginx(line: &str) -> Option<LogEntry> {
    let caps = NGINX_REGEX.captures(line)?;

    let ip = caps.get(1)?.as_str();
    let timestamp = caps.get(2)?.as_str();
    let method = caps.get(3)?.as_str();
    let path = caps.get(4)?.as_str();
    let status_code: u16 = caps.get(5)?.as_str().parse().ok()?;
    let size: usize = caps.get(6)?.as_str().parse().ok()?;

    let level = match status_code {
        200..=299 => LogLevel::Info,
        300..=399 => LogLevel::Info,
        400..=499 => LogLevel::Warn,
        500..=599 => LogLevel::Error,
        _ => LogLevel::Debug,
    };

    let message = format!(r#"{} "{} {}" {} {}"#, ip, method, path, status_code, size);
    let extended = Some(ExtendedLogInfo {
        ip_adresses: vec![ip.to_string()],
        http_method: Some(method.to_string()),
        url_path: Some(path.to_string()),
        status_code: Some(status_code),
    });

    Some(LogEntry {
        timestamp: normalize_timestamp(timestamp),
        level,
        message,
        extended,
    })
}

pub fn parse_apache(line: &str) -> Option<LogEntry> {
    parse_nginx(line)
}

pub fn parse_standard(line: &str) -> Option<LogEntry> {
    let caps = STANDARD_REGEX.captures(line)?;

    let timestamp = caps.get(1)?.as_str();
    let level_str = caps.get(2)?.as_str();
    let message = caps.get(3)?.as_str();

    let level = LogLevel::from_str(level_str)?;

    let extended = Some(ExtendedLogInfo::extract(line));

    Some(LogEntry {
        timestamp: timestamp.to_string(),
        level,
        message: message.to_string(),
        extended,
    })
}

pub fn normalize_timestamp(ts: &str) -> String {
    if let Some(caps) = Regex::new(r"(\d{2})/(\w{3})/(\d{4}):(\d{2}:\d{2}:\d{2})")
        .unwrap()
        .captures(ts)
    {
        let day = caps.get(1).unwrap().as_str();
        let month = caps.get(2).unwrap().as_str();
        let year = caps.get(3).unwrap().as_str();
        let time = caps.get(4).unwrap().as_str();

        let month_num = match month {
            "Jan" => "01",
            "Feb" => "02",
            "Mar" => "03",
            "Apr" => "04",
            "May" => "05",
            "Jun" => "06",
            "Jul" => "07",
            "Aug" => "08",
            "Sep" => "09",
            "Oct" => "10",
            "Nov" => "11",
            "Dec" => "12",
            _ => "01",
        };

        format!("{}-{}-{} {}", year, month_num, day, time)
    } else {
        ts.to_string()
    }
}

pub fn parse_auto(line: &str) -> Option<LogEntry> {
    match LogFormat::detect(line) {
        Some(LogFormat::Standard) => parse_standard(line),
        Some(LogFormat::Nginx) => parse_nginx(line),
        Some(LogFormat::Apache) => parse_apache(line),
        None => None,
    }
}
