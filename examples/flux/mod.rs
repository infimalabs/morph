//! Sibling trials and their shared models.
pub(crate) mod allowance;
pub(crate) mod always;
pub(crate) mod capture;
pub(crate) mod change_grid;
pub(crate) mod clearing;
pub(crate) mod clock;
pub(crate) mod correct_backlog;
pub(crate) mod daily;
pub(crate) mod demo;
pub(crate) mod depth;
pub(crate) mod exchange;
pub(crate) mod executor_time;
pub(crate) mod facts;
pub(crate) mod forget;
pub(crate) mod generated;
pub(crate) mod hash_cap;
pub(crate) mod hint;
pub(crate) mod history;
pub(crate) mod hold;
pub(crate) mod innovation;
pub(crate) mod jitter;
pub(crate) mod kept;
pub(crate) mod knobs;
pub(crate) mod live;
pub(crate) mod live_facts;
pub(crate) mod live_limits;
pub(crate) mod live_rule;
pub(crate) mod look_when;
pub(crate) mod lookback;
pub(crate) mod lull;
pub(crate) mod measured;
pub(crate) mod memory;
pub(crate) mod nested;
pub(crate) mod once;
pub(crate) mod oracle;
pub(crate) mod order_utility;
pub(crate) mod paced;
pub(crate) mod parts;
pub(crate) mod plans;
pub(crate) mod prices;
pub(crate) mod ranking;
pub(crate) mod recording;
pub(crate) mod regrouping;
pub(crate) mod replay;
pub(crate) mod reserves;
pub(crate) mod resize;
#[cfg(test)]
mod restart_order;
pub(crate) mod restarted;
pub(crate) mod return_host;
pub(crate) mod saturated;
pub(crate) mod sensors;
pub(crate) mod sessions;
pub(crate) mod set_once;
pub(crate) mod shadow_starts;
pub(crate) mod shapes;
pub(crate) mod shared;
pub(crate) mod shifts;
pub(crate) mod sizes;
pub(crate) mod soaked;
pub(crate) mod spacing;
pub(crate) mod squared;
mod squared_report;
pub(crate) mod start_drift;
pub(crate) mod stations;
pub(crate) mod surprise;
pub(crate) mod surrogate;
pub(crate) mod thread_host;
pub(crate) mod throttle;
pub(crate) mod tick_time;
pub(crate) mod unattended;

/// POSIX process CPU in microseconds on hosts with CLOCKS_PER_SEC = 1,000,000.
#[cfg(all(
    target_pointer_width = "64",
    any(target_os = "macos", target_os = "linux")
))]
fn cpu_us() -> Option<u64> {
    unsafe extern "C" {
        fn clock() -> std::ffi::c_long;
    }
    // SAFETY: no arguments or caller-owned pointers.
    u64::try_from(unsafe { clock() }).ok()
}

#[cfg(not(all(
    target_pointer_width = "64",
    any(target_os = "macos", target_os = "linux")
)))]
fn cpu_us() -> Option<u64> {
    None
}
