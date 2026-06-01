use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureLevel {
    Normal = 0,
    High = 1,
    Critical = 2,
}

pub struct MemoryPressureMonitor {
    high_watermark_mb: u64,
    critical_watermark_mb: u64,
    current_level: AtomicU8,
}

impl MemoryPressureMonitor {
    pub fn new() -> Self {
        let high = std::env::var("MEMORY_HIGH_WATERMARK_MB")
            .unwrap_or_else(|_| "512".to_string())
            .parse()
            .unwrap_or(512);

        let critical = std::env::var("MEMORY_CRITICAL_WATERMARK_MB")
            .unwrap_or_else(|_| "768".to_string())
            .parse()
            .unwrap_or(768);

        Self {
            high_watermark_mb: high,
            critical_watermark_mb: critical,
            current_level: AtomicU8::new(PressureLevel::Normal as u8),
        }
    }

    /// Read RSS from `/proc/self/statm` — zero allocation, ~1μs.
    /// Falls back to 0 if the file is unavailable (non-Linux).
    pub fn get_rss_mb(&self) -> u64 {
        // /proc/self/statm fields: size resident shared text lib data dt
        // We want field index 1 (resident) in pages.
        let page_size = 4096u64;
        if let Ok(contents) = std::fs::read_to_string("/proc/self/statm") {
            if let Some(rss_pages) = contents.split_whitespace().nth(1) {
                return rss_pages.parse::<u64>().unwrap_or(0) * page_size / 1024 / 1024;
            }
        }
        0
    }

    pub fn update(&self) -> PressureLevel {
        let rss_mb = self.get_rss_mb();
        let level = if rss_mb >= self.critical_watermark_mb {
            PressureLevel::Critical
        } else if rss_mb >= self.high_watermark_mb {
            PressureLevel::High
        } else {
            PressureLevel::Normal
        };

        self.current_level.store(level as u8, Ordering::Relaxed);
        level
    }

    pub fn current_level(&self) -> PressureLevel {
        match self.current_level.load(Ordering::Relaxed) {
            1 => PressureLevel::High,
            2 => PressureLevel::Critical,
            _ => PressureLevel::Normal,
        }
    }

    pub fn should_shed_load(&self) -> bool {
        let level = self.current_level();
        level == PressureLevel::High || level == PressureLevel::Critical
    }

    pub fn should_flush_cache(&self) -> bool {
        self.current_level() == PressureLevel::Critical
    }
}

impl Default for MemoryPressureMonitor {
    fn default() -> Self {
        Self::new()
    }
}
