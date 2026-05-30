use std::env;

#[derive(Clone, Debug)]
pub struct LocalCacheConfig {
    pub max_capacity: u64,
    pub time_to_live_secs: u64,
    pub time_to_idle_secs: u64,
}

impl LocalCacheConfig {
    pub fn from_env() -> Self {
        let max_capacity = env::var("LOCAL_CACHE_MAX_CAPACITY")
            .unwrap_or_else(|_| "50000".to_string())
            .parse()
            .unwrap_or(50000);

        let time_to_live_secs = env::var("LOCAL_CACHE_TTL_SECS")
            .unwrap_or_else(|_| "30".to_string())
            .parse()
            .unwrap_or(30);

        let time_to_idle_secs = env::var("LOCAL_CACHE_IDLE_SECS")
            .unwrap_or_else(|_| "10".to_string())
            .parse()
            .unwrap_or(10);

        Self {
            max_capacity,
            time_to_live_secs,
            time_to_idle_secs,
        }
    }
}
