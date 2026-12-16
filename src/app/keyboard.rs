//! Configurable shortcut dispatch and the visual shortcut editor.

use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::{ClipboardType, TermMode};
use winit::event::KeyEvent;
use winit::keyboard::{Key, NamedKey};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;

use super::App;
use super::helpers::spawn_detached;
use crate::config;
use crate::layout::Axis;
use crate::shortcuts::{self, ACTIONS, Action, Chord};

impl App {
    pub(super) fn handle_shortcut(&mut self, event: &KeyEvent) -> bool {
        let key = event.key_without_modifiers();
        if self.modifiers.is_empty() && key == Key::Named(NamedKey::Escape) && self.close_popup_on_escape() {
            return true;
        }
        let alt_screen = self.focused_pane().is_some_and(|p| p.state.lock().term.mode().contains(TermMode::ALT_SCREEN));
        let Some(action) = shortcuts::matching_action(&self.config.bindings, &key, self.modifiers, alt_screen) else { return false };
        self.run_shortcut(action)
    }

    fn run_shortcut(&mut self, action: Action) -> bool {
        match action {
            Action::Copy => {
                if self.copy_selection(ClipboardType::Clipboard) {
                    self.show_toast("Copied");
                }
            },
            Action::Paste => self.paste(ClipboardType::Clipboard),
            Action::PasteSelection => self.paste(ClipboardType::Selection),
            Action::NewTab => self.new_tab(),
            Action::CloseTab => self.close_tab(self.active),
            Action::ClosePane => {
                if let Some(id) = self.focused_pane_id() {
                    self.close_pane(id);
                }
            },
            Action::NewWindow => self.open_new_window(),
            Action::NextProfile => self.cycle_profile(),
            Action::NextPane => self.cycle_pane(1),
            Action::PreviousPane => self.cycle_pane(-1),
            Action::MoveTabRight => self.move_tab(1),
            Action::MoveTabLeft => self.move_tab(-1),
            Action::PreviousPrompt => self.jump_prompt(-1),
            Action::NextPrompt => self.jump_prompt(1),
            Action::CopyOutput => {
                if let Some(id) = self.focused_pane_id() {
                    self.copy_block_output(id, None);
                }
            },
            Action::ToggleSidebar => {
                self.sidebar.visible = !self.sidebar.visible;
                self.relayout();
                self.focus_changed();
            },
            Action::FontIncrease => self.change_font_size(self.font_size + 1.0),
            Action::FontDecrease => self.change_font_size(self.font_size - 1.0),
            Action::FontReset => self.change_font_size(self.config.font.size),
            Action::Split => self.split(None),
            Action::SplitHorizontal => self.split(Some(Axis::Horizontal)),
            Action::SplitVertical => self.split(Some(Axis::Vertical)),
            Action::ToggleShortcuts => self.toggle_shortcuts(),
            Action::ToggleSettings => self.toggle_settings(),
            Action::NextTab => self.activate_tab((self.active + 1) % self.tabs.len().max(1)),
            Action::PreviousTab => {
                let n = self.tabs.len().max(1);
                self.activate_tab((self.active + n - 1) % n);
            },
            Action::ScrollUp => self.scroll_focused(Scroll::Delta(1)),
            Action::ScrollDown => self.scroll_focused(Scroll::Delta(-1)),
            Action::ScrollPageUp => self.scroll_focused(Scroll::PageUp),
            Action::ScrollPageDown => self.scroll_focused(Scroll::PageDown),
            Action::ScrollTop => self.scroll_focused(Scroll::Top),
            Action::ScrollBottom => self.scroll_focused(Scroll::Bottom),
            Action::ReloadConfig => self.reload_config(),
            Action::EditConfig => self.edit_config(),
            Action::GoToTab(d) => {
                let index = if d == 9 { self.tabs.len().saturating_sub(1) } else { d as usize - 1 };
                if self.tabs.len() <= 1 || index >= self.tabs.len() {
                    return false;
                }
                self.activate_tab(index);
            },
            Action::ProfileTab(d) => match self.menu_profile(d as usize - 1) {
                Some(name) => self.new_tab_with(Some(name)),
                None => self.show_toast(format!("No profile {d}")),
            },
        }
        true
    }

    /// Escape closes the profile menu, else the appearance panel, else the shortcuts panel.
    /// Returns false when none of them was open.
    fn close_popup_on_escape(&mut self) -> bool {
        if self.profile_menu.open {
            self.profile_menu.open = false;
            self.request_redraw();
            return true;
        }
        if self.settings.open {
            self.toggle_settings();
            return true;
        }
        if self.shortcuts.open {
            self.toggle_shortcuts();
            return true;
        }
        false
    }

    /// Start another alphaterm window.
    fn open_new_window(&self) {
        if let Ok(exe) = std::env::current_exe() {
            // A window opened with --profile passes it on; otherwise the new window
            // starts with the default profile, which is this one.
            let args: Vec<&std::ffi::OsStr> = match &self.profile_pin {
                Some(p) => vec!["--profile".as_ref(), p.as_ref()],
                None => Vec::new(),
            };
            spawn_detached(exe.as_os_str().to_str().unwrap_or("alphaterm"), &args);
        }
    }

    pub fn toggle_shortcuts(&mut self) {
        self.shortcuts.open = !self.shortcuts.open;
        self.shortcuts.recording = None;
        self.shortcuts.message = None;
        if self.shortcuts.open {
            self.settings.open = false;
        }
        self.shortcuts.scroll = 0.0;
        self.request_redraw();
    }
}

impl App {
    pub(super) fn start_shortcut_recording(&mut self, index: usize) {
        if index >= ACTIONS.len() {
            return;
        }
        self.shortcuts.recording = Some(index);
        self.shortcuts.message = None;
        self.request_redraw();
    }

    /// Capture before normal dispatch: no recorded key is sent to a terminal pane.
    pub(super) fn record_shortcut(&mut self, event: &KeyEvent) {
        let Some(index) = self.shortcuts.recording else { return };
        let key = event.key_without_modifiers();
        if key == Key::Named(NamedKey::Escape) {
            self.shortcuts.swallowed_key = Some(key);
            self.shortcuts.recording = None;
            self.shortcuts.message = None;
            self.request_redraw();
            return;
        }
        // Ignore modifier-only events so Ctrl+Shift+T can be recorded naturally.
        if matches!(
            key,
            Key::Named(NamedKey::Control | NamedKey::Shift | NamedKey::Alt | NamedKey::Super | NamedKey::Meta | NamedKey::AltGraph)
        ) {
            return;
        }
        let result = Chord::from_key(&key, self.modifiers)
            .ok_or_else(|| "That key is not supported; try another combination".to_string())
            .and_then(|chord| Chord::parse(&chord.label()));
        self.shortcuts.swallowed_key = Some(key);
        match result {
            Ok(chord) => self.save_shortcut(index, vec![chord.label()]),
            Err(err) => {
                self.shortcuts.message = Some(err);
                self.request_redraw();
            },
        }
    }

    /// Validate the whole effective map before writing, including inherited/default bindings.
    pub(super) fn save_shortcut(&mut self, index: usize, keys: Vec<String>) {
        let Some(spec) = ACTIONS.get(index) else { return };
        let mut overrides = self.config.keybindings.clone();
        overrides.insert(spec.id.to_string(), keys.clone());
        if let Err(err) = shortcuts::resolve(&overrides) {
            self.shortcuts.message = Some(err);
            self.request_redraw();
            return;
        }
        self.config_watch.ignore_own_save();
        match config::save_keybinding(&self.config.profile, spec.id, keys) {
            Ok(()) => {
                self.shortcuts.recording = None;
                self.shortcuts.message = Some(format!("Saved: {}", spec.label));
                self.reload_active_profile();
            },
            Err(err) => self.shortcuts.message = Some(format!("Could not save shortcut: {err}")),
        }
        self.request_redraw();
    }

    pub(super) fn reset_shortcut(&mut self, index: usize) {
        if let Some(spec) = ACTIONS.get(index) {
            self.save_shortcut(index, spec.defaults.iter().map(|s| s.to_string()).collect());
        }
    }
}
