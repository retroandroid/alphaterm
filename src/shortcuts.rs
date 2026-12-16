//! Shortcut actions, defaults, configuration validation and key-chord normalization.

use std::collections::{BTreeMap, HashMap};

use winit::keyboard::{Key, ModifiersState};

pub type Overrides = BTreeMap<String, Vec<String>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    NewTab,
    CloseTab,
    NextTab,
    PreviousTab,
    MoveTabRight,
    MoveTabLeft,
    Split,
    SplitHorizontal,
    SplitVertical,
    NextPane,
    PreviousPane,
    ClosePane,
    Copy,
    Paste,
    PasteSelection,
    ScrollPageUp,
    ScrollPageDown,
    ScrollUp,
    ScrollDown,
    ScrollTop,
    ScrollBottom,
    PreviousPrompt,
    NextPrompt,
    CopyOutput,
    ToggleSidebar,
    FontIncrease,
    FontDecrease,
    FontReset,
    NewWindow,
    NextProfile,
    ToggleSettings,
    EditConfig,
    ReloadConfig,
    ToggleShortcuts,
    GoToTab(u8),
    ProfileTab(u8),
}

pub struct ActionSpec {
    pub action: Action,
    pub id: &'static str,
    pub label: &'static str,
    pub section: &'static str,
    pub defaults: &'static [&'static str],
}

pub const ACTIONS: &[ActionSpec] = &[
    ActionSpec { action: Action::NewTab, id: "new_tab", label: "New tab", section: "Tabs", defaults: &["Ctrl+Shift+T"] },
    ActionSpec { action: Action::CloseTab, id: "close_tab", label: "Close tab", section: "Tabs", defaults: &["Ctrl+Shift+Q"] },
    ActionSpec { action: Action::NextTab, id: "next_tab", label: "Next tab", section: "Tabs", defaults: &["Ctrl+Shift+Right"] },
    ActionSpec { action: Action::PreviousTab, id: "previous_tab", label: "Previous tab", section: "Tabs", defaults: &["Ctrl+Shift+Left"] },
    ActionSpec {
        action: Action::MoveTabRight,
        id: "move_tab_right",
        label: "Move tab right",
        section: "Tabs",
        defaults: &["Ctrl+Shift+Period"],
    },
    ActionSpec {
        action: Action::MoveTabLeft,
        id: "move_tab_left",
        label: "Move tab left",
        section: "Tabs",
        defaults: &["Ctrl+Shift+Comma"],
    },
    ActionSpec { action: Action::Split, id: "split", label: "Split pane automatically", section: "Panes", defaults: &["Ctrl+Shift+Enter"] },
    ActionSpec {
        action: Action::SplitHorizontal,
        id: "split_horizontal",
        label: "Split side by side",
        section: "Panes",
        defaults: &["Ctrl+Shift+Backslash"],
    },
    ActionSpec { action: Action::SplitVertical, id: "split_vertical", label: "Split top and bottom", section: "Panes", defaults: &[] },
    ActionSpec { action: Action::NextPane, id: "next_pane", label: "Next pane", section: "Panes", defaults: &["Ctrl+Shift+RightBracket"] },
    ActionSpec {
        action: Action::PreviousPane,
        id: "previous_pane",
        label: "Previous pane",
        section: "Panes",
        defaults: &["Ctrl+Shift+LeftBracket"],
    },
    ActionSpec { action: Action::ClosePane, id: "close_pane", label: "Close pane", section: "Panes", defaults: &["Ctrl+Shift+W"] },
    ActionSpec { action: Action::Copy, id: "copy", label: "Copy selection", section: "Copy and paste", defaults: &["Ctrl+Shift+C"] },
    ActionSpec { action: Action::Paste, id: "paste", label: "Paste", section: "Copy and paste", defaults: &["Ctrl+Shift+V"] },
    ActionSpec {
        action: Action::PasteSelection,
        id: "paste_selection",
        label: "Paste primary selection",
        section: "Copy and paste",
        defaults: &["Shift+Insert"],
    },
    ActionSpec {
        action: Action::ScrollPageUp,
        id: "scroll_page_up",
        label: "Scroll a page up",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+PageUp", "Shift+PageUp"],
    },
    ActionSpec {
        action: Action::ScrollPageDown,
        id: "scroll_page_down",
        label: "Scroll a page down",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+PageDown", "Shift+PageDown"],
    },
    ActionSpec {
        action: Action::ScrollUp,
        id: "scroll_up",
        label: "Scroll a line up",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+Up"],
    },
    ActionSpec {
        action: Action::ScrollDown,
        id: "scroll_down",
        label: "Scroll a line down",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+Down"],
    },
    ActionSpec {
        action: Action::ScrollTop,
        id: "scroll_top",
        label: "Scroll to top",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+Home"],
    },
    ActionSpec {
        action: Action::ScrollBottom,
        id: "scroll_bottom",
        label: "Scroll to bottom",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+End"],
    },
    ActionSpec {
        action: Action::PreviousPrompt,
        id: "previous_prompt",
        label: "Previous prompt",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+Z", "Ctrl+Up"],
    },
    ActionSpec {
        action: Action::NextPrompt,
        id: "next_prompt",
        label: "Next prompt",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+X", "Ctrl+Down"],
    },
    ActionSpec {
        action: Action::CopyOutput,
        id: "copy_output",
        label: "Copy last command output",
        section: "Scrolling and prompts",
        defaults: &["Ctrl+Shift+G"],
    },
    ActionSpec {
        action: Action::ToggleSidebar,
        id: "toggle_sidebar",
        label: "Toggle folder panel",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+B"],
    },
    ActionSpec {
        action: Action::FontIncrease,
        id: "font_increase",
        label: "Increase font size",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+Equals"],
    },
    ActionSpec {
        action: Action::FontDecrease,
        id: "font_decrease",
        label: "Decrease font size",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+Minus"],
    },
    ActionSpec {
        action: Action::FontReset,
        id: "font_reset",
        label: "Reset font size",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+Backspace"],
    },
    ActionSpec {
        action: Action::NewWindow,
        id: "new_window",
        label: "New window",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+N"],
    },
    ActionSpec {
        action: Action::NextProfile,
        id: "next_profile",
        label: "Next profile",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+P"],
    },
    ActionSpec {
        action: Action::ToggleSettings,
        id: "toggle_settings",
        label: "Appearance settings",
        section: "Window and appearance",
        defaults: &[],
    },
    ActionSpec {
        action: Action::EditConfig,
        id: "edit_config",
        label: "Edit config file",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+F2"],
    },
    ActionSpec {
        action: Action::ReloadConfig,
        id: "reload_config",
        label: "Reload config file",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+F5"],
    },
    ActionSpec {
        action: Action::ToggleShortcuts,
        id: "toggle_shortcuts",
        label: "Keyboard shortcuts",
        section: "Window and appearance",
        defaults: &["Ctrl+Shift+Slash"],
    },
    ActionSpec { action: Action::GoToTab(1), id: "go_to_tab_1", label: "Go to tab 1", section: "Go to tab", defaults: &["Alt+1"] },
    ActionSpec { action: Action::GoToTab(2), id: "go_to_tab_2", label: "Go to tab 2", section: "Go to tab", defaults: &["Alt+2"] },
    ActionSpec { action: Action::GoToTab(3), id: "go_to_tab_3", label: "Go to tab 3", section: "Go to tab", defaults: &["Alt+3"] },
    ActionSpec { action: Action::GoToTab(4), id: "go_to_tab_4", label: "Go to tab 4", section: "Go to tab", defaults: &["Alt+4"] },
    ActionSpec { action: Action::GoToTab(5), id: "go_to_tab_5", label: "Go to tab 5", section: "Go to tab", defaults: &["Alt+5"] },
    ActionSpec { action: Action::GoToTab(6), id: "go_to_tab_6", label: "Go to tab 6", section: "Go to tab", defaults: &["Alt+6"] },
    ActionSpec { action: Action::GoToTab(7), id: "go_to_tab_7", label: "Go to tab 7", section: "Go to tab", defaults: &["Alt+7"] },
    ActionSpec { action: Action::GoToTab(8), id: "go_to_tab_8", label: "Go to tab 8", section: "Go to tab", defaults: &["Alt+8"] },
    ActionSpec { action: Action::GoToTab(9), id: "go_to_tab_9", label: "Go to last tab", section: "Go to tab", defaults: &["Alt+9"] },
    ActionSpec {
        action: Action::ProfileTab(1),
        id: "profile_tab_1",
        label: "New tab with Default profile",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+1"],
    },
    ActionSpec {
        action: Action::ProfileTab(2),
        id: "profile_tab_2",
        label: "New tab with profile 2",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+2"],
    },
    ActionSpec {
        action: Action::ProfileTab(3),
        id: "profile_tab_3",
        label: "New tab with profile 3",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+3"],
    },
    ActionSpec {
        action: Action::ProfileTab(4),
        id: "profile_tab_4",
        label: "New tab with profile 4",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+4"],
    },
    ActionSpec {
        action: Action::ProfileTab(5),
        id: "profile_tab_5",
        label: "New tab with profile 5",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+5"],
    },
    ActionSpec {
        action: Action::ProfileTab(6),
        id: "profile_tab_6",
        label: "New tab with profile 6",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+6"],
    },
    ActionSpec {
        action: Action::ProfileTab(7),
        id: "profile_tab_7",
        label: "New tab with profile 7",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+7"],
    },
    ActionSpec {
        action: Action::ProfileTab(8),
        id: "profile_tab_8",
        label: "New tab with profile 8",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+8"],
    },
    ActionSpec {
        action: Action::ProfileTab(9),
        id: "profile_tab_9",
        label: "New tab with profile 9",
        section: "Tabs with profiles",
        defaults: &["Ctrl+Shift+9"],
    },
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chord {
    pub key: String,
    pub modifiers: ModifiersState,
}

impl Chord {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut modifiers = ModifiersState::empty();
        let mut key = None;
        for part in text.split('+').map(str::trim) {
            let modifier = match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => Some(ModifiersState::CONTROL),
                "shift" => Some(ModifiersState::SHIFT),
                "alt" | "option" => Some(ModifiersState::ALT),
                "super" | "cmd" | "command" | "win" => Some(ModifiersState::SUPER),
                _ => None,
            };
            if let Some(modifier) = modifier {
                if modifiers.contains(modifier) {
                    return Err(format!("Repeated modifier in {text:?}"));
                }
                modifiers |= modifier;
            } else if key.is_none() {
                key = canonical_key(part);
                if key.is_none() {
                    return Err(format!("Unknown key {part:?}; use names such as Equals or PageUp"));
                }
            } else {
                return Err(format!("Expected one key in {text:?}"));
            }
        }
        let key = key.ok_or_else(|| format!("Missing key in {text:?}"))?;
        if key == "Escape" {
            return Err("Escape is reserved for canceling edits and closing panels".into());
        }
        let function_key = key.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()).is_some();
        if modifiers.is_empty() && !function_key {
            return Err("Use a modifier (Ctrl, Shift, Alt or Super), or an F1-F24 key".into());
        }
        Ok(Self { key, modifiers })
    }

    /// Uses logical keys without modifiers, matching the existing keyboard behavior.
    pub fn from_key(key: &Key, modifiers: ModifiersState) -> Option<Self> {
        let name = match key {
            Key::Character(c) => canonical_key(c)?,
            Key::Named(named) => canonical_key(&format!("{named:?}"))?,
            _ => return None,
        };
        Some(Self { key: name, modifiers })
    }

    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        for (modifier, name) in [
            (ModifiersState::CONTROL, "Ctrl"),
            (ModifiersState::SHIFT, "Shift"),
            (ModifiersState::ALT, "Alt"),
            (ModifiersState::SUPER, "Super"),
        ] {
            if self.modifiers.contains(modifier) {
                parts.push(name.to_string());
            }
        }
        parts.push(self.key.clone());
        parts.join("+")
    }

    pub fn allowed_in_alt_screen(&self) -> bool {
        // Keep Shift+scroll/paste and Ctrl+arrow available to full-screen applications.
        !((self.modifiers == ModifiersState::SHIFT && matches!(self.key.as_str(), "PageUp" | "PageDown" | "Insert"))
            || (self.modifiers == ModifiersState::CONTROL && matches!(self.key.as_str(), "Up" | "Down")))
    }
}

fn canonical_key(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let named = match lower.as_str() {
        "arrowup" | "up" => "Up",
        "arrowdown" | "down" => "Down",
        "arrowleft" | "left" => "Left",
        "arrowright" | "right" => "Right",
        "pageup" | "pgup" => "PageUp",
        "pagedown" | "pgdn" => "PageDown",
        "enter" | "return" => "Enter",
        "tab" => "Tab",
        "backspace" => "Backspace",
        "delete" | "del" => "Delete",
        "insert" | "ins" => "Insert",
        "home" => "Home",
        "end" => "End",
        "escape" | "esc" => "Escape",
        "space" | " " => "Space",
        "equals" | "plus" | "=" | "+" => "Equals",
        "minus" | "-" | "_" => "Minus",
        "period" | "." | ">" => "Period",
        "comma" | "," | "<" => "Comma",
        "slash" | "/" | "?" => "Slash",
        "backslash" | "\\" | "|" => "Backslash",
        "leftbracket" | "[" | "{" => "LeftBracket",
        "rightbracket" | "]" | "}" => "RightBracket",
        "semicolon" | ";" | ":" => "Semicolon",
        "quote" | "'" | "\"" => "Quote",
        "backquote" | "`" | "~" => "Backquote",
        _ => {
            if let Some(number) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok())
                && (1..=24).contains(&number)
            {
                return Some(format!("F{number}"));
            }
            if lower.chars().count() == 1 && lower.chars().all(|c| c.is_alphanumeric()) {
                return Some(lower.to_uppercase());
            }
            return None;
        },
    };
    Some(named.to_string())
}

#[derive(Debug, Clone)]
pub struct Binding {
    pub action: Action,
    pub chord: Chord,
}

/// Resolve overrides against defaults, rejecting unknown actions and ambiguous bindings.
pub fn resolve(overrides: &Overrides) -> Result<Vec<Binding>, String> {
    for id in overrides.keys() {
        if !ACTIONS.iter().any(|spec| spec.id == id) {
            return Err(format!("Unknown shortcut action {id:?}"));
        }
    }
    let mut bindings = Vec::new();
    let mut used = HashMap::new();
    for spec in ACTIONS {
        let keys: Vec<&str> = match overrides.get(spec.id) {
            Some(keys) => keys.iter().map(String::as_str).collect(),
            None => spec.defaults.to_vec(),
        };
        for key in keys {
            let chord = Chord::parse(key).map_err(|err| format!("{}: {err}", spec.id))?;
            if let Some(previous) = used.insert(chord.clone(), spec.id) {
                let label = ACTIONS.iter().find(|a| a.id == previous).map_or(previous, |a| a.label);
                return Err(format!("{} is assigned to both {label} and {}", chord.label(), spec.label));
            }
            bindings.push(Binding { action: spec.action, chord });
        }
    }
    Ok(bindings)
}

pub fn labels(bindings: &[Binding], action: Action) -> String {
    let labels: Vec<String> = bindings.iter().filter(|b| b.action == action).map(|b| b.chord.label()).collect();
    if labels.is_empty() { "Unassigned".into() } else { labels.join(" / ") }
}

pub fn matching_action(bindings: &[Binding], key: &Key, modifiers: ModifiersState, alt_screen: bool) -> Option<Action> {
    let chord = Chord::from_key(key, modifiers)?;
    bindings.iter().find(|b| b.chord == chord && (!alt_screen || chord.allowed_in_alt_screen())).map(|b| b.action)
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::NamedKey;

    #[test]
    fn aliases_and_modifier_order_match_events() {
        let chord = Chord::parse("shift + control + pgup").unwrap();
        assert_eq!(chord.label(), "Ctrl+Shift+PageUp");
        assert_eq!(Some(chord), Chord::from_key(&Key::Named(NamedKey::PageUp), ModifiersState::CONTROL | ModifiersState::SHIFT));
        assert_eq!(
            Chord::parse("Ctrl+Shift+Equals").unwrap(),
            Chord::from_key(&Key::Character("+".into()), ModifiersState::CONTROL | ModifiersState::SHIFT).unwrap()
        );
        for invalid in ["Ctrl", "Ctrl+Ctrl+T", "Ctrl+Bogus", "Ctrl+T+X", "T", "F", "Escape", "Ctrl+Escape", "Ctrl++"] {
            assert!(Chord::parse(invalid).is_err(), "{invalid}");
        }
        assert!(Chord::parse("F12").is_ok());
        assert!(Chord::parse("F25").is_err());
    }

    #[test]
    fn remapping_releases_old_keys_and_disabling_passes_them_through() {
        let mut overrides = Overrides::new();
        overrides.insert("new_tab".into(), vec!["Ctrl+Alt+T".into()]);
        overrides.insert("copy".into(), vec![]);
        let bindings = resolve(&overrides).unwrap();
        let key = Key::Character("t".into());
        assert_eq!(matching_action(&bindings, &key, ModifiersState::CONTROL | ModifiersState::ALT, false), Some(Action::NewTab));
        assert_eq!(matching_action(&bindings, &key, ModifiersState::CONTROL | ModifiersState::SHIFT, false), None);
        assert!(!bindings.iter().any(|b| b.action == Action::Copy));
    }

    #[test]
    fn conflicts_include_defaults_and_aliases() {
        let mut overrides = Overrides::new();
        overrides.insert("new_tab".into(), vec!["shift+control+c".into()]);
        let error = resolve(&overrides).unwrap_err();
        assert!(error.contains("assigned to both") && error.contains("New tab") && error.contains("Copy selection"));
        overrides.insert("copy".into(), vec![]);
        assert!(resolve(&overrides).is_ok());
        overrides.insert("unknown".into(), vec![]);
        assert!(resolve(&overrides).is_err());
    }

    #[test]
    fn defaults_preserve_full_screen_and_tab_shortcuts() {
        let bindings = resolve(&Overrides::new()).unwrap();
        assert_eq!(matching_action(&bindings, &Key::Named(NamedKey::PageUp), ModifiersState::SHIFT, true), None);
        assert_eq!(
            matching_action(&bindings, &Key::Named(NamedKey::PageUp), ModifiersState::CONTROL | ModifiersState::SHIFT, true),
            Some(Action::ScrollPageUp)
        );
        assert_eq!(matching_action(&bindings, &Key::Character("9".into()), ModifiersState::ALT, false), Some(Action::GoToTab(9)));
    }
}
