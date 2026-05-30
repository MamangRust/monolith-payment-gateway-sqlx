use tracing::info;
use std::os::raw::{c_long, c_int};

unsafe extern "C" {
    // FFI declaration for the globally linked mimalloc allocator.
    // This is extremely robust and avoids depending on third-party sys packages.
    pub fn mi_option_set(option: c_int, value: c_long);
    pub fn mi_collect(force: bool);
}

// Option index from mimalloc C header enum:
// mi_option_purge_delay = 15
const MI_OPTION_PURGE_DELAY: c_int = 15;
// mi_option_purge_decommits = 5
const MI_OPTION_PURGE_DECOMMITS: c_int = 5;

pub fn configure_allocator() {
    unsafe {
        // Set purge delay to 1000ms to return unused physical pages aggressively to the OS.
        mi_option_set(MI_OPTION_PURGE_DELAY, 1000);
        // Force purge to decommit memory (reduces RSS).
        mi_option_set(MI_OPTION_PURGE_DECOMMITS, 1);
        info!("⚙️ mimalloc configured via FFI: purge_delay = 1000ms, purge_decommits = 1");
    }
}

pub fn collect_memory() {
    unsafe {
        // Force immediate full collection and release of all memory back to the OS.
        mi_collect(true);
        info!("🧹 Forced mimalloc memory collection and purging via FFI");
    }
}
