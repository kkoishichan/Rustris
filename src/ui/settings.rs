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
    Advanced,
    Restore,
    /// The last item of every page.
    Back,
}

/// Runs the settings menu for games in `mode`.
pub fn run(console: &mut Console, mode: GameMode, settings: &mut Settings) -> io::Result<()> {
    if mode == GameMode::Versus {
        return run_personal(console, ["All matches use", "the default rules"], settings);
    }
    run_page(console, settings, |console, settings| {
        let page = add_settings(Panel::new("SETTINGS"), Setting::for_mode(mode), settings);
        let mut details = Setting::RULES.iter().chain(Setting::HANDLING);
        let is_changed = details.any(|setting| changed_from(*setting, settings).is_some());
        console
            .add_sound_switches(page.blank(), Item::Sound)
            .blank()
            .item(Item::Advanced, &marked("Advanced", is_changed))
    })
}

/// The settings menu during a game.
pub fn run_in_game(console: &mut Console, settings: &mut Settings) -> io::Result<()> {
    run_personal(console, ["Rules are fixed", "during a game"], settings)
}

/// The finer points of the rules, and how to control the game.
fn run_advanced(console: &mut Console, settings: &mut Settings) -> io::Result<()> {
    run_page(console, settings, |console, settings| {
        let page = add_settings(Panel::new("ADVANCED"), Setting::RULES, settings);
        add_handling(page.blank(), console.terminal.follows_keys(), settings)
            .blank()
            .item(Item::Restore, "Restore defaults")
            .blank()
    })
}

/// What players can choose for themselves even when the rules are fixed, for the given reason.
fn run_personal(
    console: &mut Console,
    reason: [&str; 2],
    settings: &mut Settings,
) -> io::Result<()> {
    run_page(console, settings, |console, settings| {
        let page = Panel::new("SETTINGS").muted(reason[0]).muted(reason[1]);
        let page = console.add_sound_switches(page.blank(), Item::Sound);
        add_handling(page.blank(), console.terminal.follows_keys(), settings).blank()
    })
}

/// Shows a page until the player leaves it. What `build` returns only lacks "Back" and, below that,
/// the explanation of the item that the cursor is on.
fn run_page(
    console: &mut Console,
    settings: &mut Settings,
    build: impl Fn(&Console, &Settings) -> Panel<Item>,
) -> io::Result<()> {
    let mut cursor = None;
    loop {
        let page = build(console, settings).item(Item::Back, "Back");
        // Below the last item comes the first one.
        let cursor = cursor.get_or_insert(page.below(Item::Back));
        let [first, second] = about(
            *cursor,
            console.audio.has_device(),
            console.terminal.follows_keys(),
        );
        let default = match *cursor {
            Item::Setting(setting) => changed_from(setting, settings),
            _ => None,
        };
        let default = default.map_or(String::new(), |value| format!("Default {value}"));
        let page = page
            .blank()
            // Even if they are empty. The page would move up and down with the cursor otherwise.
            .muted(first)
            .muted(second)
            .muted(&default)
            .keys("↑↓ Select  ←→ Change  Enter Confirm  Esc Back");
        // Moving the cursor changes the explanation, so `ask` would not do.
        let Some((key, item)) = console.poll(&page, cursor, None)? else {
            continue;
        };
        match (key, item) {
            (KeyCode::Esc, _) | (KeyCode::Enter, Item::Back) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(());
            }
            (KeyCode::Enter, Item::Advanced) => {
                console.audio.play(Sfx::MenuSelect);
                run_advanced(console, settings)?;
            }
            (KeyCode::Enter, Item::Restore) => {
                console.audio.play(Sfx::MenuSelect);
                settings.restore_details();
            }
            (KeyCode::Enter, Item::Setting(setting)) if !setting.is_switch() => {}
            (KeyCode::Enter | KeyCode::Left | KeyCode::Right, Item::Setting(setting)) => {
                let before = *settings;
                setting.adjust(settings, key != KeyCode::Left);
                if *settings != before {
                    console.audio.play(Sfx::MenuMove);
                }
            }
            (KeyCode::Enter | KeyCode::Left | KeyCode::Right, Item::Sound(channel)) => {
                console.audio.toggle(channel);
            }
            _ => {}
        }
    }
}

fn add_settings(mut page: Panel<Item>, settings: &[Setting], values: &Settings) -> Panel<Item> {
    for &setting in settings {
        let (name, value) = text::setting(setting, values);
        let name = marked(name, changed_from(setting, values).is_some());
        page = page.item(Item::Setting(setting), &text::choice(&name, &value));
    }
    page
}

/// Adds what held keys do, as far as the terminal lets the game decide that.
fn add_handling(page: Panel<Item>, follows_keys: bool, values: &Settings) -> Panel<Item> {
    if follows_keys {
        return add_settings(page, Setting::HANDLING, values);
    }
    // As many lines as there are settings missing, so that nothing moves if the first release only
    // comes while the page is open.
    let page = page.muted("Your system sets").muted("DAS and ARR here");
    // Soft drop can still go all the way with every press of the key.
    add_settings(page, &[Setting::DropStep], values)
}

/// What an item is for, in two lines. That can depend on what the system has to offer.
fn about(item: Item, has_device: bool, follows_keys: bool) -> [&'static str; 2] {
    match item {
        Item::Setting(Setting::DropStep) if !follows_keys => {
            ["0: down at once,", "else: system speed"]
        }
        Item::Setting(setting) => text::about_setting(setting),
        Item::Sound(_) if !has_device => ["No sound device", ""],
        Item::Sound(Channel::Bgm) => ["Music", ""],
        Item::Sound(Channel::Sfx) => ["Sound effects", ""],
        Item::Advanced => ["Lock delay, turns,", "DAS, ARR and more"],
        Item::Restore => ["Undo all changes", "on this page"],
        Item::Back => ["Changes are kept", "until you quit"],
    }
}

/// The default value of a setting, if it has been changed.
fn changed_from(setting: Setting, settings: &Settings) -> Option<String> {
    let [value, default] =
        [settings, &Settings::default()].map(|settings| text::setting(setting, settings).1);
    (value != default).then_some(default)
}

/// Marks the name of something that has been changed.
fn marked(name: &str, is_changed: bool) -> String {
    let mark = if is_changed { "*" } else { "" };
    format!("{name}{mark}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::Frame;

    #[test]
    fn every_setting_changes_and_marks_its_own_line() {
        for mode in GameMode::ALL {
            let all = [Setting::for_mode(mode), Setting::RULES, Setting::HANDLING].concat();
            let marked_lines = |settings: &Settings| {
                let mut frame = Frame::default();
                add_settings(Panel::new(""), &all, settings).draw(&mut frame, Item::Back);
                let marked = frame.lines().filter(|line| line.contains('*'));
                marked.map(str::to_string).collect::<Vec<_>>()
            };
            assert!(marked_lines(&Settings::default()).is_empty());
            for &setting in &all {
                let mut settings = Settings::default();
                setting.adjust(&mut settings, true);
                if settings == Settings::default() {
                    // That was the highest value.
                    setting.adjust(&mut settings, false);
                }
                let (name, value) = text::setting(setting, &settings);
                let line = text::choice(&format!("{name}*"), &value);
                let marked = marked_lines(&settings);
                assert_eq!(marked.len(), 1, "{setting:?}: {marked:?}");
                assert!(marked[0].contains(&line), "{setting:?}: {marked:?}");
                let default = text::setting(setting, &Settings::default()).1;
                assert_eq!(changed_from(setting, &settings), Some(default));
            }
        }
    }

    #[test]
    fn explanations_do_not_touch_the_box() {
        for item in [
            Item::Setting(Setting::DropStep),
            Item::Sound(Channel::Bgm),
            Item::Sound(Channel::Sfx),
            Item::Advanced,
            Item::Restore,
            Item::Back,
        ] {
            for is_equipped in [true, false] {
                let lines = about(item, is_equipped, is_equipped);
                // The box is 20 columns wide.
                assert!(lines.iter().all(|line| line.len() <= 18));
            }
        }
    }

    #[test]
    fn handling_starts_with_what_the_terminal_lets_the_game_decide() {
        for (follows_keys, first) in [(true, Setting::SlideDelay), (false, Setting::DropStep)] {
            let page = Panel::new("").item(Item::Back, "Back");
            let page = add_handling(page, follows_keys, &Settings::default());
            assert!(page.below(Item::Back) == Item::Setting(first));
        }
    }
}
