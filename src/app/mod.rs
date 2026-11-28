pub mod effects;
pub mod ipc_dispatch;
pub mod reducer;

use crate::osd::VolumeAction;
use crate::services::ai_backend::ChatMessage;
use crate::services::translate_provider::TranslateRequest;
use crate::state::TabId;
use crate::state::translate_state::TranslateMode;
use crate::theme::ThemeMode;
use crate::ui::ClickAction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupOption {
    Mode,
    Target,
    Tone,
    Alt,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SystemThemeOp {
    ToggleColorScheme,
    SyncMatugen,
    SetAccentHex(&'static str),
    CycleIconTheme(String),
    SetIconSize(f32),
}

/// Unified domain commands originating from UI clicks, keyboard/pointer events, or IPC.
#[derive(Debug, Clone, PartialEq)]
pub enum AppCommand {
    Click(ClickAction),
    DrawerToggle,
    DrawerSmartToggle,
    DrawerOpen,
    DrawerClose,
    DrawerSetFocus(bool),
    OpenTab(TabId),
    CycleTab { reverse: bool },
    CheatsheetToggle,
    ZoomDelta(f32),
    ZoomReset,
    SetWidthPreset(u8),
    CycleWidthPreset,
    AdjustCustomWidth(i32),
    SetThemeMode(ThemeMode),
    ToggleThemeMode,
    TriggerTranslate(Option<TranslateMode>),
    TranslatePopupTrigger,
    TranslatePopupClose,
    PopupCycleOption(PopupOption),
    ScrollWheel { delta: i32 },
    SubmitActiveInput,
    Volume(VolumeAction),
    Toast(String),
    Quit,
}

/// Declarative side-effect descriptors emitted by the pure reducer and executed by `AppState`.
#[derive(Debug, Clone, PartialEq)]
pub enum SideEffect {
    OpenDrawer(Option<TabId>),
    CloseDrawer,
    SetDrawerFocus(bool),
    SyncDrawerSize,
    OpenCheatsheet,
    ResetImeInput,
    MaybeAutoloadPrimaryTranslate,
    SaveDrawerPersistence,
    SaveUiConfig,
    ResetZoomToSystem,
    SaveGlossary,
    SavePopupConfig,
    ReloadTheme(ThemeMode),
    DisableCustomColors,
    RefreshSystemColorScheme,
    SystemTheme(SystemThemeOp),
    SpawnAiChat {
        gen_id: u64,
        prompt: String,
        history: Vec<ChatMessage>,
        backend: String,
        env_agent: bool,
    },
    KillAiProcess,
    SpawnTranslate {
        gen_id: u64,
        req: TranslateRequest,
    },
    KillTranslateProcess,
    TriggerPopupTranslateFromClipboard,
    RetranslateOpenPopup,
    CloseTranslatePopup,
    CopyToClipboard(String),
    AttachClipboardToAi,
    PasteClipboardAndTranslate,
    LaunchApp(String),
    SaveAppFrecency,
    MangoSwitchTag(usize),
    MangoCycleLayout,
    RefreshKbdAndKeybinds,
    OpenKbdKeymapEditor,
    OpenMangoConfigEditor,
    TriggerOsdVolume(VolumeAction),
    TriggerOsdToast(String),
    RestartShell,
}
