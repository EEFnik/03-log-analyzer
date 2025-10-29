use crate::parser::LogEntry;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};
use std::thread;

pub fn read_logs_parallel(filename: &str, num_threads: usize) -> Result<Vec<LogEntry>, String> {
    let file = File::open(filename).map_err(|e| format!("Failed to open file: {}", e))?;
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader.lines().filter_map(Result::ok).collect();

    let total_lines = lines.len();
    if total_lines == 0 {
        return Ok(Vec::new());
    }

    let chunk_size = (total_lines + num_threads - 1) / num_threads;

    let results = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];

    for thread_id in 0..num_threads {
        let start = thread_id * chunk_size;
        let end = ((thread_id + 1) * chunk_size).min(total_lines);

        if start >= total_lines {
            break;
        }

        let lines_chunk: Vec<String> = lines[start..end].to_vec();
        let results_clone = Arc::clone(&results);

        let handle = thread::spawn(move || {
            let mut local_logs = Vec::new();

            for line in lines_chunk {
                if let Some(entry) = LogEntry::parse(&line) {
                    local_logs.push(entry);
                }
            }

            let mut results = results_clone.lock().unwrap();
            results.extend(local_logs);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let logs = Arc::try_unwrap(results).unwrap().into_inner().unwrap();

    Ok(logs)
}

pub fn benchmark_parsing(filename: &str, num_threads: usize) -> Result<(), String> {
    use std::time::Instant;

    println!("\nBenchmarking parallel parsing...\n");

    let start = Instant::now();
    let logs_single = read_logs_single_thread(filename)?;
    let single_duration = start.elapsed();

    println!(
        "Single-threaded: {} logs in {:.3}s",
        logs_single.len(),
        single_duration.as_secs_f64()
    );

    let start = Instant::now();
    let logs_parallel = read_logs_parallel(filename, num_threads)?;
    let parallel_duration = start.elapsed();

    println!(
        "Multi-threaded ({}): {} logs in {:.3}s",
        num_threads,
        logs_parallel.len(),
        parallel_duration.as_secs_f64()
    );

    let speedup = single_duration.as_secs_f64() / parallel_duration.as_secs_f64();
    println!("\n⚡ Speedup: {:.2}x faster!\n", speedup);

    Ok(())
}

fn read_logs_single_thread(filename: &str) -> Result<Vec<LogEntry>, String> {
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
