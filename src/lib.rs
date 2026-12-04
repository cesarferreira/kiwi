pub mod config;
pub mod conflicts;
pub mod engine;
pub mod gestures;
pub mod key;
pub mod window_cycle;

pub const DEFAULT_CONFIG: &str = r#"# kiwi configuration
# Chords use `+`; accepted aliases include cmd, ctrl, alt, and esc.

[hyper]
key = "caps_lock"
tap = "escape"
modifiers = ["command", "control", "option", "shift"]

[ui]
feedback = "errors"
style = "notification"
# Hold Hyper to show every Hyper binding. Hyper+? shows it at once, even when this is false.
cheatsheet = true
cheatsheet_delay_ms = 1000

[bindings]
"hyper+t" = { app = "Ghostty" }
"hyper+s" = { app = "Slack" }
"hyper+a" = { keys = "control+a" }

# Enable these to reproduce the optional Karabiner navigation layer.
"left_option+h" = { keys = "left", enabled = false }
"left_option+j" = { keys = "down", enabled = false }
"left_option+k" = { keys = "up", enabled = false }
"left_option+l" = { keys = "right", enabled = false }

# Optional two-finger trackpad window cycling (hold Hyper while swiping).
# "hyper+swipe_right" = { window = "next" }
# "hyper+swipe_left" = { window = "previous" }
# Optional vertical gestures; requires snap and stays unassigned by default.
# "hyper+swipe_up" = { command = "snap full" }
# "hyper+swipe_down" = { command = "snap almost" }

# Optional desktop (Space) switching. Enable "Switch to Desktop N" in
# System Settings > Keyboard > Keyboard Shortcuts > Mission Control first.
# "hyper+1" = { space = 1 }
# "hyper+right" = { space = "next" }
# "hyper+left" = { space = "previous" }

# Optional double-tap of a single modifier key.
# "double+right_command" = { app = "Raycast" }

# Other supported actions:
# "hyper+b" = { url = "https://example.com" }
# "hyper+c" = { command = "open -a Calendar" }
# "hyper+y" = { sequence = [{ url = "https://www.youtube.com" }, { wait_ms = 300 }, { keys = "slash" }] }
"#;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "macos")]
pub(crate) mod reload;
