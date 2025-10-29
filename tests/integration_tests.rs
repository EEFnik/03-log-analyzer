use log_analyzer::parser::formats::{normalize_timestamp, parse_auto, parse_nginx};
use log_analyzer::parser::regex_parser::{
    extract_http_method, extract_ips, extract_status_code, extract_url_path,
};
use log_analyzer::{export, filter, LogEntry, LogFormat, LogLevel, Statistics};

#[test]
fn test_parse_log_entry() {
    let line = "[2024-10-17 10:00:00] ERROR Connection refused";
    let entry = LogEntry::parse(line).unwrap();

    assert_eq!(entry.timestamp, "2024-10-17 10:00:00");
    assert_eq!(entry.level, LogLevel::Error);
    assert_eq!(entry.message, "Connection refused");
}

#[test]
fn test_filter_by_level() {
    let logs = vec![
        LogEntry {
            timestamp: "2024-10-17 10:00:00".to_string(),
            level: LogLevel::Error,
            message: "Error 1".to_string(),
            extended: None,
        },
        LogEntry {
            timestamp: "2024-10-17 10:01:00".to_string(),
            level: LogLevel::Info,
            message: "Info 1".to_string(),
            extended: None,
        },
        LogEntry {
            timestamp: "2024-10-17 10:02:00".to_string(),
            level: LogLevel::Error,
            message: "Error 2".to_string(),
            extended: None,
        },
    ];

    let filtered = filter::filter_by_level(logs, LogLevel::Error);

    assert_eq!(filtered.len(), 2);
    assert_eq!(filtered[0].message, "Error 1");
    assert_eq!(filtered[1].message, "Error 2");
}

#[test]
fn test_statistics() {
    let logs = vec![
        LogEntry {
            timestamp: "2024-10-17 10:00:00".to_string(),
            level: LogLevel::Error,
            message: "Error".to_string(),
            extended: None,
        },
        LogEntry {
            timestamp: "2024-10-17 10:01:00".to_string(),
            level: LogLevel::Info,
            message: "Info".to_string(),
            extended: None,
        },
        LogEntry {
            timestamp: "2024-10-17 10:02:00".to_string(),
            level: LogLevel::Error,
            message: "Error 2".to_string(),
            extended: None,
        },
    ];

    let stats = Statistics::from_logs(&logs);

    assert_eq!(stats.total, 3);
    assert_eq!(stats.by_level[&LogLevel::Error], 2);
    assert_eq!(stats.by_level[&LogLevel::Info], 1);
}

#[test]
fn test_csv_export() {
    use std::fs;

    let logs = vec![LogEntry {
        timestamp: "2024-10-17 10:00:00".to_string(),
        level: LogLevel::Error,
        message: "Test message".to_string(),
        extended: None,
    }];

    let filename = "test_output.csv";

    export::export_to_csv(&logs, filename).unwrap();

    let content = fs::read_to_string(filename).unwrap();
    assert!(content.contains("timestamp,level,message"));
    assert!(content.contains("2024-10-17 10:00:00,ERROR,Test message"));

    fs::remove_file(filename).ok();
}

#[test]
fn test_extract_ip() {
    let text = "192.168.1.1 - - [17/Oct/2024:10:00:00]";
    let ips = extract_ips(text);
    assert_eq!(ips, vec!["192.168.1.1"]);
}

#[test]
fn test_extract_http_method() {
    let text = r#""GET /api/users HTTP/1.1""#;
    let method = extract_http_method(text);
    assert_eq!(method, Some("GET".to_string()));
}

#[test]
fn test_extract_url_path() {
    let text = r#""GET /api/users HTTP/1.1""#;
    let path = extract_url_path(text);
    assert_eq!(path, Some("/api/users".to_string()));
}

#[test]
fn test_extract_status_code() {
    let text = "GET /api/users 200 1234";
    let status = extract_status_code(text);
    assert_eq!(status, Some(200));
}

#[test]
fn test_detect_standard() {
    let line = "[2024-10-17 10:00:00] ERROR Connection refused";
    assert_eq!(LogFormat::detect(line), Some(LogFormat::Standard));
}

#[test]
fn test_detect_nginx() {
    let line = r#"192.168.1.1 - - [17/Oct/2024:10:00:00 +0000] "GET /api/users HTTP/1.1" 200 1234"#;
    assert_eq!(LogFormat::detect(line), Some(LogFormat::Nginx));
}

#[test]
fn test_parse_nginx() {
    let line = r#"192.168.1.1 - - [17/Oct/2024:10:00:00 +0000] "GET /api/users HTTP/1.1" 200 1234"#;
    let entry = parse_nginx(line).unwrap();

    assert_eq!(entry.timestamp, "2024-10-17 10:00:00");
    assert_eq!(entry.level, LogLevel::Info);

    let ext = entry.extended.as_ref().unwrap();
    assert_eq!(ext.ip_adresses, vec!["192.168.1.1"]);
    assert_eq!(ext.http_method, Some("GET".to_string()));
    assert_eq!(ext.url_path, Some("/api/users".to_string()));
    assert_eq!(ext.status_code, Some(200));
}

#[test]
fn test_parse_nginx_error() {
    let line = r#"192.168.1.1 - - [17/Oct/2024:10:00:00 +0000] "GET /api/users HTTP/1.1" 500 0"#;
    let entry = parse_nginx(line).unwrap();

    assert_eq!(entry.level, LogLevel::Error); // 500 = Error
}

#[test]
fn test_parse_auto() {
    // Standard format
    let line1 = "[2024-10-17 10:00:00] ERROR Test";
    let entry1 = parse_auto(line1).unwrap();
    assert_eq!(entry1.level, LogLevel::Error);

    // Nginx format
    let line2 = r#"10.0.0.1 - - [17/Oct/2024:10:00:00 +0000] "POST /api HTTP/1.1" 201 100"#;
    let entry2 = parse_auto(line2).unwrap();
    assert_eq!(entry2.level, LogLevel::Info);
}

#[test]
fn test_normalize_timestamp() {
    let ts = "17/Oct/2024:10:30:45 +0000";
    let normalized = normalize_timestamp(ts);
    assert_eq!(normalized, "2024-10-17 10:30:45");
}
