use std::io::{IsTerminal, Read, Write};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// Rough approximation of what the host terminal can render.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TerminalCaps {
    pub sixel: bool,
    pub kitty: bool,
    pub truecolor: bool,
    pub width: u16,
    pub height: u16,
}

/// Probe the current tty for sixel / kitty / truecolor support and terminal
/// dimensions. On a non-tty or on error, returns an all-false, zero-sized
/// `TerminalCaps`.
pub fn probe() -> TerminalCaps {
    let mut caps = TerminalCaps::default();

    if let Ok((w, h)) = crossterm::terminal::size() {
        caps.width = w;
        caps.height = h;
    }

    if let Ok(color_term) = std::env::var("COLORTERM") {
        let color_term = color_term.to_ascii_lowercase();
        if color_term.contains("truecolor") || color_term.contains("24bit") {
            caps.truecolor = true;
        }
    }

    caps.kitty = detect_kitty();

    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        caps.sixel = query_da1_sixel().unwrap_or(false);
    }

    caps
}

fn detect_kitty() -> bool {
    if std::env::var_os("KITTY_WINDOW_ID").is_some() {
        return true;
    }
    match std::env::var("TERM") {
        Ok(terminal) => {
            let terminal = terminal.to_ascii_lowercase();
            terminal.contains("kitty")
                || terminal.contains("ghostty")
                || terminal.contains("wezterm")
        }
        Err(_) => false,
    }
}

fn query_da1_sixel() -> std::io::Result<bool> {
    let raw_enabled = crossterm::terminal::enable_raw_mode().is_ok();

    let mut out = std::io::stdout();
    out.write_all(b"\x1b[c")?;
    out.flush()?;

    // Read on a helper thread so the main thread can apply a timeout even if
    // the terminal never responds (e.g. redirected stdin, uncooperative tty).
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    thread::spawn(move || {
        let mut reply = Vec::with_capacity(64);
        let mut stdin = std::io::stdin();
        let mut byte = [0u8; 1];

        while stdin.read(&mut byte).map(|n| n > 0).unwrap_or(false) {
            reply.push(byte[0]);
            if byte[0] == b'c' {
                break;
            }
            if reply.len() >= 64 {
                break;
            }
        }

        let _ = tx.send(reply);
    });

    let reply_bytes = rx
        .recv_timeout(Duration::from_millis(150))
        .unwrap_or_default();

    if raw_enabled {
        let _ = crossterm::terminal::disable_raw_mode();
    }

    let reply = String::from_utf8_lossy(&reply_bytes);
    Ok(reply.contains(";4;")
        || reply.contains(";4c")
        || reply.contains("[?4;")
        || reply.contains(";4,"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_is_safe_on_non_tty() {
        let caps = probe();
        assert!(!caps.sixel);
    }

    #[test]
    fn default_caps_are_all_false() {
        let caps = TerminalCaps::default();
        assert!(!caps.sixel && !caps.kitty && !caps.truecolor);
        assert_eq!(caps.width, 0);
        assert_eq!(caps.height, 0);
    }
}
