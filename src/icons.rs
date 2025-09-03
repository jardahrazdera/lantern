// src/icons.rs - Nerd Font icons for consistent UI
// This module provides Nerd Font icons for better terminal compatibility
#![allow(dead_code)] // Icons are for future UI enhancements

// Network and connectivity icons
pub const WIFI: &str = "\u{f1eb}"; // nf-fa-wifi
pub const WIFI_LOCK: &str = "\u{f023}"; // nf-fa-lock
pub const WIFI_OPEN: &str = "\u{f09c}"; // nf-fa-unlock
pub const ETHERNET: &str = "\u{f0e8}"; // nf-fa-sitemap
pub const CONNECTED: &str = "\u{f00c}"; // nf-fa-check
pub const DISCONNECTED: &str = "\u{f00d}"; // nf-fa-times
pub const SELECTED: &str = "\u{f054}"; // nf-fa-chevron_right

// Signal strength bars (using block characters)
pub const SIGNAL_0: &str = "▁▁▁▁"; // Very weak
pub const SIGNAL_1: &str = "▂▁▁▁"; // Poor
pub const SIGNAL_2: &str = "▂▃▁▁"; // Fair
pub const SIGNAL_3: &str = "▂▃▄▁"; // Good
pub const SIGNAL_4: &str = "▂▃▄▅"; // Excellent

// Status and action icons
pub const SCANNING: &str = "\u{f002}"; // nf-fa-search
pub const REFRESH: &str = "\u{f021}"; // nf-fa-refresh
pub const SETTINGS: &str = "\u{f013}"; // nf-fa-cog
pub const UP_ARROW: &str = "\u{f062}"; // nf-fa-arrow_up
pub const DOWN_ARROW: &str = "\u{f063}"; // nf-fa-arrow_down
pub const WARNING: &str = "\u{f071}"; // nf-fa-exclamation_triangle
pub const ERROR: &str = "\u{f057}"; // nf-fa-times_circle
pub const SUCCESS: &str = "\u{f058}"; // nf-fa-check_circle
pub const INFO: &str = "\u{f05a}"; // nf-fa-info_circle
pub const HISTORY: &str = "\u{f1da}"; // nf-fa-history
pub const AUTO_CONNECT: &str = "\u{f021}"; // nf-fa-refresh
pub const HOTSPOT: &str = "\u{f0c2}"; // nf-fa-cloud

// Interface state icons
pub const UP: &str = "\u{f0aa}"; // nf-fa-arrow_circle_up
pub const DOWN: &str = "\u{f0ab}"; // nf-fa-arrow_circle_down
pub const UNKNOWN: &str = "\u{f059}"; // nf-fa-question_circle
pub const VIRTUAL: &str = "\u{f0c2}"; // nf-fa-cloud

// Traffic direction icons
pub const RX: &str = "\u{f019}"; // nf-fa-download
pub const TX: &str = "\u{f093}"; // nf-fa-upload

// Application branding
pub const LANTERN: &str = "🏮"; // Unicode lantern
pub const NETWORK: &str = "\u{f0e8}"; // nf-fa-sitemap

// Security type icons
pub const SECURITY_OPEN: &str = "\u{f09c}"; // nf-fa-unlock
pub const SECURITY_WEP: &str = "\u{f023}"; // nf-fa-lock (weak)
pub const SECURITY_WPA: &str = "\u{f132}"; // nf-fa-shield
pub const SECURITY_WPA2: &str = "\u{f132}"; // nf-fa-shield
pub const SECURITY_WPA3: &str = "\u{f132}"; // nf-fa-shield (strongest)
pub const SECURITY_ENTERPRISE: &str = "\u{f1ad}"; // nf-fa-building
