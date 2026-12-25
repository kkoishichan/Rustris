use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use super::console::{Console, add_sound_switches};
use crate::audio::{Audio, Channel, Sfx};
use crate::game::{GameMode, Handling, Setting, Settings};
use crate::render::{Panel, Screen, Value, has_room_for_fancy, text};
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

/// What "Reset" applies to.
#[derive(Clone, Copy, PartialEq)]
enum Scope {
    /// The settings of all modes. Look and sound are a matter of time and place.
    Everything,
    /// The advanced page.
    Details,
    Handling,
}

impl Scope {
    fn restore(self, settings: &mut Settings, follows_keys: bool) {
        let before = settings.handling;
        match self {
            Self::Everything => *settings = Settings::default(),
            Self::Details => settings.restore_details(),
            Self::Handling => settings.handling = Handling::default(),
        }
        // These pages do not show DAS and ARR then.
        if self != Self::Everything && !follows_keys {
            settings.handling = Handling {
                drop_step_ms: settings.handling.drop_step_ms,
                ..before
            };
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
    fn apply(&mut self, settings: &mut Settings, follows_keys: bool) {
        match self.change.take() {
            Some([before, after]) if after == *settings => *settings = before,
            _ => {
                let before = *settings;
                self.scope.restore(settings, follows_keys);
                self.change = (*settings != before).then_some([before, *settings]);
            }
        }
    }
}

/// The pages with settings.
#[derive(Clone, Copy)]
enum Page {
    /// The settings of a mode.
    Main(GameMode),
    /// The finer points of the rules, and how to control the game.
    Advanced,
    /// What players can choose for themselves even when the rules are fixed, for this reason.
    Personal([&'static str; 2]),
    /// The same if the rules also say what held keys do.
    LookAndSound([&'static str; 2]),
}

/// What is on them besides the settings themselves.
struct Facts<'a> {
    settings: &'a Settings,
    style: Style,
    /// Whether the window is large enough for every style.
    is_roomy: bool,
    audio: &'a Audio,
    has_device: bool,
    /// Whether the terminal tells when a key is released.
    follows_keys: bool,
    can_save: bool,
}

impl<'a> Facts<'a> {
    fn of(console: &'a Console) -> Self {
        Self {
            settings: &console.settings,
            style: console.style(),
            is_roomy: has_room_for_fancy(console.terminal.size()),
            audio: &console.audio,
            has_device: console.audio.has_device(),
            follows_keys: console.terminal.follows_keys(),
            can_save: console.can_save(),
        }
    }
}

impl Page {
    const FOR_A_MATCH: Self = Self::Personal(["All matches use", "the default rules"]);

    fn during_a_game(mode: GameMode) -> Self {
        let reason = ["Rules are fixed", "during a game"];
        match mode {
            GameMode::Classic => Self::LookAndSound(reason),
            _ => Self::Personal(reason),
        }
    }

    /// What can be restored there.
    fn scope(self) -> Scope {
        match self {
            Self::Main(_) => Scope::Everything,
            Self::Advanced => Scope::Details,
            Self::Personal(_) | Self::LookAndSound(_) => Scope::Handling,
        }
    }

    /// Everything but the explanation of the item that the cursor is on. `restore` is what the restorer
    /// has to offer.
    ///
    /// There are no more than three lines without a gap. In a wide window, a page has two columns, and
    /// then the lines of both are next to each other.
    fn items(self, facts: &Facts, restore: Item) -> Panel<Item> {
        let settings = facts.settings;
        let page = match self {
            Self::Main(mode) => {
                let mut page = add_look_and_sound(Panel::new("SETTINGS"), facts);
                for group in Setting::for_mode(mode) {
                    page = add_group(page, group, settings);
                }
                page = page.blank();
                if mode == GameMode::Classic {
                    // The rules of the console have an answer to everything else.
                    return add_end(page, Some(restore));
                }
                let mut details = Setting::RULES.iter().chain(handling(facts));
                let is_changed = details.any(|setting| !setting.is_default(settings));
                let state = Value::OneOf(&["", "Edited"], usize::from(is_changed));
                page.choice(Item::Advanced, "Advanced", state, is_changed)
            }
            Self::Advanced => {
                let mut page = Panel::new("ADVANCED");
                for group in Setting::RULES.chunks(3) {
                    page = add_group(page, group, settings);
                }
                add_handling(page.blank(), facts).blank()
            }
            Self::Personal(reason) => {
                let page = Panel::new("SETTINGS").hint(reason).blank();
                add_handling(add_look_and_sound(page, facts).blank(), facts).blank()
            }
            Self::LookAndSound(reason) => {
                let page = Panel::new("SETTINGS").hint(reason).blank();
                return add_end(add_look_and_sound(page, facts).blank(), None);
            }
        };
        add_end(page, Some(restore))
    }
}

/// Adds the last items of a page: what the restorer has to offer, if there is anything to restore, and
/// the way out.
fn add_end(page: Panel<Item>, restore: Option<Item>) -> Panel<Item> {
    let page = match restore {
        Some(Item::Undo) => page.item(Item::Undo, "Undo"),
        Some(restore) => page.item(restore, "Reset"),
        None => page,
    };
    page.item(Item::Back, "Back")
}

/// Runs the settings menu for games in `mode`.
pub fn run(console: &mut Console, mode: GameMode) -> io::Result<()> {
    let page = match mode {
        GameMode::Versus => Page::FOR_A_MATCH,
        _ => Page::Main(mode),
    };
    run_page(console, mode, None, page)
}

/// The settings menu during a game that has reached this level.
pub fn run_in_game(console: &mut Console, mode: GameMode, level: u32) -> io::Result<()> {
    run_page(console, mode, Some(level), Page::during_a_game(mode))
}

/// Shows a page until the player leaves it. `level` is that of the game that is going on, if there is
/// one.
fn run_page(
    console: &mut Console,
    mode: GameMode,
    level: Option<u32>,
    page: Page,
) -> io::Result<()> {
    let mut cursor = None;
    let mut restorer = Restorer::new(page.scope());
    let mut save_at = Instant::now() + SAVE_DELAY;
    // The first item is a switch. The press that has opened the page does not flip it.
    console.settle_key(KeyCode::Enter);
    loop {
        let facts = Facts::of(console);
        let items = page.items(&facts, restorer.item(&console.settings));
        // Below the last item comes the first one.
        let cursor = cursor.get_or_insert(items.below(Item::Back));
        let menu = explain(items, *cursor, &facts);
        let level = level.unwrap_or(console.settings.in_mode(mode).level);
        let screen = |menu| Screen::Settings(mode, level, menu);
        let timeout = save_at.saturating_duration_since(Instant::now());
        // Moving the cursor changes the explanation, so `ask_on` would not do.
        let Some((key, item)) = console.poll(screen, &menu, cursor, Some(timeout))? else {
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
                run_page(console, mode, None, Page::Advanced)?;
            }
            (KeyCode::Enter, Item::Restore(_) | Item::Undo) => {
                console.audio.play(Sfx::MenuSelect);
                restorer.apply(&mut console.settings, console.terminal.follows_keys());
                *cursor = restorer.item(&console.settings);
                console.settle_key(KeyCode::Enter);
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
                    Style::Terminal => Style::Fancy,
                    Style::Fancy => Style::Terminal,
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
fn explain(page: Panel<Item>, item: Item, facts: &Facts) -> Panel<Item> {
    let page = page.blank().hint(about(item, facts));
    match item {
        _ if !facts.can_save => page.alert("Could not save"),
        Item::Setting(setting) if !setting.is_default(facts.settings) => {
            let (_, default) = text::setting(setting, &Settings::default());
            page.muted(&format!("Default {default}"))
        }
        _ => page.blank(),
    }
}

fn add_look_and_sound(page: Panel<Item>, facts: &Facts) -> Panel<Item> {
    let style = usize::from(facts.style == Style::Fancy);
    let style = Value::OneOf(&["Terminal", "Fancy"], style);
    let page = page.choice(Item::Style, "Style", style, false);
    add_sound_switches(page, facts.audio, Item::Sound)
}

fn add_settings(mut page: Panel<Item>, settings: &[Setting], values: &Settings) -> Panel<Item> {
    for &setting in settings {
        let (name, value) = text::setting(setting, values);
        let is_changed = !setting.is_default(values);
        page = page.choice(Item::Setting(setting), name, value, is_changed);
    }
    page
}

/// Adds settings with a gap above them. There may be none.
fn add_group(page: Panel<Item>, settings: &[Setting], values: &Settings) -> Panel<Item> {
    if settings.is_empty() || page.is_empty() {
        add_settings(page, settings, values)
    } else {
        add_settings(page.blank(), settings, values)
    }
}

/// What there is to decide about held keys. In terminals that do not report releases, soft drop can
/// still go all the way with every press of the key.
fn handling(facts: &Facts) -> &'static [Setting] {
    if facts.follows_keys {
        Setting::HANDLING
    } else {
        &[Setting::DropStep]
    }
}

fn add_handling(page: Panel<Item>, facts: &Facts) -> Panel<Item> {
    // This takes as much room as the two settings that are missing, so nothing moves if the first
    // release only comes while the page is open.
    let page = if facts.follows_keys {
        page
    } else {
        page.hint(["Your system sets", "DAS and ARR here"])
    };
    add_settings(page, handling(facts), facts.settings)
}

/// What an item is for, in two lines. That can depend on what the system has to offer.
fn about(item: Item, facts: &Facts) -> [&'static str; 2] {
    match item {
        Item::Setting(Setting::DropStep) if !facts.follows_keys => {
            ["0: down at once,", "else: system speed"]
        }
        Item::Setting(setting) => text::about_setting(setting),
        Item::Style if !facts.is_roomy => ["Fancy needs 80x24", "or more"],
        Item::Style => ["How everything", "looks and sounds"],
        Item::Sound(_) if !facts.has_device => ["No sound device", ""],
        Item::Sound(Channel::Bgm) => ["Every mode has", "its own version"],
        Item::Sound(Channel::Sfx) => ["What pieces and", "menus sound like"],
        Item::Advanced => ["Delays, turns,", "DAS, ARR and more"],
        Item::Restore(Scope::Everything) => ["All modes, but not", "style and sound"],
        Item::Restore(Scope::Details) => ["Everything on", "this page"],
        Item::Restore(Scope::Handling) if !facts.follows_keys => ["Soft drop", ""],
        Item::Restore(Scope::Handling) => ["DAS, ARR and", "Soft drop"],
        Item::Undo => ["Back to the values", "from before"],
        Item::Back if !facts.can_save => ["Changes are kept", "until you quit"],
        Item::Back => ["Changes are kept", "for the next time"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::with_changed;
    use crate::render::{Sketch, assert_tidy};

    /// Shows what depends on a system that has everything the game can use, or nothing of that.
    fn with_facts<T>(settings: &Settings, is_equipped: bool, show: impl FnOnce(&Facts) -> T) -> T {
        show(&Facts {
            settings,
            style: Style::Fancy,
            is_roomy: is_equipped,
            audio: &Audio::without_device(),
            has_device: is_equipped,
            follows_keys: is_equipped,
            can_save: is_equipped,
        })
    }

    /// What can be read on a page.
    fn shown(page: &Panel<Item>, cursor: Item) -> Sketch {
        let screen = Screen::Settings(GameMode::Marathon, 1, page.at(cursor));
        Sketch::of(&screen, (80, 30))
    }

    #[test]
    fn every_page_has_room_for_everything_that_there_is_to_say() {
        let mut changed = Settings::default();
        for setting in Setting::all() {
            setting.adjust(&mut changed, true);
            if setting.is_default(&changed) {
                setting.adjust(&mut changed, false);
            }
        }
        let mut pages = GameMode::ALL.map(Page::Main).to_vec();
        pages.extend([Page::Advanced, Page::FOR_A_MATCH]);
        pages.extend([GameMode::Marathon, GameMode::Classic].map(Page::during_a_game));
        for page in pages {
            for (settings, is_equipped) in [(Settings::default(), true), (changed, false)] {
                let restore = if is_equipped {
                    Item::Undo
                } else {
                    Item::Restore(page.scope())
                };
                with_facts(&settings, is_equipped, |facts| {
                    let mut cursor = Item::Back;
                    loop {
                        let menu = explain(page.items(facts, restore), cursor, facts);
                        let screen = Screen::Settings(GameMode::Marathon, 1, menu.at(cursor));
                        assert_tidy(&screen);
                        // The narrowest window that has a line of our letters for every explanation.
                        for (text, area) in Sketch::of(&screen, (112, 60)).texts() {
                            let is_near_edge = area.x.start < 4 || area.x.end > 2 * 112 - 4;
                            assert!(!is_near_edge, "{text} is too long");
                        }
                        // What has gone wrong is there wherever that is.
                        for size in [(34, 23), (84, 63), (125, 31)] {
                            let is_told = Sketch::of(&screen, size).shows("Could not save");
                            assert_ne!(is_told, facts.can_save, "in {size:?}");
                        }
                        cursor = menu.below(cursor);
                        if cursor == Item::Back {
                            break;
                        }
                    }
                });
            }
        }
    }

    #[test]
    fn nothing_moves_with_the_cursor() {
        let page = Page::Main(GameMode::Marathon);
        with_facts(&with_changed(Setting::Level), true, |facts| {
            // Only the first of them says what the default is.
            let items = [Item::Setting(Setting::Level), Item::Back];
            let [with_default, without] = items.map(|cursor| {
                let menu = explain(page.items(facts, Item::Undo), cursor, facts);
                let screen = Screen::Settings(GameMode::Marathon, 1, menu.at(cursor));
                Sketch::of(&screen, (34, 23)).place_of("Back").clone()
            });
            assert_eq!(with_default.y, without.y);
        });
    }

    #[test]
    fn nothing_moves_when_saving_fails() {
        let page = Page::Main(GameMode::Marathon);
        for size in [(34, 23), (84, 63), (125, 31)] {
            let [before, after] = [true, false].map(|can_save| {
                with_facts(&Settings::default(), true, |facts| {
                    let facts = Facts { can_save, ..*facts };
                    let menu = explain(page.items(&facts, Item::Undo), Item::Style, &facts);
                    let screen = Screen::Settings(GameMode::Marathon, 1, menu.at(Item::Style));
                    Sketch::of(&screen, size).place_of("Back").clone()
                })
            });
            assert_eq!(before.y, after.y, "in {size:?}");
        }
    }

    #[test]
    fn nothing_moves_when_the_first_release_comes() {
        let in_game = Page::during_a_game(GameMode::Marathon);
        for page in [Page::Advanced, Page::FOR_A_MATCH, in_game] {
            for size in [
                (34, 23),
                (34, 60),
                (80, 24),
                (100, 34),
                (190, 48),
                (251, 63),
            ] {
                let [before, after] = [false, true].map(|follows_keys| {
                    with_facts(&Settings::default(), true, |facts| {
                        let facts = Facts {
                            follows_keys,
                            ..*facts
                        };
                        let items = page.items(&facts, Item::Restore(page.scope()));
                        let screen = Screen::Settings(GameMode::Versus, 1, items.at(Item::Back));
                        Sketch::of(&screen, size)
                    })
                });
                for (text, place) in before.texts() {
                    let is_new = !after.texts().contains(&(text, place));
                    let is_hint = ["Your system sets", "DAS and ARR here"].contains(&text);
                    assert_eq!(is_new, is_hint, "{text} in a window of {size:?}");
                }
            }
        }
    }

    #[test]
    fn every_setting_changes_and_marks_its_own_line() {
        for mode in GameMode::ALL {
            let [about, help] = Setting::for_mode(mode);
            let all = [about, help, Setting::RULES, Setting::HANDLING].concat();
            let page = |settings: &Settings| add_settings(Panel::new(""), &all, settings);
            let marked = |settings: &Settings| {
                let sketch = shown(&page(settings), Item::Back);
                let texts = sketch.highlighted().into_iter().map(str::to_string);
                texts.filter(|text| text != "Back").collect::<Vec<_>>()
            };
            assert!(marked(&Settings::default()).is_empty());
            for &setting in &all {
                let settings = with_changed(setting);
                let (name, value) = text::setting(setting, &settings);
                let value = value.to_string();
                assert_eq!(marked(&settings), [&*value], "{setting:?}");
                let sketch = shown(&page(&settings), Item::Back);
                assert_eq!(sketch.value_of(name), Some(&*value));
            }
        }
    }

    /// Nobody should change something there that has no effect.
    #[test]
    fn the_rules_of_the_console_are_fixed() {
        let settings = with_changed(Setting::DropStep);
        for (page, has_level) in [
            (Page::Main(GameMode::Classic), true),
            (Page::during_a_game(GameMode::Classic), false),
        ] {
            let sketch = with_facts(&settings, true, |facts| {
                shown(&page.items(facts, Item::Restore(page.scope())), Item::Back)
            });
            for name in ["Style", "Music", "Effects", "Back"] {
                assert!(sketch.shows(name), "{name}");
            }
            for name in ["Level", "Reset"] {
                assert_eq!(sketch.shows(name), has_level, "{name}");
            }
            for name in ["Advanced", "Edited", "DAS", "Soft drop"] {
                assert!(!sketch.shows(name), "{name}");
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
                scope.restore(&mut settings, true);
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
        restorer.apply(&mut settings, true);
        assert_eq!(settings, Settings::default());
        assert!(restorer.item(&settings) == Item::Undo);
        assert!(restorer.item(&with_changed(Setting::Ghost)) == restore);

        restorer.apply(&mut settings, true);
        assert_eq!(settings, before);
        assert!(restorer.item(&settings) == restore);

        // Nothing to restore, so there is nothing to undo either.
        let mut settings = Settings::default();
        restorer.apply(&mut settings, true);
        assert_eq!(settings, Settings::default());
        assert!(restorer.item(&settings) == restore);
    }

    #[test]
    fn lines_next_to_each_other_are_equally_high() {
        // The others have fewer settings, but nothing else is different.
        for page in [
            Page::Main(GameMode::Marathon),
            Page::Main(GameMode::Endless),
            Page::Main(GameMode::Sprint),
            Page::Main(GameMode::Zen),
            Page::Advanced,
            Page::FOR_A_MATCH,
            Page::during_a_game(GameMode::Marathon),
        ] {
            for size in [(80, 24), (100, 34), (190, 48), (251, 63)] {
                let sketch = with_facts(&Settings::default(), true, |facts| {
                    let items = page.items(facts, Item::Restore(page.scope()));
                    let screen = Screen::Settings(GameMode::Marathon, 1, items.at(Item::Back));
                    Sketch::of(&screen, size)
                });
                let others = ["Style", "Music", "Effects", "Advanced", "Reset", "Back"];
                let is_item = |text: &str| {
                    let mut settings = Setting::all();
                    let defaults = Settings::default();
                    others.contains(&text)
                        || settings.any(|setting| text::setting(setting, &defaults).0 == text)
                };
                let texts = sketch.texts().into_iter();
                let places = texts.filter(|(text, _)| is_item(text));
                let places: Vec<_> = places
                    .map(|(_, area)| (area.x.start, area.y.start))
                    .collect();
                let edge = places.iter().map(|(x, _)| *x).min();
                let (left, right): (Vec<_>, Vec<_>) =
                    places.iter().partition(|(x, _)| Some(*x) == edge);
                let [left, right] = [left, right].map(|column: Vec<(i32, i32)>| {
                    let rows = column.into_iter().map(|(_, y)| y);
                    rows.collect::<Vec<_>>()
                });
                assert!(!right.is_empty(), "one column in a window of {size:?}");
                let [shorter, longer] = if left.len() < right.len() {
                    [left, right]
                } else {
                    [right, left]
                };
                let is_beside = |row| longer.contains(row);
                assert!(
                    shorter.iter().all(is_beside),
                    "{shorter:?} {longer:?} {size:?}"
                );
            }
        }
    }

    #[test]
    fn the_first_page_tells_of_changes_on_the_advanced_one() {
        let is_told = |settings: &Settings, follows_keys| {
            with_facts(settings, follows_keys, |facts| {
                let page = Page::Main(GameMode::Marathon).items(facts, Item::Undo);
                shown(&page, Item::Back).shows("Edited")
            })
        };
        assert!(!is_told(&Settings::default(), true));
        for &setting in Setting::RULES.iter().chain(Setting::HANDLING) {
            let settings = with_changed(setting);
            assert!(is_told(&settings, true), "{setting:?}");
            // The page does not show what the terminal has no use for.
            let is_there = !matches!(setting, Setting::SlideDelay | Setting::SlideStep);
            assert_eq!(is_told(&settings, false), is_there, "{setting:?}");
        }
    }

    #[test]
    fn handling_starts_with_what_the_terminal_lets_the_game_decide() {
        for (follows_keys, first) in [(true, Setting::SlideDelay), (false, Setting::DropStep)] {
            let page = Panel::new("").item(Item::Back, "Back");
            let page = with_facts(&Settings::default(), follows_keys, |facts| {
                add_handling(page, facts)
            });
            assert!(page.below(Item::Back) == Item::Setting(first));
        }
    }
}
