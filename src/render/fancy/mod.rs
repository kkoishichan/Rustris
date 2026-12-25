//! A landscape in which boards stand like towers.
//!
//! Every mode is a place, every level an hour of the night, and the sun shows how far the player is.
//! In windows that are too small for all that, the other style takes over.

mod color;
mod duel;
mod letters;
mod lines;
mod look;
mod main_menu;
mod motion;
mod pages;
mod picture;
mod scenery;
mod solo;
mod stage;
#[cfg(test)]
mod tests;
mod tower;

use std::time::Duration;

use super::{DuelState, Screen, SoloState, text};
use crate::game::GameMode;
use crate::terminal::Frame;
use motion::{Clock, Phase};
use picture::{Picture, length};
use scenery::{Landscape, Ring};
use tower::Brush;

/// Columns and rows of the smallest window that has enough room.
pub const MIN_SIZE: (usize, usize) = (80, 24);
/// How long a new landscape needs to spread over the whole window, and how long the sun is on its way
/// to a new place.
const WAVE_STEPS: i32 = 13;
const SUN_STEPS: i32 = 10;

/// What is going on. Some things are only to be seen at the beginning of an act.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Menu(GameMode),
    Page,
    Records(GameMode),
    Solo,
    SoloOver,
    Countdown(Option<u8>),
    Match,
    MatchOver,
}

impl Act {
    fn of(screen: &Screen) -> Self {
        match screen {
            Screen::Main(about, _) => Self::Menu(about.mode),
            Screen::Records(mode, _) => Self::Records(*mode),
            Screen::Panel(_)
            | Screen::Settings(..)
            | Screen::Versus(_)
            | Screen::Controls(..)
            | Screen::Lobby(_) => Self::Page,
            Screen::Solo(_, SoloState::Over { .. }) => Self::SoloOver,
            Screen::Solo(..) => Self::Solo,
            Screen::Duel(_, DuelState::Countdown(count)) => Self::Countdown(*count),
            Screen::Duel(_, DuelState::Over { .. }) => Self::MatchOver,
            Screen::Duel(..) => Self::Match,
        }
    }
}

/// How large blocks and letters are in a window of this size.
fn scale_for((width, rows): (i32, i32)) -> i32 {
    if width >= 150 && rows >= 46 { 2 } else { 1 }
}

/// Remembers what has been on the screen, so that something new can take its place bit by bit.
#[derive(Default)]
pub struct Fancy {
    act: Option<Phase<Act>>,
    backdrop: Option<Backdrop>,
    /// When the last frame was drawn, and how long clouds and waves have been moving until then.
    last: Duration,
    drift: Duration,
}

impl Fancy {
    pub fn draw(&mut self, frame: &mut Frame, screen: &Screen, now: Duration) {
        let (width, rows) = frame.size();
        let size = (width as i32, rows as i32);
        // While somebody plays, nothing moves that does not matter to the game.
        let is_drifting = !screen.is_playing();
        if is_drifting {
            self.drift += now.saturating_sub(self.last);
        }
        self.last = now;
        let mut clock = Clock::new(now, self.drift, is_drifting);
        let current = Act::of(screen);
        let act = self.act.get_or_insert_with(|| Phase::new(current, now));
        if act.current != current {
            act.change(current, now);
        }
        let landscape = landscape(screen, size).unwrap_or_else(|| match &self.backdrop {
            // It stays as it is.
            Some(backdrop) => backdrop.behind_a_page(size),
            None => main_menu::poster(GameMode::Marathon, 1, size),
        });
        let look = landscape.look;
        let rings = match screen {
            Screen::Solo(game, SoloState::Playing { .. }) => solo::rings(game, &mut clock),
            _ => Vec::new(),
        };
        let new = || Backdrop::new(landscape.clone(), size, now);
        let backdrop = self.backdrop.get_or_insert_with(new);
        backdrop.change(landscape, size, &mut clock);
        let mut picture = backdrop.paint(rings, &mut clock);

        let brush = &mut Brush {
            picture: &mut picture,
            look,
            scale: scale_for(size),
        };
        let clock = &mut clock;
        match screen {
            Screen::Main(about, menu) => main_menu::draw(brush, about, *menu, act, clock),
            Screen::Panel(menu) => pages::draw(brush, *menu, ""),
            Screen::Settings(mode, _, menu) => pages::draw(brush, *menu, text::mode(*mode)),
            Screen::Versus(menu) => main_menu::draw_versus(brush, *menu),
            Screen::Records(mode, records) => {
                pages::draw_records(brush, *mode, records, act, clock);
            }
            Screen::Controls(keys, version) => pages::draw_controls(brush, keys, version),
            Screen::Lobby(lobby) => duel::draw_lobby(brush, lobby, clock),
            Screen::Solo(game, state) => solo::draw(brush, game, state, act, clock),
            Screen::Duel(duel, state) => duel::draw(brush, duel, state, act, clock),
        }
        if !is_known(screen) {
            let keys = screen.keys();
            let left = (size.0 - length(keys)) / 2;
            picture.write(left, size.1 - 1, keys, look.faint());
        }
        picture.show(frame);
        frame.needs_colors = true;
        if let Some(time) = clock.lasts() {
            frame.refresh_after(time);
        }
    }
}

/// Whether the player is in the middle of a game and has found the most important key already.
fn is_known(screen: &Screen) -> bool {
    match screen {
        Screen::Solo(game, SoloState::Playing { .. }) => game.last_drop().is_some(),
        Screen::Duel(duel, DuelState::Playing { .. }) => duel.game.last_drop().is_some(),
        _ => false,
    }
}

/// What is behind a screen, unless that does not matter to it.
fn landscape(screen: &Screen, size: (i32, i32)) -> Option<Landscape> {
    let dimmed = |mode, level| Landscape {
        dimmed: pages::DIMMED,
        ..main_menu::poster(mode, level, size)
    };
    Some(match screen {
        Screen::Main(about, _) => main_menu::poster(about.mode, about.level, size),
        Screen::Settings(mode, level, _) => dimmed(*mode, *level),
        Screen::Records(mode, _) => dimmed(*mode, 1),
        Screen::Panel(_) | Screen::Versus(_) => dimmed(GameMode::Versus, 1),
        Screen::Controls(..) => return None,
        Screen::Lobby(_) => duel::lobby_landscape(size),
        Screen::Solo(game, state) => solo::landscape(game, state, size),
        Screen::Duel(duel, state) => duel::landscape(duel, state, size),
    })
}

/// The landscape behind a screen. A new one comes as a wave out of the sun.
struct Backdrop {
    size: (i32, i32),
    landscape: Phase<Landscape>,
    /// Where the sun goes, and where it was when it started.
    sun: Phase<i32>,
    /// The last picture and what it was made from. Copying it takes much less time than painting it
    /// again, and while somebody plays, it hardly ever changes.
    painted: Option<(View, Picture)>,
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
        }
    }

    /// The same landscape for a page that goes with all of them.
    fn behind_a_page(&self, size: (i32, i32)) -> Landscape {
        let current = &self.landscape.current;
        let landscape = if size == self.size {
            current.clone()
        } else {
            Landscape {
                look: current.look,
                ..main_menu::poster(current.place, 1, size)
            }
        };
        Landscape {
            dimmed: pages::DIMMED,
            is_eclipsed: false,
            ..landscape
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

    fn change(&mut self, next: Landscape, size: (i32, i32), clock: &mut Clock) {
        let current = &self.landscape.current;
        if size != self.size {
            *self = Self::new(next, size, clock.now);
        } else if !next.is_like(current) {
            // A key that is being held changes what is under the sun many times per second. The window
            // would flicker if one wave did not wait for the other.
            if next.sun.x == current.sun.x && self.wave_step(clock).is_some() {
                return;
            }
            self.landscape.current.sun.y = self.sun_at(clock);
            self.sun = Phase::new(next.sun.y, clock.now);
            self.landscape.change(next, clock.now);
        } else {
            if next.sun.y != self.sun.current {
                let from = self.sun_at(clock);
                self.sun.change(next.sun.y, clock.now);
                self.sun.before = Some(from);
            }
            self.landscape.current = next;
        }
    }

    fn paint(&mut self, rings: Vec<Ring>, clock: &mut Clock) -> Picture {
        let tick = clock.drift();
        let mut landscape = self.landscape.current.clone();
        landscape.sun.y = self.sun_at(clock);
        let view = (landscape, tick, rings);
        let mut picture = match self.painted.take() {
            Some((last, picture)) if last == view => picture,
            _ => view.0.paint(self.size, tick, &view.2),
        };
        self.painted = Some((view, picture.clone()));
        let wave = self.landscape.before.as_ref().zip(self.wave_step(clock));
        if let Some((before, step)) = wave {
            let old = before.paint(self.size, tick, &[]);
            let (width, rows) = self.size;
            let end = width as f32 / 1.2 + 2.0 * rows as f32;
            let radius = end * step as f32 / WAVE_STEPS as f32;
            picture.keep(&old, |x, y| before.sun.distance(x, y) >= radius);
        }
        picture
    }
}
