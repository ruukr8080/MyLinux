use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Debug, Clone, Default)]
pub struct AppEntry {
    pub name: String,
    pub local_name: String,
    pub generic_name: String,
    pub exec: String,
    pub exec_bin: String,
    pub comment: String,
    pub keywords: String,
    pub icon: String,
    pub search_key: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrecencyEntry {
    pub count: u32,
    pub last_used: u64,
}

pub fn load_app_frecency() -> HashMap<String, FrecencyEntry> {
    let path = paths::rice_data_file("app_frecency.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return HashMap::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_app_frecency(map: &HashMap<String, FrecencyEntry>) {
    let path = paths::rice_data_file("app_frecency.json");
    paths::atomic_write_json(&path, map);
}

pub fn load_desktop_apps() -> Vec<AppEntry> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut seen_dirs: HashSet<PathBuf> = HashSet::new();
    let mut push_dir = |p: PathBuf| {
        let key = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen_dirs.insert(key) {
            dirs.push(p);
        }
    };

    push_dir(paths::data_home().join("applications"));
    push_dir(paths::home_dir().join(".local/share/applications"));
    push_dir(PathBuf::from("/usr/local/share/applications"));
    push_dir(PathBuf::from("/usr/share/applications"));

    let mut seen_names = HashSet::new();
    let mut apps = Vec::new();

    for path in dirs {
        let Ok(entries) = fs::read_dir(&path) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) != Some("desktop") {
                continue;
            }
            if let Some(app) = parse_desktop_file(&p)
                && seen_names.insert(app.name.clone())
            {
                apps.push(app);
            }
        }
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

fn parse_desktop_file(path: &Path) -> Option<AppEntry> {
    let content = fs::read_to_string(path).ok()?;
    let mut in_desktop_entry = false;
    let mut name = None;
    let mut local_name = String::new();
    let mut generic_parts: Vec<String> = Vec::new();
    let mut exec = None;
    let mut comment = String::new();
    let mut comment_ko = String::new();
    let mut keyword_parts: Vec<String> = Vec::new();
    let mut icon = String::new();
    let mut no_display = false;
    let mut hidden = false;
    let mut is_app = true;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "Type" => {
                if val != "Application" {
                    is_app = false;
                }
            }
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "Name" if name.is_none() => name = Some(val.to_string()),
            "Name[ko]" | "Name[ko_KR]" if local_name.is_empty() => local_name = val.to_string(),
            "GenericName" | "GenericName[ko]" | "GenericName[ko_KR]" if !val.is_empty() => {
                generic_parts.push(val.to_string());
            }
            "Exec" if exec.is_none() => exec = Some(clean_exec(val)),
            "Comment" if comment.is_empty() => comment = val.to_string(),
            "Comment[ko]" | "Comment[ko_KR]" if comment_ko.is_empty() => {
                comment_ko = val.to_string();
            }
            "Keywords" | "Keywords[ko]" | "Keywords[ko_KR]" | "Categories" if !val.is_empty() => {
                keyword_parts.push(val.replace(';', " "));
            }
            "Icon" if icon.is_empty() => icon = val.to_string(),
            _ => {}
        }
    }

    if !is_app || no_display || hidden {
        return None;
    }

    let name = name?;
    let exec = exec?;
    if exec.is_empty() {
        return None;
    }

    if !comment_ko.is_empty() && comment_ko != comment {
        keyword_parts.push(comment_ko);
    }
    let generic_name = generic_parts.join(" ");
    let keywords = keyword_parts.join(" ");
    let exec_bin = extract_exec_bin(&exec);
    let search_key = format!(
        "{} {} {} {} {} {}",
        name, local_name, generic_name, keywords, comment, exec
    )
    .to_lowercase();

    Some(AppEntry {
        name,
        local_name,
        generic_name,
        exec,
        exec_bin,
        comment,
        keywords,
        icon,
        search_key,
    })
}

fn extract_exec_bin(exec: &str) -> String {
    for tok in exec.split_whitespace() {
        let cleaned = tok.trim_matches(|c| c == '"' || c == '\'');
        if cleaned.is_empty() || cleaned == "env" || cleaned.contains('=') {
            continue;
        }
        return Path::new(cleaned)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(cleaned)
            .to_string();
    }
    String::new()
}

pub fn resolve_icon_path(icon_name: &str, icon_theme: &str) -> Option<PathBuf> {
    let icon_name = icon_name.trim();
    if icon_name.is_empty() {
        return None;
    }

    let direct = Path::new(icon_name);
    if direct.is_absolute() && direct.is_file() {
        return Some(direct.to_path_buf());
    }

    let mut themes: Vec<String> = Vec::new();
    let mut push_theme = |t: &str| {
        if !t.is_empty() && !themes.iter().any(|x| x == t) {
            themes.push(t.to_string());
        }
    };
    push_theme(icon_theme);
    if let Some(base) = icon_theme.strip_suffix("-dark") {
        push_theme(base);
    }
    push_theme("breeze-dark");
    push_theme("breeze");
    push_theme("Adwaita");
    push_theme("hicolor");

    let mut icon_roots: Vec<PathBuf> = Vec::new();
    let xdg_icons = paths::data_home().join("icons");
    let home_icons = paths::home_dir().join(".local/share/icons");
    icon_roots.push(xdg_icons.clone());
    if home_icons != xdg_icons {
        icon_roots.push(home_icons);
    }
    icon_roots.push(PathBuf::from("/usr/share/icons"));

    let sizes = [
        "scalable", "48x48", "64x64", "32x32", "128x128", "24x24", "16x16", "256x256",
    ];
    let categories = [
        "apps",
        "categories",
        "places",
        "devices",
        "actions",
        "mimetypes",
        "status",
    ];
    let exts = ["svg", "png"];

    for theme in &themes {
        for root in &icon_roots {
            let theme_dir = root.join(theme);
            if !theme_dir.is_dir() {
                continue;
            }
            for size in &sizes {
                for cat in &categories {
                    let dir = theme_dir.join(size).join(cat);
                    if !dir.is_dir() {
                        continue;
                    }
                    for ext in &exts {
                        let candidate = dir.join(format!("{icon_name}.{ext}"));
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
        }
    }

    let pixmaps = Path::new("/usr/share/pixmaps");
    for ext in &exts {
        let candidate = pixmaps.join(format!("{icon_name}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let exact_pixmap = pixmaps.join(icon_name);
    if exact_pixmap.is_file() {
        return Some(exact_pixmap);
    }

    None
}

fn clean_exec(raw: &str) -> String {
    raw.split_whitespace()
        .filter(|tok| !matches!(*tok, "%f" | "%F" | "%u" | "%U" | "%i" | "%c" | "%k"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn launch_app(exec_cmd: &str) {
    let _ = Command::new("bash")
        .args(["-c", &format!("nohup {exec_cmd} >/dev/null 2>&1 &")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}
