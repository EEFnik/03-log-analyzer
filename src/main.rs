use log_analyzer::{export, filter, LogEntry, LogLevel, Statistics};

use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

use colored::*;

fn read_logs(filename: &str) -> Result<Vec<LogEntry>, String> {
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

fn main() {
    println!("{}\n", "Log Analyzer".cyan().bold());

    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <filename> [OPTIONS]", args[0]);
        eprintln!("\n{}:", "Options".bold());
        eprintln!("  --level LEVEL          Filter by level (ERROR, WARN, INFO, DEBUG)");
        eprintln!("  --date-from DATE       Filter from date (YYYY-MM-DD HH:MM:SS)");
        eprintln!("  --date-to DATE         Filter to date (YYYY-MM-DD HH:MM:SS)");
        eprintln!("  --export FILENAME      Export results to CSV");
        eprintln!("\n{}:", "Examples".bold());
        eprintln!("  cargo run -- sample_logs/test.log");
        eprintln!("  cargo run -- sample_logs/test.log --level ERROR");
        eprintln!("  cargo run -- sample_logs/test.log --export results.csv");
        eprintln!("  cargo run -- sample_logs/test.log --level ERROR --export errors.csv");
        eprintln!("  --report FILENAME      Generate HTML report");
        eprintln!("  --watch                Monitor file for changes in real-time");
        eprintln!("  --parallel             Use parallel processing for large files");
        eprintln!("  --threads N            Number of threads (default: CPU cores)");
        eprintln!("  --benchmark            Compare single vs multi-threaded performance");
        return;
    }

    let filename = &args[1];

    let mut filter_level: Option<LogLevel> = None;
    let mut filter_date_from: Option<String> = None;
    let mut filter_date_to: Option<String> = None;
    let mut export_file: Option<String> = None;
    let mut report_file: Option<String> = None;
    let mut watch_mode = false;
    let mut parallel_mode = false;
    let mut num_threads = num_cpus::get();
    let mut benchmark_mode = false;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--level" => {
                if i + 1 < args.len() {
                    filter_level = LogLevel::from_str(&args[i + 1]);
                    i += 2;
                } else {
                    eprintln!("{} --level requires a value", "Error:".red().bold());
                    return;
                }
            }
            "--date-from" => {
                if i + 1 < args.len() {
                    filter_date_from = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("{} --date-from requires a value", "Error:".red().bold());
                    return;
                }
            }
            "--date-to" => {
                if i + 1 < args.len() {
                    filter_date_to = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("{} --date-to requires a value", "Error:".red().bold());
                    return;
                }
            }
            "--export" => {
                if i + 1 < args.len() {
                    export_file = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("{} --export requires a filename", "Error:".red().bold());
                    return;
                }
            }
            "--report" => {
                if i + 1 < args.len() {
                    report_file = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("{} --report requires a filename", "Error:".red().bold());
                    return;
                }
            }
            "--watch" => {
                watch_mode = true;
                i += 1;
            }
            "--parallel" => {
                parallel_mode = true;
                i += 1;
            }
            "--threads" => {
                if i + 1 < args.len() {
                    num_threads = args[i + 1].parse().unwrap_or(num_cpus::get());
                    i += 2;
                } else {
                    eprintln!("{} --threads requires a number", "Error:".red().bold());
                    return;
                }
            }
            "--benchmark" => {
                benchmark_mode = true;
                i += 1;
            }
            _ => {
                eprintln!("{} Unknown argument: {}", "Error:".red().bold(), args[i]);
                return;
            }
        }
    }

    if watch_mode {
        match log_analyzer::watch::watch_file(filename) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("{} Watch error: {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
        return;
    }

    if benchmark_mode {
        match log_analyzer::parallel::benchmark_parsing(filename, num_threads) {
            Ok(_) => return,
            Err(e) => {
                eprintln!("{} Benchmark error: {}", "Error:".red().bold(), e);
                return;
            }
        }
    }
    let mut logs = if parallel_mode {
        println!(
            "{} Using parallel processing with {} threads",
            "Parallel:".yellow(),
            num_threads.to_string().bold()
        );
        match log_analyzer::parallel::read_logs_parallel(filename, num_threads) {
            Ok(logs) => logs,
            Err(e) => {
                eprintln!("{} Error: {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
    } else {
        match read_logs(filename) {
            Ok(logs) => logs,
            Err(e) => {
                eprintln!("{} Error: {}", "Error:".red().bold(), e);
                std::process::exit(1);
            }
        }
    };

    println!(
        "{} Successfully read {} logs from {}\n",
        "Success:".green(),
        logs.len().to_string().bold(),
        filename
    );

    if let Some(level) = filter_level {
        println!("{} Filtering by level: {}", "Filter:".cyan(), level);
        logs = filter::filter_by_level(logs, level);
    }

    if let Some(ref date_from) = filter_date_from {
        println!(
            "{} Filtering from date: {}",
            "Filter:".cyan(),
            date_from.dimmed()
        );
        logs = filter::filter_by_date_from(logs, date_from);
    }

    if let Some(ref date_to) = filter_date_to {
        println!(
            "{} Filtering to date: {}",
            "Filter:".cyan(),
            date_to.dimmed()
        );
        logs = filter::filter_by_date_to(logs, date_to);
    }

    if filter_level.is_some() || filter_date_from.is_some() || filter_date_to.is_some() {
        println!(
            "{} Filtered logs: {}\n",
            "Result:".cyan(),
            logs.len().to_string().bold()
        );
    }

    let stats = Statistics::from_logs(&logs);
    stats.print();
    Statistics::print_hourly_stats(&logs);
    Statistics::print_extended_stats(&logs);

    if let Some(ref csv_file) = export_file {
        println!(
            "\n{} Exporting to CSV: {}",
            "Export:".cyan(),
            csv_file.bold()
        );
        match export::export_to_csv(&logs, csv_file) {
            Ok(_) => println!(
                "{} Successfully exported {} logs",
                "Success:".green(),
                logs.len()
            ),
            Err(e) => eprintln!("{} Export failed: {}", "Error:".red(), e),
        }
    }

    if let Some(ref html_file) = report_file {
        println!(
            "\n{} Generating HTML report: {}",
            "Report:".cyan(),
            html_file.bold()
        );
        match log_analyzer::report::generate_html_report(&logs, &stats, html_file) {
            Ok(_) => println!("{} HTML report generated successfully!", "Success:".green()),
            Err(e) => eprintln!("{} Report generation failed: {}", "Error:".red(), e),
        }
    }

    println!("\n{}", "--- Logs ---".cyan().bold());
    for log in &logs {
        println!("[{}] {} {}", log.timestamp.dimmed(), log.level, log.message);
    }
}
