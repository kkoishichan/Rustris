use std::io;

use crossterm::event::KeyCode;

use super::console::Console;
use crate::audio::{Channel, Sfx};
use crate::game::{GameMode, Setting, Settings};
use crate::render::{Panel, text};

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Setting(Setting),
    Sound(Channel),
    Back,
}

/// Runs the settings menu and returns the resulting settings.
///
/// During a game only the sound can be changed. That is also true for versus mode, because every
/// match uses the default settings.
pub fn run(
    console: &mut Console,
    mode: GameMode,
    current: Settings,
    in_game: bool,
) -> io::Result<Settings> {
    let locked = in_game || mode == GameMode::Versus;
    let mut settings = current;
    let mut cursor = match Setting::for_mode(mode).next() {
        Some(first) if !locked => Item::Setting(first),
        _ => Item::Sound(Channel::Bgm),
    };
    loop {
        let shown = match mode {
            GameMode::Versus => Settings::default(),
            _ => settings,
        };
        let mut menu = Panel::new("SETTINGS");
        for setting in Setting::for_mode(mode) {
            let (name, value) = text::setting(setting, &shown);
            menu = if locked {
                menu.muted(&text::fixed(name, &value))
            } else {
                menu.item(Item::Setting(setting), &text::choice(name, &value))
            };
        }
        let about = match cursor {
            Item::Setting(setting) => text::about_setting(setting),
            Item::Sound(_) if !console.audio.has_device() => "No sound device",
            Item::Sound(Channel::Bgm) => "Music",
            Item::Sound(Channel::Sfx) => "Sound effects",
            Item::Back => "",
        };
        let menu = console
            .add_sound_switches(menu.blank(), Item::Sound)
            .blank()
            .item(Item::Back, "Back")
            .blank()
            .muted(about)
            .keys("↑↓ Select   ←→ Change   Esc Back");
        // Moving the cursor changes the explanation, so `ask` would not do.
        let Some(answer) = console.poll(&menu, &mut cursor, None)? else {
            continue;
        };
        match answer {
            (KeyCode::Esc, _) | (KeyCode::Enter, Item::Back) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(settings);
            }
            (KeyCode::Enter | KeyCode::Left | KeyCode::Right, Item::Sound(channel)) => {
                console.audio.toggle(channel);
            }
            (key, Item::Setting(setting))
                if matches!(key, KeyCode::Left | KeyCode::Right)
                    || key == KeyCode::Enter && setting.is_switch() =>
            {
                setting.adjust(&mut settings, key != KeyCode::Left);
                console.audio.play(Sfx::MenuMove);
            }
            _ => {}
        }
    }
}
