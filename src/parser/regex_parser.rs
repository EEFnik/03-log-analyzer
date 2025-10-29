use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref IP_REGEX: Regex = Regex::new(
        r"\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\b"
    ).unwrap();

    static ref HTTP_METHOD_REGEX: Regex = Regex::new(
        r"\b(GET|POST|PUT|DELETE|PATCH|HEAD|OPTIONS)\b"
    ).unwrap();

    static ref URL_PATH_REGEX: Regex = Regex::new(
        r#"["']([A-Z]+)\s+([^\s"']+)"#
    ).unwrap();

    static ref STATUS_CODE_REGEX: Regex = Regex::new(
        r"\b([1-5][0-9]{2})\b"
    ).unwrap();
}

#[derive(Debug, Clone)]
pub struct ExtendedLogInfo {
    pub ip_adresses: Vec<String>,
    pub http_method: Option<String>,
    pub url_path: Option<String>,
    pub status_code: Option<u16>,
}

impl ExtendedLogInfo {
    pub fn extract(text: &str) -> Self {
        ExtendedLogInfo {
            ip_adresses: extract_ips(text),
            http_method: extract_http_method(text),
            url_path: extract_url_path(text),
            status_code: extract_status_code(text),
        }
    }
}

pub fn extract_ips(text: &str) -> Vec<String> {
    IP_REGEX
        .find_iter(text)
        .map(|m| m.as_str().to_string())
        .collect()
}

pub fn extract_http_method(text: &str) -> Option<String> {
    HTTP_METHOD_REGEX.find(text).map(|m| m.as_str().to_string())
}

pub fn extract_url_path(text: &str) -> Option<String> {
    URL_PATH_REGEX
        .captures(text)
        .and_then(|cap| cap.get(2))
        .map(|m| m.as_str().to_string())
}

pub fn extract_status_code(text: &str) -> Option<u16> {
    STATUS_CODE_REGEX
        .find(text)
        .and_then(|m| m.as_str().parse().ok())
}
