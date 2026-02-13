#[cfg(any(windows, target_os = "linux"))]
mod icon;
pub mod tray;

pub use tray::{TrayEvent, TrayItem, TrayMenuItem, TrayToggleType};

#[cfg(target_os = "linux")]
pub use tray::pump_events;
