//! A landscape in front of which everything else stands.
//!
//! Every mode is a place, every level an hour of the night, and the sun shows how far the player is.
//! In windows that are too small for all that, the other style takes over.

mod board;
mod brush;
mod color;
mod duel;
mod hole;
mod look;
mod main_menu;
mod motion;
mod outline;
mod picture;
mod scenery;
mod solo;
#[cfg(test)]
mod tests;
mod title;

use std::time::Duration;

use super::{DuelState, Screen, SoloState, pages};
use crate::game::GameMode;
use crate::terminal::Frame;
use brush::Brush;
use motion::{Clock, Phase};
use outline::Outline;
use picture::Glass;
use scenery::{FLIGHT_STEPS, Landscape, Painting, Ring};

/// Columns and rows of the smallest window that has enough room.
pub const MIN_SIZE: (usize, usize) = (80, 24);
/// How long a new landscape needs to spread over the whole window, and how long the sun is on its way
/// to a new place.
const WAVE_STEPS: i32 = 13;
const SUN_STEPS: i32 = 10;
/// How much light a landscape loses behind a page that is not about a game, and how much a garden does.
/// Blossoms are almost as bright as words.
const DIMMED: [f32; 2] = [0.45, 0.6];

/// What is going on. Some things are only to be seen at the beginning of an act.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Main,
    Page,
    Solo,
    SoloOver,
    Countdown(Option<u8>),
    Match,
    MatchOver,
}

impl Act {
    fn of(screen: &Screen) -> Self {
        match screen {
            Screen::Main(..) => Self::Main,
            Screen::Panel(_)
            | Screen::Settings(..)
            | Screen::Records(..)
            | Screen::Statistics(..)
            | Screen::Controls(..)
            | Screen::Lobby(..) => Self::Page,
            Screen::Solo(_, SoloState::Over { .. }) => Self::SoloOver,
            Screen::Solo(..) => Self::Solo,
            Screen::Duel(_, DuelState::Countdown { count, .. }) => Self::Countdown(*count),
            Screen::Duel(_, DuelState::Over { .. }) => Self::MatchOver,
            Screen::Duel(..) => Self::Match,
        }
    }
}

/// Remembers what has been on the screen, so that something new can take its place bit by bit.
#[derive(Default)]
pub struct Fancy {
    /// Whether the player is in another window.
    pub is_alone: bool,
    act: Option<Phase<Act>>,
    backdrop: Option<Backdrop>,
    glass: [Glass; 2],
    /// When the last frame was drawn, and how long clouds and waves have been moving until then.
    last: Duration,
    drift: Duration,
    was_drifting: bool,
}

impl Fancy {
    pub fn draw(&mut self, frame: &mut Frame, screen: &Screen, now: Duration) {
        let (columns, rows) = frame.size();
        // Everything in here counts in pixels.
        let size = (columns as i32, 2 * rows as i32);
        // While somebody plays, nothing moves that does not matter to the game.
        let is_drifting = !screen.is_playing() && !self.is_alone;
        // While they rest, there may be no frame for a long time.
        if is_drifting && self.was_drifting {
            self.drift += now.saturating_sub(self.last);
        }
        (self.last, self.was_drifting) = (now, is_drifting);
        let mut clock = Clock::new(now, self.drift, is_drifting);
        let current = Act::of(screen);
        let act = self.act.get_or_insert_with(|| Phase::new(current, now));
        let is_new = act.current != current;
        if is_new {
            act.change(current, now);
        }
        let mut landscape = landscape(screen, size, self.backdrop.as_ref());
        if landscape.place == GameMode::Endless {
            let Outline { places, boards, .. } = Outline::of(screen, size);
            (landscape.space.in_front, landscape.space.boards) = (places, boards);
        }
        // Something is called out from time to time while somebody plays. Nothing should change because
        // of it.
        if landscape.place == GameMode::Classic && !screen.is_playing() {
            let words = Outline::of(screen, size).places;
            landscape.winter.give_way(landscape.horizon, &words);
        }
        if landscape.place == GameMode::Classic && current == Act::SoloOver {
            let step = clock.step(act.age(now), FLIGHT_STEPS);
            landscape.winter.rocket.flight = Some(step.unwrap_or(FLIGHT_STEPS));
        }
        let rings = match screen {
            Screen::Solo(game, SoloState::Playing { .. }) => solo::rings(game, &mut clock),
            Screen::Duel(..) => duel::rings(act, &mut clock),
            _ => Vec::new(),
        };
        let new = || Backdrop::new(landscape.clone(), size, now);
        let backdrop = self.backdrop.get_or_insert_with(new);
        backdrop.change(landscape, size, is_new, &mut clock);
        let look = backdrop.landscape.current.look;
        let painting = backdrop.paint(rings, &mut clock);

        let mut picture = painting.picture.clone();
        let mut brush = Brush {
            picture: &mut picture,
            glass: &mut self.glass,
            look,
            sun: painting.sun,
            clock: &mut clock,
            age: act.age(now),
            depth: 0,
            has_water: false,
            has_keys: !pages::keys_of(screen).is_empty(),
            words: Vec::new(),
            places: Vec::new(),
        };
        match screen {
            Screen::Main(..) => main_menu::draw_behind(&mut brush, act),
            Screen::Solo(game, state) => solo::draw_behind(&mut brush, game, state, act),
            Screen::Duel(duel, state) => duel::draw_behind(&mut brush, duel, state),
            _ => {}
        }
        pages::draw(&mut brush, screen);
        if let Screen::Solo(game, state) = screen {
            solo::draw_in_front(&mut brush, game, state);
        }
        painting.light_stars(brush.picture, &brush.words, &brush.places);
        picture.show(frame);
        frame.needs_colors = true;
        if let Some(time) = clock.lasts() {
            frame.refresh_after(time);
        }
    }
}

/// The hour that the player comes from.
fn level_before(before: Option<&Backdrop>) -> u32 {
    before.map_or(1, |backdrop| backdrop.landscape.current.level)
}

/// What is behind a screen, and what has been there before.
fn landscape(screen: &Screen, size: (i32, i32), before: Option<&Backdrop>) -> Landscape {
    let (mode, level) = match screen {
        Screen::Main(about, _) => return main_menu::landscape(about, size),
        // A match against a bot has a pause, and stays where it is.
        Screen::Solo(game, _) if game.mode.is_match() => return duel::palace(game.level, size),
        Screen::Solo(game, state) => return solo::landscape(game, state, size),
        Screen::Duel(duel, state) => return duel::landscape(duel, state, size),
        Screen::Settings(mode, level, _) => (*mode, *level),
        Screen::Records(slide, ..) => (slide.mode, level_before(before)),
        Screen::Statistics(about, _) => {
            let mode = about.slide.mode.unwrap_or(about.home);
            (mode, level_before(before))
        }
        // Only the way to a match has such pages.
        Screen::Panel(_) | Screen::Lobby(..) => (GameMode::Versus, 1),
        // It goes with every place.
        Screen::Controls(..) => {
            let before = before.map(|backdrop| &backdrop.landscape.current);
            let place = before.map(|landscape| (landscape.place, landscape.level));
            place.unwrap_or((GameMode::Marathon, 1))
        }
    };
    let sun = match mode {
        // The moon is dark enough for words in front of it.
        GameMode::Challenge => duel::moon(duel::MOON_STEPS / 2, size),
        _ => solo::sunset(mode, level, size),
    };
    let page = Landscape::new(mode, level, sun, size);
    // During a game, everything stays where it is.
    let before = before.filter(|backdrop| backdrop.size == size);
    let before = before.map(|backdrop| &backdrop.landscape.current);
    let page = before
        .filter(|landscape| landscape.is_like(&page))
        .map_or(page, Landscape::clone);
    Landscape {
        dimmed: DIMMED[usize::from(mode == GameMode::Zen)],
        ..page
    }
}

/// The landscape behind a screen. A new one comes as a wave out of the sun.
struct Backdrop {
    size: (i32, i32),
    landscape: Phase<Landscape>,
    /// Where the sun goes, and where it was when it started.
    sun: Phase<i32>,
    /// The last picture and what it was made from. Copying it takes much less time than painting it
    /// again, and while somebody plays, it hardly ever changes.
    painted: Option<(View, Painting)>,
    /// The same for the landscape before it, at a step of its clouds and waves.
    old: Option<(i32, Painting)>,
}

/// Everything that a picture of a landscape depends on: the landscape, a step of the clouds and waves,
/// and the light of cleared lines.
type View = (Landscape, i32, Vec<Ring>);

impl Backdrop {
    fn new(landscape: Landscape, size: (i32, i32), now: Duration) -> Self {
        let sun = Phase::new(landscape.sun.y, now);
        Self {
            size,
            landscape: Phase::new(landscape, now),
            sun,
            painted: None,
            old: None,
        }
    }

    /// Where the sun is on its way.
    fn sun_at(&self, clock: &mut Clock) -> i32 {
        let part = clock.progress(self.sun.age(clock.now), SUN_STEPS);
        let from = self.sun.before.unwrap_or(self.sun.current);
        from + ((self.sun.current - from) as f32 * part).round() as i32
    }

    /// How far the wave is that brings the landscape, unless it is over.
    fn wave_step(&self, clock: &mut Clock) -> Option<i32> {
        self.landscape.before.as_ref()?;
        clock.step(self.landscape.age(clock.now), WAVE_STEPS)
    }

    fn change(&mut self, next: Landscape, size: (i32, i32), is_new_page: bool, clock: &mut Clock) {
        let current = &self.landscape.current;
        if size != self.size {
            *self = Self::new(next, size, clock.now);
        } else if !next.is_like(current) {
            // A key that is being held brings another place many times per second. The window would
            // flicker if one wave did not wait for the other.
            let can_wait = next.place != current.place || next.sun.x == current.sun.x;
            if can_wait && !is_new_page && self.wave_step(clock).is_some() {
                return;
            }
            self.landscape.current.sun.y = self.sun_at(clock);
            self.sun = Phase::new(next.sun.y, clock.now);
            self.landscape.change(next, clock.now);
            self.old = None;
        } else {
            if next.sun.y != self.sun.current {
                let from = self.sun_at(clock);
                self.sun.change(next.sun.y, clock.now);
                self.sun.before = Some(from);
            }
            self.landscape.current = next;
        }
    }

    fn paint(&mut self, rings: Vec<Ring>, clock: &mut Clock) -> Painting {
        let mut landscape = self.landscape.current.clone();
        landscape.sun.y = self.sun_at(clock);
        let tick = clock.drift();
        let view = (landscape, tick, rings);
        let mut painting = match self.painted.take() {
            Some((last, painting)) if last == view => painting,
            _ => view.0.paint(self.size, tick, &view.2),
        };
        self.painted = Some((view, painting.clone()));
        let wave = self.landscape.before.as_ref().zip(self.wave_step(clock));
        if let Some((before, step)) = wave {
            let (width, height) = self.size;
            let end = width as f32 / 1.2 + height as f32;
            let radius = end * step as f32 / WAVE_STEPS as f32;
            let is_old = |x, y| before.sun.distance(x, y) >= radius;
            let old = match self.old.take() {
                Some((last, old)) if last == tick => old,
                _ => before.paint(self.size, tick, &[]),
            };
            painting.keep(old.clone(), is_old);
            self.old = Some((tick, old));
        } else {
            self.old = None;
        }
        painting
    }
}
