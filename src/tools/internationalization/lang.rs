use std::borrow::Cow;
use std::str::FromStr;
use std::sync::atomic::{AtomicU8, Ordering};

#[path = "languages/de.rs"]
mod de;
#[path = "languages/en.rs"]
mod en;
#[path = "languages/fr.rs"]
mod fr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Language {
    #[default]
    En,
    Fr,
    De,
}

impl FromStr for Language {
    type Err = UnknownLanguage;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        match code {
            "en" => Ok(Self::En),
            "fr" => Ok(Self::Fr),
            "de" => Ok(Self::De),
            _ => Err(UnknownLanguage(code.to_owned())),
        }
    }
}

#[derive(Debug)]
pub struct UnknownLanguage(pub String);

impl std::fmt::Display for UnknownLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Language unknown or undefined: '{}'", self.0)
    }
}

impl std::error::Error for UnknownLanguage {}

#[derive(Debug, Clone, Copy)]
pub enum Msg<'a> {
    Hello,
    Goodbye,
    ErrorFile(&'a str),
    WindowSubtitle,
    Workspace,
    Console,
    Problems,
    BuildOutput,
    Ready,
    Explorer,
    Nodes,
    Scripts,
    Hardware,
    Simulation,
    PcbDesigner,
    SourceControl,
    RunDebug,
    Extensions,
    Settings,
    ExplorerHeading,
    ExplorerMessage,
    NodesHeading,
    NodesMessage,
    ScriptsHeading,
    ScriptsMessage,
    HardwareHeading,
    HardwareMessage,
    SimulationHeading,
    SimulationMessage,
    PcbDesignerHeading,
    PcbDesignerMessage,
    SourceControlHeading,
    SourceControlMessage,
    RunDebugHeading,
    RunDebugMessage,
    ExtensionsHeading,
    ExtensionsMessage,
    SettingsHeading,
    SettingsMessage,
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(Language::En as u8);

pub fn set_lang(lang: Language) {
    CURRENT_LANG.store(lang as u8, Ordering::Relaxed);
}

pub fn lang() -> Language {
    match CURRENT_LANG.load(Ordering::Relaxed) {
        0 => Language::En,
        1 => Language::Fr,
        2 => Language::De,
        _ => Language::En,
    }
}

pub fn tr(msg: Msg<'_>) -> Cow<'static, str> {
    match lang() {
        Language::En => en::translate(msg),
        Language::Fr => fr::translate(msg),
        Language::De => de::translate(msg),
    }
}
