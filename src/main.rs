use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const CATEGORY_ORDER: &[(&str, &str)] = &[
    ("focus", "1. 포커싱 & 뷰 이동 (우메타 RGUI + 방향키 중심)"),
    (
        "tile_move",
        "2. 타일 이동 · 크기 조절 · 태그 이동 (좌메타 LGUI + 방향키 중심)",
    ),
    ("window_state", "3. 창 상태 제어"),
    ("layout", "4. 레이아웃 전환"),
    ("apps", "5. 앱 · 셸 실행"),
    ("system", "6. OS / WM 시스템 제어"),
    ("media", "7. 미디어 · 볼륨 · 스크린샷"),
];

#[derive(Debug, Default, Clone)]
struct Meta {
    name: String,
    keyboard: String,
    wm: String,
    env_root: String,
}

#[derive(Debug, Default, Clone)]
struct Binding {
    category: String,
    id: String,
    kind: String,
    physical: String,
    wire: String,
    dispatcher: String,
    arg: String,
    desc: String,
}

#[derive(Debug, Default, Clone)]
struct Workspaces {
    count: usize,
    start_key: usize,
    view_mod: String,
    move_mod: String,
    multi_view_mod: String,
}

#[derive(Debug, Default, Clone)]
struct LayoutItem {
    key: String,
    layout: String,
    desc: String,
}

#[derive(Debug, Default, Clone)]
struct Spec {
    meta: Meta,
    workspaces: Workspaces,
    bindings: Vec<Binding>,
    layout_select: Vec<LayoutItem>,
}

enum Section {
    None,
    Meta,
    Workspaces,
    QmkWire,
    Binding(Binding),
    LayoutSelect(LayoutItem),
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_value(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    if let Some(inner) = s.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => return Err("Trailing backslash in string".into()),
                }
            } else {
                out.push(c);
            }
        }
        Ok(out)
    } else {
        Ok(s.to_string())
    }
}

fn flush_section(spec: &mut Spec, sec: &mut Section) {
    let prev = std::mem::replace(sec, Section::None);
    match prev {
        Section::Binding(mut b) => {
            if b.kind.is_empty() {
                b.kind = "bind".into();
            }
            spec.bindings.push(b);
        }
        Section::LayoutSelect(item) => spec.layout_select.push(item),
        _ => {}
    }
}

fn parse_toml(input: &str) -> Result<Spec, String> {
    let mut spec = Spec::default();
    let mut sec = Section::None;

    for (line_no, raw_line) in input.lines().enumerate() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line == "[meta]" {
            flush_section(&mut spec, &mut sec);
            sec = Section::Meta;
            continue;
        }
        if line == "[workspaces]" {
            flush_section(&mut spec, &mut sec);
            sec = Section::Workspaces;
            continue;
        }
        if line == "[qmk_wire]" {
            flush_section(&mut spec, &mut sec);
            sec = Section::QmkWire;
            continue;
        }
        if line == "[[bindings]]" {
            flush_section(&mut spec, &mut sec);
            sec = Section::Binding(Binding::default());
            continue;
        }
        if line == "[[layout_select]]" {
            flush_section(&mut spec, &mut sec);
            sec = Section::LayoutSelect(LayoutItem::default());
            continue;
        }
        if line.starts_with('[') {
            return Err(format!("Line {}: unknown section {line}", line_no + 1));
        }

        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("Line {}: expected key = value", line_no + 1));
        };
        let key = k.trim();
        let val = parse_value(v).map_err(|e| format!("Line {}: {e}", line_no + 1))?;

        match &mut sec {
            Section::Meta => match key {
                "name" => spec.meta.name = val,
                "keyboard" => spec.meta.keyboard = val,
                "wm" => spec.meta.wm = val,
                "env_root" => spec.meta.env_root = val,
                _ => {}
            },
            Section::Workspaces => match key {
                "count" => {
                    spec.workspaces.count = val
                        .parse()
                        .map_err(|_| format!("Line {}: invalid count '{val}'", line_no + 1))?
                }
                "start_key" => {
                    spec.workspaces.start_key = val
                        .parse()
                        .map_err(|_| format!("Line {}: invalid start_key '{val}'", line_no + 1))?
                }
                "view_mod" => spec.workspaces.view_mod = val,
                "move_mod" => spec.workspaces.move_mod = val,
                "multi_view_mod" => spec.workspaces.multi_view_mod = val,
                _ => {}
            },
            Section::QmkWire => {}
            Section::Binding(b) => match key {
                "category" => b.category = val,
                "id" => b.id = val,
                "kind" => b.kind = val,
                "physical" => b.physical = val,
                "wire" => b.wire = val,
                "dispatcher" => b.dispatcher = val,
                "arg" => b.arg = val,
                "desc" => b.desc = val,
                _ => {}
            },
            Section::LayoutSelect(item) => match key {
                "key" => item.key = val,
                "layout" => item.layout = val,
                "desc" => item.desc = val,
                _ => {}
            },
            Section::None => {
                return Err(format!(
                    "Line {}: key '{key}' outside any section",
                    line_no + 1
                ));
            }
        }
    }
    flush_section(&mut spec, &mut sec);
    Ok(spec)
}

fn normalize_wire(kind: &str, wire: &str) -> Result<String, String> {
    let mut parts = wire.split(',').map(str::trim);
    let Some(raw_mods) = parts.next() else {
        return Err(format!("Invalid wire spec: '{wire}'"));
    };
    let Some(raw_key) = parts.next() else {
        return Err(format!("Invalid wire spec (expected 'MODS,KEY'): '{wire}'"));
    };
    if parts.next().is_some() || raw_key.is_empty() {
        return Err(format!("Invalid wire spec (expected 'MODS,KEY'): '{wire}'"));
    }
    let mut mods: Vec<String> = raw_mods
        .split('+')
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_uppercase)
        .collect();
    mods.sort();
    Ok(format!("{kind}:{},{key}", mods.join("+"), key = raw_key.to_lowercase()))
}

fn validate(spec: &Spec) -> Vec<String> {
    let mut errors = Vec::new();
    let mut seen_wires: HashMap<String, String> = HashMap::new();
    let mut seen_ids: HashSet<String> = HashSet::new();

    for b in &spec.bindings {
        if b.id.is_empty() {
            errors.push("Binding missing 'id'".into());
        } else if !seen_ids.insert(b.id.clone()) {
            errors.push(format!("Duplicate binding id: {}", b.id));
        }

        match normalize_wire(&b.kind, &b.wire) {
            Ok(norm) => {
                if let Some(prev) = seen_wires.insert(norm, b.id.clone()) {
                    errors.push(format!(
                        "Wire collision on '{}': '{}' vs '{}'",
                        b.wire, prev, b.id
                    ));
                }
            }
            Err(e) => errors.push(format!("[{}] {e}", b.id)),
        }
    }

    let ws = &spec.workspaces;
    for i in 0..ws.count {
        let key = ws.start_key + i;
        let entries = [
            ("ws_view", &ws.view_mod),
            ("ws_move", &ws.move_mod),
            ("ws_multi", &ws.multi_view_mod),
        ];
        for (label, m) in entries {
            if m.is_empty() {
                continue;
            }
            let wire = format!("{m},{key}");
            if let Ok(norm) = normalize_wire("bind", &wire) {
                let tag_id = format!("{label}_{}", i + 1);
                if let Some(prev) = seen_wires.insert(norm, tag_id.clone()) {
                    errors.push(format!(
                        "Workspace collision on '{wire}': '{prev}' vs '{tag_id}'"
                    ));
                }
            }
        }
    }

    let mut seen_layout_keys = HashSet::new();
    for item in &spec.layout_select {
        if !seen_layout_keys.insert(item.key.clone()) {
            errors.push(format!("Duplicate layout_select key: '{}'", item.key));
        }
    }

    errors
}

fn render_bind_conf(spec: &Spec) -> String {
    let mut lines = vec![
        "# Generated by rice-keymap (Rust) — DO NOT EDIT DIRECTLY".to_string(),
        format!(
            "# Keyboard: {} | WM: {}",
            spec.meta.keyboard, spec.meta.wm
        ),
        String::new(),
    ];

    let mut grouped: BTreeMap<&str, Vec<&Binding>> = BTreeMap::new();
    for b in &spec.bindings {
        grouped.entry(b.category.as_str()).or_default().push(b);
    }

    for (cat, title) in CATEGORY_ORDER {
        let Some(items) = grouped.get(cat) else {
            continue;
        };
        lines.push(format!("# {title}"));
        for b in items {
            let prefix = if b.kind == "axis" { "axisbind" } else { "bind" };
            lines.push(format!("# [{}] {}", b.physical, b.desc));
            lines.push(format!("{prefix}={},{},{}", b.wire, b.dispatcher, b.arg));
        }
        lines.push(String::new());
    }

    let ws = &spec.workspaces;
    if ws.count > 0 {
        lines.push("# 8. 워크스페이스(태그) 직접 접근 (_NUM 0~8 -> Tag 1~9)".into());
        for i in 0..ws.count {
            lines.push(format!("bind={},{},view,{}", ws.view_mod, ws.start_key + i, i + 1));
        }
        lines.push(String::new());
        for i in 0..ws.count {
            lines.push(format!("bind={},{},tag,{}", ws.move_mod, ws.start_key + i, i + 1));
        }
        lines.push(String::new());
        for i in 0..ws.count {
            lines.push(format!(
                "bind={},{},toggleview,{}",
                ws.multi_view_mod,
                ws.start_key + i,
                i + 1
            ));
        }
        lines.push(String::new());
    }

    lines.join("\n")
}

fn render_keymodes_toml(spec: &Spec) -> String {
    let mut lines = vec![
        "# Generated by rice-keymap (Rust) — DO NOT EDIT DIRECTLY".to_string(),
        "# MangoWC 레이아웃 선택 키모드 (Meta + N 진입 → 1키 선택 후 자동 복귀)".to_string(),
        String::new(),
        "[bind.layout_select]".to_string(),
    ];
    for item in &spec.layout_select {
        lines.push(format!(
            "{} = \"spawn_shell,{}/bin/select-layout {}\"",
            item.key, spec.meta.env_root, item.layout
        ));
    }
    lines.push("Escape = \"setkeymode,default\"".into());
    lines.push(String::new());
    lines.join("\n")
}

fn render_qmk_hooks() -> &'static str {
    r#"// Generated by rice-keymap (Rust)
// Drop-in replacement for arrow key handling in QMK process_record_user()
//
// Physical -> Wire mapping:
//   RGUI + Left/Right         -> RGUI + Left/Right         (SUPER,Left/Right: focus left/right)
//   RGUI + Up/Down            -> RGUI + LALT + Up/Down     (SUPER+ALT,Up/Down: workspace prev/next)
//   RGUI + Shift + Up/Down    -> RGUI + Up/Down            (SUPER,Up/Down: focus up/down)
//   LGUI + Arrows             -> LGUI + LCTL + Arrows      (SUPER+CTRL,Arrows: move tile)
//   LGUI + Shift + Arrows     -> LGUI + LCTL + LSFT + Arr  (SUPER+CTRL+SHIFT,Arrows: resize tile)
//   LGUI + Alt + Up/Down      -> LGUI + LSFT + Up/Down     (SUPER+SHIFT,Up/Down: send tile to ws)
//
// Required static flags near top of keymap.c:
//   static bool gui_arrow_alt = false;
//   static bool gui_arrow_ctl = false;
//   static bool gui_arrow_sft = false;

        case KC_UP:
        case KC_DOWN:
            if (record->event.pressed) {
                if (rgui_held) {
                    if (lsft_held || rsft_held) {
                        uint8_t sft = get_mods() & MOD_MASK_SHIFT;
                        del_mods(MOD_MASK_SHIFT);
                        register_code(keycode);
                        add_mods(sft);
                    } else {
                        gui_arrow_alt = true;
                        register_code(KC_LALT);
                        register_code(keycode);
                    }
                    return false;
                }
                if (lgui_held) {
                    if (lalt_held) {
                        gui_arrow_sft = true;
                        unregister_code(KC_LALT);
                        register_code(KC_LSFT);
                        register_code(keycode);
                    } else {
                        gui_arrow_ctl = true;
                        register_code(KC_LCTL);
                        register_code(keycode);
                    }
                    return false;
                }
            } else {
                if (gui_arrow_alt) {
                    gui_arrow_alt = false;
                    unregister_code(keycode);
                    unregister_code(KC_LALT);
                    return false;
                }
                if (gui_arrow_sft) {
                    gui_arrow_sft = false;
                    unregister_code(keycode);
                    unregister_code(KC_LSFT);
                    if (lalt_held) {
                        register_code(KC_LALT);
                    }
                    return false;
                }
                if (gui_arrow_ctl) {
                    gui_arrow_ctl = false;
                    unregister_code(keycode);
                    unregister_code(KC_LCTL);
                    return false;
                }
            }
            return true;

        case KC_LEFT:
        case KC_RIGHT:
            if (record->event.pressed) {
                if (lgui_held) {
                    gui_arrow_ctl = true;
                    register_code(KC_LCTL);
                    register_code(keycode);
                    return false;
                }
            } else if (gui_arrow_ctl) {
                gui_arrow_ctl = false;
                unregister_code(keycode);
                unregister_code(KC_LCTL);
                return false;
            }
            return true;
"#
}

fn render_cheatsheet(spec: &Spec) -> String {
    let mut lines = vec![
        format!("# {} — 단축키 치트시트", spec.meta.name),
        String::new(),
        format!("- **키보드**: {}", spec.meta.keyboard),
        format!("- **WM**: {}", spec.meta.wm),
        "- **원칙**: `우메타(RGUI) + 방향키 = 포커싱/뷰`, `좌메타(LGUI) + 방향키 = 타일 이동/크기/태그 이동`"
            .to_string(),
        String::new(),
    ];

    let mut grouped: BTreeMap<&str, Vec<&Binding>> = BTreeMap::new();
    for b in &spec.bindings {
        grouped.entry(b.category.as_str()).or_default().push(b);
    }

    for (cat, title) in CATEGORY_ORDER {
        let Some(items) = grouped.get(cat) else {
            continue;
        };
        lines.push(format!("## {title}"));
        lines.push(String::new());
        lines.push("| 물리 입력 (Corne v4) | 논리 신호 (Wire) | 동작 |".into());
        lines.push("| :--- | :--- | :--- |".into());
        for b in items {
            lines.push(format!("| `{}` | `{}` | {} |", b.physical, b.wire, b.desc));
        }
        lines.push(String::new());
    }

    lines.push("## 레이아웃 즉시 선택 (`Meta + N` → 1키)".into());
    lines.push(String::new());
    lines.push("| 키 | 레이아웃 | 설명 |".into());
    lines.push("| :---: | :--- | :--- |".into());
    for item in &spec.layout_select {
        lines.push(format!(
            "| `{}` | `{}` | {} |",
            item.key, item.layout, item.desc
        ));
    }
    lines.push(String::new());
    lines.join("\n")
}

fn resolve_project_root() -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("keymap.toml").exists() {
        return cwd;
    }
    if let Ok(home) = env::var("HOME") {
        let dev_root = Path::new(&home).join(".local/share/proj/rice-keymap");
        if dev_root.join("keymap.toml").exists() {
            return dev_root;
        }
    }
    cwd
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let check_only = args.iter().any(|a| a == "--check");

    let root = resolve_project_root();
    let spec_path = root.join("keymap.toml");
    let raw = match fs::read_to_string(&spec_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read {}: {e}", spec_path.display());
            return ExitCode::FAILURE;
        }
    };

    let spec = match parse_toml(&raw) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Parse error in {}: {e}", spec_path.display());
            return ExitCode::FAILURE;
        }
    };

    let errors = validate(&spec);
    if !errors.is_empty() {
        eprintln!("Validation FAILED:");
        for err in errors {
            eprintln!("  - {err}");
        }
        return ExitCode::FAILURE;
    }

    println!(
        "Validation OK: {} bindings, {} workspaces, {} layouts (0 collisions).",
        spec.bindings.len(),
        spec.workspaces.count,
        spec.layout_select.len()
    );

    if check_only {
        return ExitCode::SUCCESS;
    }

    let out_dir = root.join("out");
    if let Err(e) = fs::create_dir_all(&out_dir) {
        eprintln!("Failed to create {}: {e}", out_dir.display());
        return ExitCode::FAILURE;
    }

    let outputs = [
        ("bind.conf", render_bind_conf(&spec)),
        ("keymodes.toml", render_keymodes_toml(&spec)),
        ("qmk_hooks.inc", render_qmk_hooks().to_string()),
        ("CHEATSHEET.md", render_cheatsheet(&spec)),
    ];
    for (name, content) in outputs {
        let p = out_dir.join(name);
        if let Err(e) = fs::write(&p, content) {
            eprintln!("Failed to write {}: {e}", p.display());
            return ExitCode::FAILURE;
        }
    }
    println!("Generated artifacts in {}", out_dir.display());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_wire_sorts_modifiers_case_insensitively() {
        assert_eq!(
            normalize_wire("bind", "SHIFT+SUPER,Up").unwrap(),
            normalize_wire("bind", "super+shift,up").unwrap()
        );
    }

    #[test]
    fn detects_duplicate_wire_collision() {
        let sample = r#"
[meta]
name = "test"
[[bindings]]
category = "focus"
id = "a"
wire = "SUPER+SHIFT,Up"
dispatcher = "viewtoleft"
[[bindings]]
category = "focus"
id = "b"
wire = "SHIFT+SUPER,up"
dispatcher = "tagtoleft"
"#;
        let spec = parse_toml(sample).unwrap();
        let errs = validate(&spec);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].contains("Wire collision"));
    }

    #[test]
    fn parses_real_keymap_toml_without_collisions() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("keymap.toml");
        let raw = fs::read_to_string(path).unwrap();
        let spec = parse_toml(&raw).unwrap();
        assert!(validate(&spec).is_empty());
        assert_eq!(spec.workspaces.count, 9);
        assert_eq!(spec.layout_select.len(), 9);
    }
}
