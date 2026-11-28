use smithay_client_toolkit::reexports::calloop::channel::Sender;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::paths;

#[derive(Debug, Clone)]
pub enum IpcCommand {
    DrawerToggle,
    DrawerSmartToggle,
    DrawerOpen,
    DrawerClose,
    DrawerUnfocus,
    DrawerFocus,
    DrawerState(mpsc::SyncSender<&'static str>),
    SmartClose(mpsc::SyncSender<bool>),
    SmartWidthCycle(mpsc::SyncSender<bool>),
    SmartWidthAdjust(i32, mpsc::SyncSender<bool>),
    OpenTab(usize),
    TranslatePopup,
    TranslatePopupClose,
    CheatsheetToggle,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    WideToggle,
    ThemeToggle,
    ThemeDefault,
    ThemeDark,
    ThemeLight,
    VolumeUp,
    VolumeDown,
    VolumeMute,
    VolumeMicMute,
    VolumeShow,
    Toast(String),
    Quit,
}

/// Pure wire-protocol representation of a single IPC line for unit-testable parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedIpcLine {
    QueryDrawerState,
    QuerySmartClose,
    QuerySmartWidthCycle,
    QuerySmartWidthAdjust(i32),
    DrawerToggle,
    DrawerSmartToggle,
    DrawerOpen,
    DrawerClose,
    DrawerUnfocus,
    DrawerFocus,
    OpenTab(usize),
    TranslatePopup,
    TranslatePopupClose,
    CheatsheetToggle,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    WideToggle,
    ThemeToggle,
    ThemeDefault,
    ThemeDark,
    ThemeLight,
    VolumeUp,
    VolumeDown,
    VolumeMute,
    VolumeMicMute,
    VolumeShow,
    Toast(String),
    Quit,
}

pub fn parse_ipc_line(raw: &str) -> Option<ParsedIpcLine> {
    let trimmed = raw.trim();
    let cmd = trimmed.to_ascii_lowercase();
    if cmd == "drawer state" {
        return Some(ParsedIpcLine::QueryDrawerState);
    }
    if cmd == "smart-close" {
        return Some(ParsedIpcLine::QuerySmartClose);
    }
    if cmd == "smart-width-cycle" {
        return Some(ParsedIpcLine::QuerySmartWidthCycle);
    }
    if let Some(rest) = cmd.strip_prefix("smart-width-adjust ") {
        let delta = rest.trim().parse::<i32>().unwrap_or(0);
        return Some(ParsedIpcLine::QuerySmartWidthAdjust(delta));
    }
    match cmd.as_str() {
        "drawer toggle" | "toggle" => Some(ParsedIpcLine::DrawerToggle),
        "drawer smart-toggle" | "smart-toggle" => Some(ParsedIpcLine::DrawerSmartToggle),
        "drawer open" | "open" => Some(ParsedIpcLine::DrawerOpen),
        "drawer close" | "close" => Some(ParsedIpcLine::DrawerClose),
        "drawer unfocus" | "unfocus" => Some(ParsedIpcLine::DrawerUnfocus),
        "drawer focus" | "focus" => Some(ParsedIpcLine::DrawerFocus),
        "tab ai" | "opentab ai" => Some(ParsedIpcLine::OpenTab(0)),
        "tab translate" | "opentab translate" => Some(ParsedIpcLine::OpenTab(1)),
        "tab apps" | "opentab apps" => Some(ParsedIpcLine::OpenTab(2)),
        "tab term" | "tab terminal" | "opentab term" | "opentab terminal" => {
            Some(ParsedIpcLine::OpenTab(3))
        }
        "translate popup" | "translate cursor" => Some(ParsedIpcLine::TranslatePopup),
        "translate popup-close" => Some(ParsedIpcLine::TranslatePopupClose),
        "cheatsheet toggle" | "cheatsheet" => Some(ParsedIpcLine::CheatsheetToggle),
        "zoom in" | "zoomin" => Some(ParsedIpcLine::ZoomIn),
        "zoom out" | "zoomout" => Some(ParsedIpcLine::ZoomOut),
        "zoom reset" | "zoomreset" => Some(ParsedIpcLine::ZoomReset),
        "wide toggle" | "toggle wide" => Some(ParsedIpcLine::WideToggle),
        "theme toggle" => Some(ParsedIpcLine::ThemeToggle),
        "theme default" => Some(ParsedIpcLine::ThemeDefault),
        "theme dark" => Some(ParsedIpcLine::ThemeDark),
        "theme light" => Some(ParsedIpcLine::ThemeLight),
        "volume up" | "vol up" => Some(ParsedIpcLine::VolumeUp),
        "volume down" | "vol down" => Some(ParsedIpcLine::VolumeDown),
        "volume mute" | "vol mute" => Some(ParsedIpcLine::VolumeMute),
        "volume mic-mute" | "vol mic-mute" | "volume micmute" => {
            Some(ParsedIpcLine::VolumeMicMute)
        }
        "volume show" | "osd volume" => Some(ParsedIpcLine::VolumeShow),
        "osd copy" | "copy toast" => Some(ParsedIpcLine::Toast("Copied!".to_string())),
        "quit" => Some(ParsedIpcLine::Quit),
        _ if cmd.starts_with("toast ") => {
            let raw_msg = trimmed.get(6..).unwrap_or("Copied!").trim();
            Some(ParsedIpcLine::Toast(raw_msg.to_string()))
        }
        _ => None,
    }
}

pub fn socket_path() -> PathBuf {
    paths::runtime_dir().join("rice-shell.sock")
}

fn query_ipc<T, F>(tx: &Sender<IpcCommand>, build: F) -> Option<T>
where
    F: FnOnce(mpsc::SyncSender<T>) -> IpcCommand,
{
    let (rtx, rrx) = mpsc::sync_channel(1);
    tx.send(build(rtx)).ok()?;
    rrx.recv_timeout(std::time::Duration::from_secs(2)).ok()
}

pub fn is_daemon_running() -> bool {
    UnixStream::connect(socket_path()).is_ok()
}

pub fn spawn_ipc_server(tx: Sender<IpcCommand>) -> Result<(), String> {
    let sock = socket_path();
    if sock.exists() {
        if UnixStream::connect(&sock).is_ok() {
            return Err(format!("rice-shell is already running ({})", sock.display()));
        }
        let _ = fs::remove_file(&sock);
    }

    let listener = UnixListener::bind(&sock)
        .map_err(|e| format!("Failed to bind IPC socket at {}: {e}", sock.display()))?;

    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(500)));
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(500)));
            let Ok(cloned) = stream.try_clone() else {
                continue;
            };
            let mut reader = BufReader::new(cloned);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok()
                && let Some(parsed) = parse_ipc_line(&line)
            {
                match parsed {
                    ParsedIpcLine::QueryDrawerState => {
                        if let Some(state_str) = query_ipc(&tx, IpcCommand::DrawerState) {
                            let _ = writeln!(stream, "{state_str}");
                        }
                    }
                    ParsedIpcLine::QuerySmartClose => {
                        if let Some(handled) = query_ipc(&tx, IpcCommand::SmartClose) {
                            let resp: &[u8] = if handled { b"closed\n" } else { b"pass\n" };
                            let _ = stream.write_all(resp);
                        }
                    }
                    ParsedIpcLine::QuerySmartWidthCycle => {
                        if let Some(handled) = query_ipc(&tx, IpcCommand::SmartWidthCycle) {
                            let resp: &[u8] = if handled { b"handled\n" } else { b"pass\n" };
                            let _ = stream.write_all(resp);
                        }
                    }
                    ParsedIpcLine::QuerySmartWidthAdjust(delta) => {
                        if let Some(handled) =
                            query_ipc(&tx, |rtx| IpcCommand::SmartWidthAdjust(delta, rtx))
                        {
                            let resp: &[u8] = if handled { b"handled\n" } else { b"pass\n" };
                            let _ = stream.write_all(resp);
                        }
                    }
                    ParsedIpcLine::DrawerToggle => {
                        let _ = tx.send(IpcCommand::DrawerToggle);
                    }
                    ParsedIpcLine::DrawerSmartToggle => {
                        let _ = tx.send(IpcCommand::DrawerSmartToggle);
                    }
                    ParsedIpcLine::DrawerOpen => {
                        let _ = tx.send(IpcCommand::DrawerOpen);
                    }
                    ParsedIpcLine::DrawerClose => {
                        let _ = tx.send(IpcCommand::DrawerClose);
                    }
                    ParsedIpcLine::DrawerUnfocus => {
                        let _ = tx.send(IpcCommand::DrawerUnfocus);
                    }
                    ParsedIpcLine::DrawerFocus => {
                        let _ = tx.send(IpcCommand::DrawerFocus);
                    }
                    ParsedIpcLine::OpenTab(idx) => {
                        let _ = tx.send(IpcCommand::OpenTab(idx));
                    }
                    ParsedIpcLine::TranslatePopup => {
                        let _ = tx.send(IpcCommand::TranslatePopup);
                    }
                    ParsedIpcLine::TranslatePopupClose => {
                        let _ = tx.send(IpcCommand::TranslatePopupClose);
                    }
                    ParsedIpcLine::CheatsheetToggle => {
                        let _ = tx.send(IpcCommand::CheatsheetToggle);
                    }
                    ParsedIpcLine::ZoomIn => {
                        let _ = tx.send(IpcCommand::ZoomIn);
                    }
                    ParsedIpcLine::ZoomOut => {
                        let _ = tx.send(IpcCommand::ZoomOut);
                    }
                    ParsedIpcLine::ZoomReset => {
                        let _ = tx.send(IpcCommand::ZoomReset);
                    }
                    ParsedIpcLine::WideToggle => {
                        let _ = tx.send(IpcCommand::WideToggle);
                    }
                    ParsedIpcLine::ThemeToggle => {
                        let _ = tx.send(IpcCommand::ThemeToggle);
                    }
                    ParsedIpcLine::ThemeDefault => {
                        let _ = tx.send(IpcCommand::ThemeDefault);
                    }
                    ParsedIpcLine::ThemeDark => {
                        let _ = tx.send(IpcCommand::ThemeDark);
                    }
                    ParsedIpcLine::ThemeLight => {
                        let _ = tx.send(IpcCommand::ThemeLight);
                    }
                    ParsedIpcLine::VolumeUp => {
                        let _ = tx.send(IpcCommand::VolumeUp);
                    }
                    ParsedIpcLine::VolumeDown => {
                        let _ = tx.send(IpcCommand::VolumeDown);
                    }
                    ParsedIpcLine::VolumeMute => {
                        let _ = tx.send(IpcCommand::VolumeMute);
                    }
                    ParsedIpcLine::VolumeMicMute => {
                        let _ = tx.send(IpcCommand::VolumeMicMute);
                    }
                    ParsedIpcLine::VolumeShow => {
                        let _ = tx.send(IpcCommand::VolumeShow);
                    }
                    ParsedIpcLine::Toast(msg) => {
                        let _ = tx.send(IpcCommand::Toast(msg));
                    }
                    ParsedIpcLine::Quit => {
                        let _ = tx.send(IpcCommand::Quit);
                    }
                }
            }
        }
    });
    Ok(())
}

pub fn send_ipc_command(args: &[String]) -> Result<(), String> {
    let msg_body = args.join(" ");
    if msg_body.eq_ignore_ascii_case("drawer state") {
        let sock = socket_path();
        if let Ok(mut stream) = UnixStream::connect(&sock)
            && stream.write_all(b"drawer state\n").is_ok()
        {
            let mut reader = BufReader::new(stream);
            let mut resp = String::new();
            if reader.read_line(&mut resp).is_ok() {
                println!("{}", resp.trim());
                return Ok(());
            }
        }
        println!("closed");
        return Ok(());
    }
    if msg_body.eq_ignore_ascii_case("smart-close") {
        let sock = socket_path();
        if let Ok(mut stream) = UnixStream::connect(&sock)
            && stream.write_all(b"smart-close\n").is_ok()
        {
            let mut reader = BufReader::new(stream);
            let mut resp = String::new();
            if reader.read_line(&mut resp).is_ok() && resp.trim() == "closed" {
                return Ok(());
            }
        }
        let _ = Command::new("mmsg")
            .args(["dispatch", "killclient"])
            .spawn();
        return Ok(());
    }
    if msg_body.eq_ignore_ascii_case("smart-width-cycle") {
        let sock = socket_path();
        if let Ok(mut stream) = UnixStream::connect(&sock)
            && stream.write_all(b"smart-width-cycle\n").is_ok()
        {
            let mut reader = BufReader::new(stream);
            let mut resp = String::new();
            if reader.read_line(&mut resp).is_ok() && resp.trim() == "handled" {
                return Ok(());
            }
        }
        let _ = Command::new(paths::bin_tool("smart-fullscreen-or-center")).spawn();
        return Ok(());
    }
    if let Some(rest) = msg_body.strip_prefix("smart-width-adjust ") {
        let delta = rest.trim().parse::<i32>().unwrap_or(0);
        let sock = socket_path();
        let line = format!("smart-width-adjust {delta}\n");
        if let Ok(mut stream) = UnixStream::connect(&sock)
            && stream.write_all(line.as_bytes()).is_ok()
        {
            let mut reader = BufReader::new(stream);
            let mut resp = String::new();
            if reader.read_line(&mut resp).is_ok() && resp.trim() == "handled" {
                return Ok(());
            }
        }
        let dir = if delta < 0 { "left" } else { "right" };
        let _ = Command::new(paths::mango_script("smart_window_adjust.sh"))
            .arg(dir)
            .spawn();
        return Ok(());
    }

    let sock = socket_path();
    let mut stream = match UnixStream::connect(&sock) {
        Ok(s) => s,
        Err(_) => {
            let exe = env::current_exe().unwrap_or_else(|_| PathBuf::from("rice-shell"));
            Command::new(&exe)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("Failed to launch daemon {}: {e}", exe.display()))?;

            let mut connected = None;
            for _ in 0..40 {
                if let Ok(s) = UnixStream::connect(&sock) {
                    connected = Some(s);
                    break;
                }
                thread::sleep(Duration::from_millis(25));
            }
            connected.ok_or_else(|| format!("Timed out waiting for {}", sock.display()))?
        }
    };
    let msg = format!("{msg_body}\n");
    stream
        .write_all(msg.as_bytes())
        .map_err(|e| format!("Failed to send command: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sync_queries_and_deltas() {
        assert_eq!(parse_ipc_line("drawer state\n"), Some(ParsedIpcLine::QueryDrawerState));
        assert_eq!(parse_ipc_line("SMART-CLOSE"), Some(ParsedIpcLine::QuerySmartClose));
        assert_eq!(parse_ipc_line("smart-width-cycle"), Some(ParsedIpcLine::QuerySmartWidthCycle));
        assert_eq!(
            parse_ipc_line("smart-width-adjust -40\n"),
            Some(ParsedIpcLine::QuerySmartWidthAdjust(-40))
        );
        assert_eq!(
            parse_ipc_line("smart-width-adjust 40"),
            Some(ParsedIpcLine::QuerySmartWidthAdjust(40))
        );
    }

    #[test]
    fn parse_tabs_theme_volume_and_toast_preserving_case() {
        assert_eq!(parse_ipc_line("drawer smart-toggle"), Some(ParsedIpcLine::DrawerSmartToggle));
        assert_eq!(parse_ipc_line("tab ai"), Some(ParsedIpcLine::OpenTab(0)));
        assert_eq!(parse_ipc_line("tab translate"), Some(ParsedIpcLine::OpenTab(1)));
        assert_eq!(parse_ipc_line("tab apps"), Some(ParsedIpcLine::OpenTab(2)));
        assert_eq!(parse_ipc_line("opentab terminal"), Some(ParsedIpcLine::OpenTab(3)));
        assert_eq!(parse_ipc_line("translate popup"), Some(ParsedIpcLine::TranslatePopup));
        assert_eq!(parse_ipc_line("translate popup-close"), Some(ParsedIpcLine::TranslatePopupClose));
        assert_eq!(parse_ipc_line("theme dark"), Some(ParsedIpcLine::ThemeDark));
        assert_eq!(parse_ipc_line("vol mic-mute"), Some(ParsedIpcLine::VolumeMicMute));
        assert_eq!(
            parse_ipc_line("toast Hello World\n"),
            Some(ParsedIpcLine::Toast("Hello World".to_string()))
        );
        assert_eq!(parse_ipc_line("unknown command"), None);
    }
}
