use crate::parser::LogEntry;

use std::fs::File;
use std::io::Write;

pub fn export_to_csv(logs: &[LogEntry], filename: &str) -> Result<(), String> {
    let mut file = File::create(filename)
        .map_err(|e| format!("Failed to create file '{}': {}", filename, e))?;

    writeln!(file, "timestamp,level,message")
        .map_err(|e| format!("Failed to write headers: {}", e))?;

    for log in logs {
        let escaped_message = escape_csv_field(&log.message);

        writeln!(
            file,
            "{},{},{}",
            log.timestamp,
            log.level.as_str(),
            escaped_message
        )
        .map_err(|e| format!("Failed to write log: {}", e))?;
    }

    Ok(())
}

fn escape_csv_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}
