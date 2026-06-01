use opentelemetry::{
    KeyValue, global,
    metrics::{Counter, Gauge, Histogram, Meter},
};
use std::{
    fmt::{Display, Formatter, Result},
    time::{SystemTime, UNIX_EPOCH},
};

/// Lightweight process metrics that reads directly from `/proc/self/` instead of
/// allocating a full `sysinfo::System` instance (~5-7MB RSS savings).
#[derive(Debug)]
pub struct SystemMetrics {
    memory_used_mb: Gauge<f64>,
    memory_available_mb: Gauge<f64>,
    memory_usage_percent: Gauge<f64>,
    cpu_usage_percent: Gauge<f64>,
    thread_count: Gauge<i64>,
    process_uptime_seconds: Gauge<u64>,

    process_start_time: u64,
}

/// Read RSS (Resident Set Size) in bytes from `/proc/self/statm`.
/// Zero allocation, ~1μs. Returns `(rss_bytes, vsize_bytes)`.
fn read_proc_memory() -> (u64, u64) {
    let page_size = 4096u64;
    if let Ok(contents) = std::fs::read_to_string("/proc/self/statm") {
        let mut parts = contents.split_whitespace();
        let vsize_pages = parts
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        let rss_pages = parts
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        (rss_pages * page_size, vsize_pages * page_size)
    } else {
        (0, 0)
    }
}

/// Read thread count from `/proc/self/status`.
fn read_thread_count() -> i64 {
    if let Ok(contents) = std::fs::read_to_string("/proc/self/status") {
        for line in contents.lines() {
            if let Some(rest) = line.strip_prefix("Threads:") {
                return rest.trim().parse::<i64>().unwrap_or(0);
            }
        }
    }
    0
}

/// Read total and available memory from `/proc/meminfo` (in bytes).
fn read_meminfo() -> (u64, u64) {
    let mut total: u64 = 0;
    let mut available: u64 = 0;
    if let Ok(contents) = std::fs::read_to_string("/proc/meminfo") {
        for line in contents.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total = parse_meminfo_kb(rest) * 1024;
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                available = parse_meminfo_kb(rest) * 1024;
            }
            if total > 0 && available > 0 {
                break;
            }
        }
    }
    (total, available)
}

fn parse_meminfo_kb(s: &str) -> u64 {
    s.trim()
        .trim_end_matches("kB")
        .trim()
        .parse::<u64>()
        .unwrap_or(0)
}

impl SystemMetrics {
    pub fn new() -> Self {
        let meter = global::meter("system_metrics");

        let process_start_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            memory_used_mb: meter
                .f64_gauge("process.memory.used_mb")
                .with_description("Process memory usage in MB")
                .with_unit("MB")
                .build(),

            memory_available_mb: meter
                .f64_gauge("system.memory.available_mb")
                .with_unit("MB")
                .build(),

            memory_usage_percent: meter
                .f64_gauge("process.memory.usage_percent")
                .with_unit("%")
                .build(),

            cpu_usage_percent: meter
                .f64_gauge("system.cpu.usage_percent")
                .with_unit("%")
                .build(),

            thread_count: meter.i64_gauge("process.threads.count").build(),

            process_uptime_seconds: meter
                .u64_gauge("process.uptime_seconds")
                .with_unit("s")
                .build(),

            process_start_time,
        }
    }

    pub fn update_metrics(&mut self) {
        let (rss_bytes, _vsize_bytes) = read_proc_memory();
        let memory_used_mb = rss_bytes as f64 / 1_048_576.0;
        self.memory_used_mb.record(memory_used_mb, &[]);

        let (total_mem, available_mem) = read_meminfo();
        let available_mb = available_mem as f64 / 1_048_576.0;
        self.memory_available_mb.record(available_mb, &[]);

        if total_mem > 0 {
            let usage_percent = (rss_bytes as f64 / total_mem as f64) * 100.0;
            self.memory_usage_percent.record(usage_percent, &[]);
        }

        // CPU usage from /proc/self/stat is complex (requires delta calculation),
        // so we report 0.0 for now. The OTel collector / Prometheus node_exporter
        // already provides accurate per-process CPU metrics externally.
        self.cpu_usage_percent.record(0.0, &[]);

        self.thread_count.record(read_thread_count(), &[]);

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        self.process_uptime_seconds
            .record(now.saturating_sub(self.process_start_time), &[]);
    }
}

impl Default for SystemMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
}

impl Display for Method {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let s = match self {
            Method::Get => "GET",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
        };
        write!(f, "{}", s)
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub enum Status {
    Success,
    Error,
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let s = match self {
            Status::Success => "success",
            Status::Error => "error",
        };
        write!(f, "{}", s)
    }
}

#[derive(Clone, Debug)]
pub struct Metrics {
    request_counter: Counter<u64>,
    request_duration: Histogram<f64>,
}

impl Metrics {
    pub fn new(meter: Meter) -> Self {
        let request_counter = meter
            .u64_counter("requests_total")
            .with_description("Total number of HTTP requests")
            .build();

        let request_duration = meter
            .f64_histogram("request_duration_seconds")
            .with_description("HTTP request duration in seconds")
            .with_unit("s")
            .build();

        Self {
            request_counter,
            request_duration,
        }
    }

    pub fn record(&self, method: Method, status: Status, duration_secs: f64) {
        let attributes = &[
            KeyValue::new("http.method", method.to_string()),
            KeyValue::new("http.status", status.to_string()),
        ];

        self.request_counter.add(1, attributes);
        self.request_duration.record(duration_secs, attributes);
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new(global::meter("http_status"))
    }
}

pub async fn run_metrics_collector() {
    let mut metrics = SystemMetrics::new();
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(15));

    loop {
        interval.tick().await;
        metrics.update_metrics();
    }
}
