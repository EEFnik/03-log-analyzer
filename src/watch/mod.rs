use crate::parser::LogEntry;
use crate::stats::Statistics;
use colored::*;
use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::Duration;

pub fn watch_file(filename: &str) -> Result<(), String> {
    println!("{} Watching file: {}", "👁️ ".cyan().bold(), filename.bold());
    println!("{} Press Ctrl+C to stop\n", "ℹ️ ".cyan());

    let mut logs = read_all_logs(filename)?;
    print_live_stats(&logs);

    let mut last_position = get_file_size(filename)?;
    let (tx, rx) = channel();
    let mut watcher: RecommendedWatcher =
        Watcher::new(tx, Config::default()).map_err(|e| format!("Watcher error: {}", e))?;

    watcher
        .watch(Path::new(filename), RecursiveMode::NonRecursive)
        .map_err(|e| format!("Failed to watch file: {}", e))?;

    println!("{}", "Monitoring started...\n".green());

    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(_) => match read_new_logs(filename, &mut last_position) {
                Ok(new_logs) => {
                    if !new_logs.is_empty() {
                        println!("{} new log(s) detected", new_logs.len().to_string().bold());

                        logs.extend(new_logs);
                        clear_screen();
                        print_live_stats(&logs);
                    }
                }
                Err(e) => eprintln!("{} {}", "Error reading new logs:".red(), e),
            },
            Err(_) => {}
        }
    }
}

fn read_all_logs(filename: &str) -> Result<Vec<LogEntry>, String> {
    let file = File::open(filename).map_err(|e| format!("Failed to open file: {}", e))?;
    let reader = BufReader::new(file);
    let mut logs = Vec::new();

    for line in reader.lines() {
        if let Ok(line_str) = line {
            if let Some(entry) = LogEntry::parse(&line_str) {
                logs.push(entry);
            }
        }
    }

    Ok(logs)
}

fn read_new_logs(filename: &str, last_position: &mut u64) -> Result<Vec<LogEntry>, String> {
    let mut file = File::open(filename).map_err(|e| format!("Failed to open file: {}", e))?;

    file.seek(SeekFrom::Start(*last_position))
        .map_err(|e| format!("Seek error: {}", e))?;

    let reader = BufReader::new(file);
    let mut new_logs = Vec::new();
    let mut new_position = *last_position;

    for line in reader.lines() {
        if let Ok(line_str) = line {
            new_position += line_str.len() as u64 + 1; // +1 для newline

            if let Some(entry) = LogEntry::parse(&line_str) {
                new_logs.push(entry);
            }
        }
    }

    *last_position = new_position;
    Ok(new_logs)
}

fn get_file_size(filename: &str) -> Result<u64, String> {
    let metadata =
        std::fs::metadata(filename).map_err(|e| format!("Failed to get file size: {}", e))?;
    Ok(metadata.len())
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

fn print_live_stats(logs: &[LogEntry]) {
    let stats = Statistics::from_logs(logs);

    println!(
        "{}",
        "═══════════════════════════════════════".cyan().bold()
    );
    println!(
        "{}        {}",
        "LIVE STATISTICS".cyan().bold(),
        chrono::Local::now().format("%H:%M:%S").to_string().dimmed()
    );
    println!(
        "{}",
        "═══════════════════════════════════════".cyan().bold()
    );

    stats.print();

    println!(
        "{}",
        "═══════════════════════════════════════".cyan().bold()
    );
    println!(
        "Total logs: {} | Watching for changes...",
        logs.len().to_string().bold()
    );
    println!(
        "{}",
        "═══════════════════════════════════════".cyan().bold()
    );
}
