use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns `$HOME` or falls back to `/tmp`.
pub(crate) fn home_dir() -> PathBuf {
    if let Ok(home) = env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home);
    }
    PathBuf::from("/tmp")
}

/// Pure XDG directory resolver for deterministic unit testing.
fn resolve_xdg_dir(env_val: Option<&str>, home: &Path, fallback_rel: &str) -> PathBuf {
    if let Some(val) = env_val
        && !val.trim().is_empty()
    {
        return PathBuf::from(val);
    }
    home.join(fallback_rel)
}

/// Returns `$XDG_CONFIG_HOME` or falls back to `$HOME/.config`.
pub(crate) fn config_home() -> PathBuf {
    resolve_xdg_dir(env::var("XDG_CONFIG_HOME").ok().as_deref(), &home_dir(), ".config")
}

/// Returns `$XDG_DATA_HOME` or falls back to `$HOME/.local/share`.
pub(crate) fn data_home() -> PathBuf {
    resolve_xdg_dir(
        env::var("XDG_DATA_HOME").ok().as_deref(),
        &home_dir(),
        ".local/share",
    )
}

/// Returns `$XDG_STATE_HOME` or falls back to `$HOME/.local/state`.
pub(crate) fn state_home() -> PathBuf {
    resolve_xdg_dir(
        env::var("XDG_STATE_HOME").ok().as_deref(),
        &home_dir(),
        ".local/state",
    )
}

/// Returns `$XDG_RUNTIME_DIR` or falls back to `/tmp`.
pub(crate) fn runtime_dir() -> PathBuf {
    if let Ok(rt) = env::var("XDG_RUNTIME_DIR")
        && !rt.trim().is_empty()
    {
        return PathBuf::from(rt);
    }
    PathBuf::from("/tmp")
}

/// Resolves the isolated workspace root (`~/.rice-dev`) from `XDG_CONFIG_HOME` when
/// running inside a `*/config` isolated tree, falling back to `$HOME/.rice-dev`.
pub(crate) fn workspace_root() -> PathBuf {
    resolve_workspace_root(&config_home(), &home_dir())
}

fn resolve_workspace_root(cfg_home: &Path, home: &Path) -> PathBuf {
    if cfg_home.file_name().and_then(|n| n.to_str()) == Some("config")
        && let Some(parent) = cfg_home.parent()
        && parent.join("bin").is_dir()
    {
        return parent.to_path_buf();
    }
    home.join(".rice-dev")
}

/// Returns `$XDG_CONFIG_HOME/rice-shell/<name>`.
pub(crate) fn rice_config_file(name: &str) -> PathBuf {
    config_home().join("rice-shell").join(name)
}

/// Returns `$XDG_DATA_HOME/rice-shell/<name>`.
pub(crate) fn rice_data_file(name: &str) -> PathBuf {
    data_home().join("rice-shell").join(name)
}

/// Returns `$XDG_STATE_HOME/rice-shell/<name>`.
pub(crate) fn rice_state_file(name: &str) -> PathBuf {
    state_home().join("rice-shell").join(name)
}

/// Returns `$XDG_CONFIG_HOME/mango`.
pub(crate) fn mango_config_dir() -> PathBuf {
    config_home().join("mango")
}

/// Returns `$XDG_CONFIG_HOME/mango/scripts/<name>`.
pub(crate) fn mango_script(name: &str) -> PathBuf {
    mango_config_dir().join("scripts").join(name)
}

/// Returns `$XDG_CONFIG_HOME/KBD`.
pub(crate) fn kbd_config_dir() -> PathBuf {
    config_home().join("KBD")
}

/// Returns `<workspace_root>/bin/<name>`.
pub(crate) fn bin_tool(name: &str) -> PathBuf {
    workspace_root().join("bin").join(name)
}

/// Atomically serializes `value` as pretty JSON via a `.json.tmp` sibling file.
pub(crate) fn atomic_write_json<T: serde::Serialize + ?Sized>(path: &Path, value: &T) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(value) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_dir_prefers_non_empty_env_and_falls_back_to_home() {
        let home = Path::new("/tmp/test-home");
        assert_eq!(
            resolve_xdg_dir(Some("/tmp/custom/config"), home, ".config"),
            PathBuf::from("/tmp/custom/config")
        );
        assert_eq!(
            resolve_xdg_dir(Some("   "), home, ".config"),
            PathBuf::from("/tmp/test-home/.config")
        );
        assert_eq!(
            resolve_xdg_dir(None, home, ".local/state"),
            PathBuf::from("/tmp/test-home/.local/state")
        );
    }

    #[test]
    fn workspace_root_falls_back_to_dot_rice_dev() {
        let home = Path::new("/tmp/no-such-home");
        let cfg = Path::new("/tmp/no-such-home/.config");
        assert_eq!(
            resolve_workspace_root(cfg, home),
            PathBuf::from("/tmp/no-such-home/.rice-dev")
        );
    }
}
