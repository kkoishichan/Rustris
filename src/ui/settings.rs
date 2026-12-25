use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::console::{Console, add_sound_switches};
use crate::audio::{Channel, Sfx};
use crate::game::{GameMode, Handling, Setting, Settings};
use crate::render::{Panel, Screen, Value, text};
use crate::storage::Style;

/// Changes are saved once the player has paused for this long. A key that is being held makes one after
/// the other.
const SAVE_DELAY: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Setting(Setting),
    Style,
    Sound(Channel),
    Advanced,
    Restore(Scope),
    /// Takes the place of `Restore` until something else is changed.
    Undo,
    /// The last item of every page.
    Back,
}

/// What "Restore defaults" applies to.
#[derive(Clone, Copy, PartialEq)]
enum Scope {
    /// The settings of all modes. Look and sound are a matter of time and place.
    Everything,
    /// The advanced page.
    Details,
    Handling,
}

impl Scope {
    fn restore(self, settings: &mut Settings) {
        match self {
            Self::Everything => *settings = Settings::default(),
            Self::Details => settings.restore_details(),
            Self::Handling => settings.handling = Handling::default(),
        }
    }
}

/// Restores the defaults and, right after that, the settings from before.
struct Restorer {
    scope: Scope,
    /// The settings before and after the defaults were restored.
    change: Option<[Settings; 2]>,
}

impl Restorer {
    fn new(scope: Scope) -> Self {
        Self {
            scope,
            change: None,
        }
    }

    /// What it has to offer.
    fn item(&self, settings: &Settings) -> Item {
        match self.change {
            Some([_, after]) if after == *settings => Item::Undo,
            _ => Item::Restore(self.scope),
        }
    }

    /// Does what `item` says.
    fn apply(&mut self, settings: &mut Settings) {
        match self.change.take() {
            Some([before, after]) if after == *settings => *settings = before,
            _ => {
                let before = *settings;
                self.scope.restore(settings);
                self.change = (*settings != before).then_some([before, *settings]);
            }
        }
    }
}

/// Runs the settings menu for games in `mode`.
pub fn run(console: &mut Console, mode: GameMode) -> io::Result<()> {
    if mode == GameMode::Versus {
        let reason = ["All matches use", "the default rules"];
        return run_personal(console, mode, None, reason);
    }
    run_page(console, mode, None, Scope::Everything, |console| {
        let settings = &console.settings;
        let page = add_settings(Panel::new("SETTINGS"), Setting::for_mode(mode), settings);
        let mut details = Setting::RULES.iter().chain(Setting::HANDLING);
        let is_changed = details.any(|setting| !setting.is_default(settings));
        add_look_and_sound(page.blank(), console)
            .blank()
            .item(Item::Advanced, &marked("Advanced", is_changed))
    })
}

/// The settings menu during a game that has reached this level.
pub fn run_in_game(console: &mut Console, mode: GameMode, level: u32) -> io::Result<()> {
    let reason = ["Rules are fixed", "during a game"];
    run_personal(console, mode, Some(level), reason)
}

/// The finer points of the rules, and how to control the game.
fn run_advanced(console: &mut Console, mode: GameMode) -> io::Result<()> {
    run_page(console, mode, None, Scope::Details, |console| {
        let settings = &console.settings;
        let page = add_settings(Panel::new("ADVANCED"), Setting::RULES, settings);
        add_handling(page.blank(), console.terminal.follows_keys(), settings).blank()
    })
}

/// What players can choose for themselves even when the rules are fixed, for the given reason.
fn run_personal(
    console: &mut Console,
    mode: GameMode,
    level: Option<u32>,
    reason: [&str; 2],
) -> io::Result<()> {
    run_page(console, mode, level, Scope::Handling, |console| {
        let page = Panel::new("SETTINGS").hint(reason);
        let page = add_look_and_sound(page.blank(), console);
        let follows_keys = console.terminal.follows_keys();
        add_handling(page.blank(), follows_keys, &console.settings).blank()
    })
}

/// Shows a page until the player leaves it. What `build` returns only lacks "Restore defaults", "Back"
/// and, below that, the explanation of the item that the cursor is on. `level` is that of the game that
/// is going on, if there is one.
fn run_page(
    console: &mut Console,
    mode: GameMode,
    level: Option<u32>,
    scope: Scope,
    build: impl Fn(&Console) -> Panel<Item>,
) -> io::Result<()> {
    let mut cursor = None;
    let mut restorer = Restorer::new(scope);
    let mut save_at = Instant::now() + SAVE_DELAY;
    loop {
        let restore = restorer.item(&console.settings);
        let label = if restore == Item::Undo {
            "Undo"
        } else {
            "Restore defaults"
        };
        let page = build(console).item(restore, label);
        let page = page.blank().item(Item::Back, "Back");
        // Below the last item comes the first one.
        let cursor = cursor.get_or_insert(page.below(Item::Back));
        let page =
            explain(page, *cursor, console).keys("↑↓ Select  ←→ Change  Enter Confirm  Esc Back");
        let level = level.unwrap_or(console.settings.level);
        let screen = |menu| Screen::Settings(mode, level, menu);
        let timeout = save_at.saturating_duration_since(Instant::now());
        // Moving the cursor changes the explanation, so `ask_on` would not do.
        let Some((key, item)) = console.poll(screen, &page, cursor, Some(timeout))? else {
            if Instant::now() >= save_at {
                save_at = Instant::now() + SAVE_DELAY;
                console.save_settings();
            }
            continue;
        };
        save_at = Instant::now() + SAVE_DELAY;
        match (key, item) {
            (KeyCode::Esc, _) | (KeyCode::Enter, Item::Back) => {
                console.audio.play(Sfx::MenuBack);
                console.save_settings();
                return Ok(());
            }
            (KeyCode::Enter, Item::Advanced) => {
                console.audio.play(Sfx::MenuSelect);
                run_advanced(console, mode)?;
            }
            (KeyCode::Enter, Item::Restore(_) | Item::Undo) => {
                console.audio.play(Sfx::MenuSelect);
                restorer.apply(&mut console.settings);
                *cursor = restorer.item(&console.settings);
            }
            (KeyCode::Enter, Item::Setting(setting)) if !setting.is_switch() => {}
            (KeyCode::Enter | KeyCode::Left | KeyCode::Right, Item::Setting(setting)) => {
                let before = console.settings;
                setting.adjust(&mut console.settings, key != KeyCode::Left);
                if console.settings != before {
                    console.audio.play(Sfx::MenuMove);
                }
            }
            (KeyCode::Enter | KeyCode::Left | KeyCode::Right, Item::Style) => {
                console.set_style(match console.style() {
                    Style::Classic => Style::Fancy,
                    Style::Fancy => Style::Classic,
                });
                // The whole window would flicker if the key was being held.
                console.settle_key(key);
                console.audio.play(Sfx::MenuMove);
            }
            (KeyCode::Enter | KeyCode::Left | KeyCode::Right, Item::Sound(channel)) => {
                console.audio.toggle(channel);
            }
            _ => {}
        }
    }
}

/// Adds what there is to say about an item. It always takes the same room, or the page would move up
/// and down with the cursor.
fn explain(page: Panel<Item>, item: Item, console: &Console) -> Panel<Item> {
    let about = about(
        item,
        console.audio.has_device(),
        console.terminal.follows_keys(),
        console.can_save(),
    );
    let page = page.blank().hint(about);
    if !console.can_save() {
        return page.alert("Could not save");
    }
    match item {
        Item::Setting(setting) if !setting.is_default(&console.settings) => {
            let (_, default) = text::setting(setting, &Settings::default());
            page.muted(&format!("Default {default}"))
        }
        _ => page.blank(),
    }
}

fn add_look_and_sound(page: Panel<Item>, console: &Console) -> Panel<Item> {
    let page = page.choice(Item::Style, "Style", style_value(console.style()));
    add_sound_switches(page, &console.audio, Item::Sound)
}

fn style_value(style: Style) -> Value {
    Value::OneOf(&["CLASSIC", "FANCY"], usize::from(style == Style::Fancy))
}

fn add_settings(mut page: Panel<Item>, settings: &[Setting], values: &Settings) -> Panel<Item> {
    for &setting in settings {
        let (_, value) = text::setting(setting, values);
        page = page.choice(Item::Setting(setting), &name(setting, values), value);
    }
    page
}

/// Adds what held keys do, as far as the terminal lets the game decide that.
fn add_handling(page: Panel<Item>, follows_keys: bool, values: &Settings) -> Panel<Item> {
    if follows_keys {
        return add_settings(page, Setting::HANDLING, values);
    }
    // In a narrow panel, that is as high as the two settings that are missing, so nothing moves if the
    // first release only comes while the page is open.
    let [das, arr] = [Setting::SlideDelay, Setting::SlideStep].map(|setting| name(setting, values));
    let page = page.hint(["Your system sets", &format!("{das} and {arr} here")]);
    // Soft drop can still go all the way with every press of the key.
    add_settings(page, &[Setting::DropStep], values)
}

/// What an item is for, in two lines. That can depend on what the system has to offer.
fn about(item: Item, has_device: bool, follows_keys: bool, can_save: bool) -> [&'static str; 2] {
    match item {
        Item::Setting(Setting::DropStep) if !follows_keys => {
            ["0: down at once,", "else: system speed"]
        }
        Item::Setting(setting) => text::about_setting(setting),
        Item::Style => ["FANCY needs 80x24", "or a larger window"],
        Item::Sound(_) if !has_device => ["No sound device", ""],
        Item::Sound(Channel::Bgm) => ["Music", ""],
        Item::Sound(Channel::Sfx) => ["Sound effects", ""],
        Item::Advanced => ["Lock delay, turns,", "DAS, ARR and more"],
        Item::Restore(Scope::Everything) => ["All modes, but not", "Style, BGM and SFX"],
        Item::Restore(Scope::Details) => ["Everything on", "this page"],
        Item::Restore(Scope::Handling) => ["DAS, ARR and Soft", ""],
        Item::Undo => ["Back to the values", "from before"],
        Item::Back if !can_save => ["Changes are kept", "until you quit"],
        Item::Back => ["Changes are kept", "for the next time"],
    }
}

/// The name of a setting, with a mark if it has been changed.
fn name(setting: Setting, values: &Settings) -> String {
    let (name, _) = text::setting(setting, values);
    marked(name, !setting.is_default(values))
}

fn marked(name: &str, is_changed: bool) -> String {
    let mark = if is_changed { "*" } else { "" };
    format!("{name}{mark}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::with_changed;
    use crate::render::Painter;
    use crate::storage::Style;
    use crate::terminal::Frame;

    /// What can be read on a page.
    fn shown(page: &Panel<Item>) -> Vec<String> {
        let mut frame = Frame::new((80, 30));
        let screen = Screen::Settings(GameMode::Marathon, 1, page.at(Item::Back));
        Painter::new(Style::Classic).draw(&mut frame, &screen, Duration::ZERO);
        frame.text()
    }

    #[test]
    fn every_setting_changes_and_marks_its_own_line() {
        for mode in GameMode::ALL {
            let all = [Setting::for_mode(mode), Setting::RULES, Setting::HANDLING].concat();
            let marked_lines = |settings: &Settings| {
                let mut lines = shown(&add_settings(Panel::new(""), &all, settings));
                lines.retain(|line| line.contains('*'));
                lines
            };
            assert!(marked_lines(&Settings::default()).is_empty());
            for &setting in &all {
                let settings = with_changed(setting);
                let (name, value) = text::setting(setting, &settings);
                let marked = marked_lines(&settings);
                assert_eq!(marked.len(), 1, "{setting:?}: {marked:?}");
                assert!(marked[0].contains(&format!("{name}*")), "{marked:?}");
                assert!(marked[0].contains(&format!(" {value} ")), "{marked:?}");
            }
        }
    }

    #[test]
    fn explanations_do_not_touch_the_box() {
        for item in [
            Item::Setting(Setting::DropStep),
            Item::Style,
            Item::Sound(Channel::Bgm),
            Item::Sound(Channel::Sfx),
            Item::Advanced,
            Item::Restore(Scope::Everything),
            Item::Restore(Scope::Details),
            Item::Restore(Scope::Handling),
            Item::Undo,
            Item::Back,
        ] {
            for is_equipped in [true, false] {
                let lines = about(item, is_equipped, is_equipped, is_equipped);
                // The box is 20 columns wide.
                assert!(lines.iter().all(|line| line.len() <= 18));
            }
        }
    }

    #[test]
    fn restoring_applies_to_what_it_says() {
        for setting in Setting::all() {
            let is_handling = Setting::HANDLING.contains(&setting);
            let is_detail = is_handling || Setting::RULES.contains(&setting);
            for (scope, applies) in [
                (Scope::Everything, true),
                (Scope::Details, is_detail),
                (Scope::Handling, is_handling),
            ] {
                let mut settings = with_changed(setting);
                scope.restore(&mut settings);
                assert_eq!(setting.is_default(&settings), applies, "{setting:?}");
            }
        }
    }

    #[test]
    fn restoring_can_be_undone_until_something_else_is_changed() {
        let before = with_changed(Setting::Level);
        let mut settings = before;
        let mut restorer = Restorer::new(Scope::Everything);
        let restore = Item::Restore(Scope::Everything);
        assert!(restorer.item(&settings) == restore);
        restorer.apply(&mut settings);
        assert_eq!(settings, Settings::default());
        assert!(restorer.item(&settings) == Item::Undo);
        assert!(restorer.item(&with_changed(Setting::Ghost)) == restore);

        restorer.apply(&mut settings);
        assert_eq!(settings, before);
        assert!(restorer.item(&settings) == restore);

        // Nothing to restore, so there is nothing to undo either.
        let mut settings = Settings::default();
        restorer.apply(&mut settings);
        assert_eq!(settings, Settings::default());
        assert!(restorer.item(&settings) == restore);
    }

    #[test]
    fn changes_are_marked_even_if_the_terminal_has_no_use_for_them() {
        let lines =
            |settings: &Settings| shown(&add_handling(Panel::new(""), false, settings)).concat();
        for (settings, expected) in [
            (Settings::default(), "DAS and ARR here"),
            (with_changed(Setting::SlideDelay), "DAS* and ARR here"),
            (with_changed(Setting::SlideStep), "DAS and ARR* here"),
        ] {
            assert!(lines(&settings).contains(expected), "{expected}");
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
