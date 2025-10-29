# Rust Log Analyzer

A powerful, production-ready CLI tool for analyzing log files with advanced features including multi-threaded processing, real-time monitoring, and beautiful HTML reports.

## Features

### Core Functionality
-  **Multi-format parsing** - Supports Standard, Nginx, and Apache log formats with auto-detection
-  **Advanced statistics** - Log level distribution, percentages, top messages, hourly breakdown
-  **Smart filtering** - Filter by log level and date range
-  **CSV export** - Export filtered results with proper field escaping
-  **Colored output** - Beautiful terminal output with color-coded log levels

### Advanced Features
-  **Regex extraction** - Automatically extracts IP addresses, HTTP methods, URLs, and status codes
-  **HTML reports** - Generate interactive reports with Chart.js visualizations
-  **Watch mode** - Real-time file monitoring with live statistics updates
-  **Multi-threaded processing** - Parallel log parsing with 2.22x speedup on 8 cores
-  **Benchmark mode** - Compare single-threaded vs multi-threaded performance

##  Quick Start

### Installation
```bash
# Clone the repository
git clone https://github.com/EEFnik/03-log-analyzer.git
cd rust-log-analyzer

# Build the project
cargo build --release

# Run
cargo run --release -- sample_logs/test.log
```

### Basic Usage
```bash
# Analyze a log file
cargo run -- sample_logs/test.log

# Filter by log level
cargo run -- sample_logs/test.log --level ERROR

# Filter by date range
cargo run -- sample_logs/test.log --date-from "2024-10-17 10:00:00" --date-to "2024-10-17 12:00:00"

# Export to CSV
cargo run -- sample_logs/test.log --export results.csv

# Generate HTML report
cargo run -- sample_logs/test.log --report report.html
```

##  Usage Examples

### Standard Log Analysis
```bash
cargo run -- /var/log/app.log
```

**Output:**
```
═══ LOG STATISTICS ═══
Total logs: 12
───────────────────────
ERROR :   5 ( 41.7%)
WARN  :   3 ( 25.0%)
INFO  :   4 ( 33.3%)
DEBUG :   0 (  0.0%)

═══ TOP 5 MESSAGES ═══
1. Connection refused (2x)
2. Server started on port 8080 (1x)

═══ HOURLY DISTRIBUTION ═══
10:00 ████████████████ 12 (logs)
```

### Nginx Access Log Analysis
```bash
cargo run -- /var/log/nginx/access.log
```

Automatically detects format and extracts:
- IP addresses
- HTTP methods (GET, POST, DELETE, etc.)
- URLs and paths
- Status codes (200, 404, 500, etc.)

### Combined Filtering
```bash
cargo run -- app.log \
    --level ERROR \
    --date-from "2024-10-17 10:00:00" \
    --date-to "2024-10-17 12:00:00" \
    --export errors.csv \
    --report error_report.html
```

### Real-time Monitoring
```bash
# Watch a log file for changes
cargo run -- /var/log/app.log --watch

# Statistics update automatically when new logs are written
# Press Ctrl+C to stop
```

### Multi-threaded Processing
```bash
# Benchmark performance
cargo run --release -- large_file.log --benchmark

# Use parallel processing (auto-detect CPU cores)
cargo run --release -- large_file.log --parallel

# Specify number of threads
cargo run --release -- large_file.log --parallel --threads 8
```

##  Command Line Options

| Option | Description | Example |
|--------|-------------|---------|
| `--level LEVEL` | Filter by log level (ERROR, WARN, INFO, DEBUG) | `--level ERROR` |
| `--date-from DATE` | Filter logs from this date | `--date-from "2024-10-17 10:00:00"` |
| `--date-to DATE` | Filter logs until this date | `--date-to "2024-10-17 12:00:00"` |
| `--export FILE` | Export results to CSV | `--export results.csv` |
| `--report FILE` | Generate HTML report | `--report report.html` |
| `--watch` | Monitor file for changes in real-time | `--watch` |
| `--parallel` | Use multi-threaded processing | `--parallel` |
| `--threads N` | Number of threads (default: CPU cores) | `--threads 8` |
| `--benchmark` | Compare single vs multi-threaded performance | `--benchmark` |

##  Supported Log Formats

### Standard Format
```
[2024-10-17 10:00:00] ERROR Connection refused
[2024-10-17 10:01:00] INFO Server started on port 8080
[2024-10-17 10:02:00] WARN High memory usage: 85%
```

### Nginx Access Log
```
192.168.1.100 - - [17/Oct/2024:10:00:00 +0000] "GET /api/users HTTP/1.1" 200 1234
10.0.0.50 - - [17/Oct/2024:10:03:00 +0000] "POST /api/data HTTP/1.1" 201 567
```

### Apache Access Log
```
192.168.1.1 - - [17/Oct/2024:10:00:00 +0000] "GET /index.html HTTP/1.1" 200 1234 "referer" "user-agent"
```

**Format auto-detection:** The analyzer automatically detects the log format!

##  HTML Reports

Generate beautiful, interactive HTML reports with Chart.js visualizations:
```bash
cargo run -- sample_logs/nginx_access.log --report report.html
```

**Features:**
- Summary cards (Total logs, Errors, Warnings, Info)
- Log levels distribution (Donut chart)
- Hourly distribution (Bar chart)
- HTTP status codes breakdown (Horizontal bar chart)
- Responsive design
- Professional gradient styling

##  Performance

Tested on 10,000 logs:

| Mode | Time | Speedup |
|------|------|---------|
| Single-threaded | 0.017s | 1.0x |
| Multi-threaded (8 cores) | 0.008s | **2.22x** |

**Recommendation:** Use `--parallel` for files with 1000+ logs.

##  Architecture
```
src/
├── lib.rs              # Public API
├── main.rs             # CLI application
├── parser/             # Log parsing
│   ├── mod.rs
│   ├── log_entry.rs    # LogEntry and LogLevel types
│   ├── regex_parser.rs # Regex extraction (IP, HTTP, etc.)
│   └── formats.rs      # Format detection and parsing
├── stats/              # Statistics calculation
│   └── mod.rs          # HashMap-based counting and analysis
├── filter/             # Log filtering
│   └── mod.rs          # Iterator-based filtering
├── export/             # CSV export
│   └── mod.rs          # CSV generation with escaping
├── report/             # HTML report generation
│   └── mod.rs          # Chart.js integration
├── watch/              # Real-time monitoring
│   └── mod.rs          # File watching with notify crate
└── parallel/           # Multi-threaded processing
    └── mod.rs          # Arc + Mutex based parallelism
```

## 🛠️ Technical Stack

**Language:** Rust 2021 Edition

**Dependencies:**
- `colored` (2.1) - Terminal colors
- `regex` (1.10) - Pattern matching and extraction
- `lazy_static` (1.4) - Compile-time regex optimization
- `notify` (6.1) - File system watching
- `chrono` (0.4) - Timestamp formatting
- `num_cpus` (1.16) - CPU core detection

**Rust Concepts Applied:**
- HashMap for statistics and counting
- Iterator chains (map, filter, collect, filter_map)
- Closures for filtering predicates
- Multi-threading (Arc, Mutex, thread::spawn)
- File system watching (notify crate)
- Regex with lazy_static
- Module organization
- Error handling (Result, ?)
- Traits (Debug, Display, Clone, Copy, Hash)

##  Testing
```bash
# Run all tests
cargo test

# Run only integration tests
cargo test --test integration_tests

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_parse_nginx
```

**Test Coverage:**
- 14+ integration tests
- Unit tests in all modules
- Comprehensive edge case coverage

##  Project Statistics

- **Lines of code:** ~1,500+
- **Modules:** 7
- **Functions:** 40+
- **Structs/Enums:** 5
- **Tests:** 14+ integration + unit tests
- **Dependencies:** 6

##  Use Cases

- **Production log analysis** - Analyze application logs in real-time or batch
- **System monitoring** - Watch logs for errors and anomalies
- **Performance debugging** - Identify bottlenecks and slow requests
- **Security auditing** - Track failed login attempts and suspicious activity
- **Web server analysis** - Analyze Nginx/Apache access logs
- **DevOps automation** - Integrate into monitoring pipelines

##  Future Enhancements

Possible improvements:
- [ ] Support for more log formats (syslog, custom formats)
- [ ] Elasticsearch integration
- [ ] Grafana dashboard export
- [ ] Machine learning anomaly detection
- [ ] Distributed processing across multiple machines
- [ ] Web UI with WebAssembly frontend
- [ ] Email/Slack notifications for alerts
- [ ] Log compression and archiving

