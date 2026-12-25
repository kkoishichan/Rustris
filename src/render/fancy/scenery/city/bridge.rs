//! A suspension bridge from one half of the city to the other one.

use std::ops::Range;

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::layer::Layer;
use super::super::{Landscape, Place, View};
use super::houses::STONE;
use crate::render::pages::duel::Room;

const STEEL: Rgb = Rgb::hex(0xc04a58);

/// Where it is, in pixels.
pub struct Bridge {
    pub middle: i32,
    /// From the middle to the axis of a pylon, and to the bank.
    half: i32,
    bank: i32,
    /// The rows of its deck and of the tops of the pylons.
    pub deck: i32,
    pub top: i32,
    /// How far the ropes are apart on which the deck hangs.
    pub gap: i32,
    /// The columns of the boards during a match.
    pub boards: Option<[Range<i32>; 2]>,
    /// How many columns are free between them.
    pub free: i32,
    /// Whether the garbage of the players is right in front of it.
    pub is_behind_garbage: bool,
    /// Whether words are in front of so much of it that there is only the river.
    pub is_hidden: bool,
}

impl Bridge {
    /// `words` are in front of it, and `near` tells how close they are.
    pub fn new(view: &View, landscape: &Landscape, words: &[Place], near: &Layer) -> Self {
        let room = Room::new((view.width, view.height));
        let is_match = is_match(landscape, &room);
        // During a match, there is more of it to see.
        let (half, side, high) = if is_match {
            (between_boards(view, &room), 16.0, 19.0)
        } else {
            (beside_words(view, words), 12.0, 17.5)
        };
        let most = (0.3 * view.width as f32) as i32;
        let bank = (half + view.in_pixels(side)).min(most);
        let half = half.min(bank - view.in_pixels(4.0));
        let [deck, top] = [7.0, high].map(|high| view.horizon - view.in_pixels(high));
        let (middle, board) = (view.width / 2, room.board_width());
        Self {
            middle,
            half,
            bank,
            deck,
            top,
            // If they were closer to each other, they would look like a comb.
            gap: view.in_pixels(2.2).max(3),
            boards: is_match.then(|| room.boards.map(|left| left..left + board)),
            free: room.middle.end - room.middle.start,
            is_behind_garbage: is_match && is_behind_garbage(view, &room),
            is_hidden: !is_match && is_only_top_left(middle - half, top..deck, near),
        }
    }

    /// The column where the houses on the left end, and the one where those on the right begin.
    pub fn banks(&self) -> [i32; 2] {
        [self.middle - self.bank, self.middle + self.bank + 1]
    }

    pub fn pylons(&self) -> [i32; 2] {
        [self.middle - self.half, self.middle + self.half]
    }

    /// Whether everything between these columns is behind the board of a player.
    pub fn is_behind_board(&self, [left, right]: [i32; 2]) -> bool {
        let mut boards = self.boards.iter().flatten();
        boards.any(|board| left >= board.start && right <= board.end)
    }

    /// Whether the garbage that a player is about to get can be in front of a column.
    pub fn is_beside_board(&self, x: i32) -> bool {
        let mut boards = self.boards.iter().flatten();
        boards.any(|board| (board.start - 8..board.end + 8).contains(&x))
    }

    /// The row of the main cables so far from the middle.
    fn cable(&self, away: f32) -> f32 {
        let (half, side) = (self.half as f32, (self.bank - self.half) as f32);
        let high = (self.deck - self.top) as f32;
        let low = 0.1 * high;
        let up = if away <= half {
            low + (high - low) * (away / half).powi(2)
        } else {
            let part = (away - half) / side;
            high * (1.0 - part) - 0.18 * high * 4.0 * part * (1.0 - part)
        };
        self.deck as f32 - up
    }
}

/// During a match, the sun sets between the boards, and then it rises behind one of them. On the main
/// page, where nothing is dimmed, it can be there as well, by chance.
fn is_match(landscape: &Landscape, room: &Room) -> bool {
    let (sun, board) = (landscape.sun, room.board_width());
    let is_behind = room.boards.iter().any(|left| sun.x == left + board / 2);
    let has_risen = sun.y < landscape.horizon && landscape.dimmed > 0.0;
    sun.x == room.center().0 || is_behind && has_risen
}

/// How far the pylons are from the middle: between the next pieces, or if there is not enough room,
/// close to the boards. In a narrow window, they are behind these.
fn between_boards(view: &View, room: &Room) -> i32 {
    let inner = (room.middle.end - room.middle.start) / 2 - view.in_pixels(1.7);
    let outer = gap_between_boards(room) / 2 - view.in_pixels(2.0);
    if inner >= view.in_pixels(12.5) {
        inner
    } else if outer >= view.in_pixels(10.0) {
        outer
    } else {
        view.in_pixels(13.9)
    }
}

/// The same if there are words in front of the bridge.
fn beside_words(view: &View, words: &[Place]) -> i32 {
    let middle = view.width / 2;
    let rows = view.horizon - view.in_pixels(12.0)..view.horizon;
    let words = words.iter().filter(|((_, y), _)| rows.contains(y));
    let ends = words.map(|((x, _), (width, _))| (middle - x).max(x + width - middle));
    let widest = ends.max().unwrap_or(0);
    view.in_pixels(28.5).max(widest + view.in_pixels(4.5))
}

fn gap_between_boards(room: &Room) -> i32 {
    room.boards[1] - room.boards[0] - room.board_width()
}

/// Garbage flies from one player to the other one, which can be over the water. Then it waits beside
/// a board, and in a narrow window, both of them are close to the middle.
fn is_behind_garbage(view: &View, room: &Room) -> bool {
    let is_over_water = room.floor() - room.block >= view.horizon;
    !is_over_water || gap_between_boards(room) < view.in_pixels(23.0)
}

/// Whether words leave hardly more than the top of a pylon in this column and in these rows.
fn is_only_top_left(x: i32, rows: Range<i32>, near: &Layer) -> bool {
    let is_free = |y: &i32| near.at(x, *y) < 0.3;
    4 * rows.clone().filter(is_free).count() < rows.len()
}

impl View {
    /// From the shade to right in the light.
    fn steel(&self) -> [Rgb; 4] {
        let Look {
            sun,
            glow,
            night,
            ink,
            ..
        } = self.look;
        [
            STEEL.mix(night, 0.7).mix(ink, 0.5),
            STEEL.mix(night, 0.6).mix(ink, 0.25),
            STEEL.mix(night, 0.3),
            STEEL.mix(glow.mix(sun, 0.5), 0.45),
        ]
    }

    /// How wide the legs of a pylon are, and the space between them.
    fn legs(&self) -> [i32; 2] {
        [self.in_pixels(1.2), self.in_pixels(1.5)]
    }

    /// What the water gets to see of it. There, everything that is small would only be noise.
    pub(super) fn image_of_bridge(&mut self, bridge: &Bridge) {
        let tone = self.steel()[1];
        let ([leg, space], thick) = (self.legs(), self.in_pixels(1.4));
        let high = self.horizon - bridge.top;
        for x in bridge.pylons() {
            let place = (x - leg - space / 2, bridge.top);
            self.picture.paint(place, (2 * leg + space, high), tone);
        }
        let place = (bridge.middle - bridge.bank, bridge.deck);
        self.picture
            .paint(place, (2 * bridge.bank + 1, thick), tone);
    }

    pub(super) fn bridge(&mut self, bridge: &Bridge) {
        self.cables(bridge);
        for x in bridge.pylons() {
            self.pylon(x, bridge);
        }
        let (steel, thick) = (self.steel(), self.in_pixels(0.9));
        let (left, wide) = (bridge.middle - bridge.bank, 2 * bridge.bank + 1);
        let night = if bridge.is_behind_garbage { 0.5 } else { 0.25 };
        let edge = steel[3].mix(self.look.night, night);
        self.picture.paint((left, bridge.deck), (wide, 1), edge);
        self.picture
            .paint((left, bridge.deck + 1), (wide, thick), steel[0]);
    }

    /// Two legs on a block of stone, and the beams between them.
    fn pylon(&mut self, x: i32, bridge: &Bridge) {
        let Look { night, ink, .. } = self.look;
        let (steel, [leg, space]) = (self.steel(), self.legs());
        let &Bridge { deck, top, .. } = bridge;
        let (left, whole, high) = (x - leg - space / 2, 2 * leg + space, deck - top);
        let beams = [
            (top, 1.1),
            (top + high * 2 / 5, 0.6),
            (top + high * 3 / 4, 0.6),
            (deck + self.in_pixels(2.8), 0.6),
        ];
        for (y, thick) in beams {
            let thick = self.in_pixels(thick);
            self.picture.paint((left, y), (whole, thick), steel[1]);
            self.picture.paint((left, y), (whole, 1), steel[2]);
        }
        let down = self.horizon - top;
        for left in [left, left + leg + space] {
            self.picture.paint((left, top), (leg, down), steel[0]);
            let edge = if self.sun.x > x { left + leg - 1 } else { left };
            self.picture.paint((edge, top), (1, down), steel[2]);
        }
        self.picture
            .paint((left - 1, top), (whole + 2, 1), steel[3]);
        let stone = STONE.mix(night, 0.72).mix(ink, 0.3);
        let foot = self.in_pixels(1.7);
        let place = (left - 1, self.horizon - foot);
        self.picture.paint(place, (whole + 2, foot), stone);
        self.picture
            .paint(place, (whole + 2, 1), stone.mix(STEEL, 0.35));
    }

    fn cables(&mut self, bridge: &Bridge) {
        let tone = self.steel()[0];
        let row = |away: i32| bridge.cable(away as f32).round() as i32;
        let both = |away: i32| [bridge.middle - away, bridge.middle + away];
        for away in (0..bridge.bank).step_by(bridge.gap as usize) {
            for x in both(away) {
                let y = row(away);
                self.picture.shade((x, y), (1, bridge.deck - y), tone, 0.4);
            }
        }
        for away in 0..bridge.bank {
            let [from, to] = [row(away), row(away + 1)];
            for x in both(away) {
                let high = (from - to).abs().max(1);
                self.picture.paint((x, from.min(to)), (1, high), tone);
            }
        }
    }

    /// Where the bridge arrives, there is a gate of stone on each bank.
    pub(super) fn gates(&mut self, bridge: &Bridge) {
        let tones = self.wall_tones(STONE);
        let [wide, deep, arch] = [4.2, 1.6, 1.4].map(|length| self.in_pixels(length));
        let top = bridge.deck - self.in_pixels(1.8);
        let y = bridge.deck + self.in_pixels(2.4);
        let down = self.horizon - top;
        for bank in [bridge.middle - bridge.bank, bridge.middle + bridge.bank] {
            let left = bank - (wide + deep) / 2;
            let (front, side) = if self.sun.x > bank {
                (left, left + wide)
            } else {
                (left + deep, left)
            };
            self.picture.paint((front, top), (wide, down), tones.front);
            self.picture.paint((front, top), (wide, 1), tones.edge);
            self.picture
                .paint((side, top + 1), (deep, down - 1), tones.side[1]);
            let dark = tones.front.mix(self.look.ink, 0.6);
            let place = (front + (wide - arch) / 2, y);
            self.picture.paint(place, (arch, self.horizon - y), dark);
        }
    }
}
