use std::sync::atomic::{AtomicU8, Ordering};
use sysinfo::{ProcessesToUpdate, System};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureLevel {
    Normal = 0,
    High = 1,
    Critical = 2,
}

pub struct MemoryPressureMonitor {
    system: std::sync::Mutex<System>,
    pid: sysinfo::Pid,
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

        let mut system = System::new();
        system.refresh_all();
        let pid = sysinfo::Pid::from(std::process::id() as usize);

        Self {
            system: std::sync::Mutex::new(system),
            pid,
            high_watermark_mb: high,
            critical_watermark_mb: critical,
            current_level: AtomicU8::new(PressureLevel::Normal as u8),
        }
    }

    pub fn get_rss_mb(&self) -> u64 {
        if let Ok(mut sys) = self.system.lock() {
            sys.refresh_processes(ProcessesToUpdate::Some(&[self.pid]), true);
            if let Some(process) = sys.process(self.pid) {
                return process.memory() / 1024 / 1024;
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
