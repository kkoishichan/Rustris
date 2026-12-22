use super::layout::{Area, Column, FIELD_WIDTH, GAP, PIECE_WIDTH, Screen};
use super::palette::{ACCENT, ALERT};
use super::playfield::{Field, action, draw_caption, draw_hold, next_area};
use super::{Panel, text};
use crate::game::{BoardSnapshot, Game, Queue, VISIBLE_HEIGHT};
use crate::terminal::Frame;

/// Distance between a queue and its board, and width of what both players share in the middle. The
/// first one that fits into the window is used; the usual 80 columns are enough for the last one.
/// The widths are odd, so there is a column exactly in the middle of the screen.
const SPACINGS: [(usize, usize); 4] = [(GAP, 19), (GAP, 17), (1, 17), (0, 17)];
/// Width of the bars that show garbage.
const BAR_WIDTH: usize = 1;
/// What is above this row in the middle never changes its place. Below is the stage for whatever is
/// going on: the countdown, line clears, a menu, the result.
const STAGE_TOP: usize = 11;
const STAGE_HEIGHT: usize = VISIBLE_HEIGHT - STAGE_TOP;
/// Stands for a piece that the opponent keeps to itself. It is no kind of piece, so a question mark
/// takes its place.
const UNKNOWN_PIECE: usize = usize::MAX;

/// Both sides of a match. The opponent's is the mirror image of the player's.
pub struct Duel<'a> {
    pub game: &'a Game,
    /// Not known before the opponent has sent it.
    pub opponent: Option<&'a BoardSnapshot>,
    /// How many matches the player and the opponent have won.
    pub wins: [u32; 2],
}

impl Duel<'_> {
    /// The screen while the match goes on. `keys` tells which keys to press.
    pub fn draw(&self, frame: &mut Frame, keys: &str) {
        let action = action(self.game);
        let stage = |width| {
            Area::new(width, move |frame, row| {
                if let Some(line) = action.get(row) {
                    frame.put_colored(&format!("{line:^width$}"), ACCENT);
                }
            })
        };
        self.draw_with(frame, true, stage, keys);
        frame.captures_mouse = true;
    }

    /// The same with a menu, so that the player does not lose sight of the match.
    pub fn draw_with_menu<T: Copy + PartialEq>(
        &self,
        frame: &mut Frame,
        menu: &Panel<T>,
        cursor: T,
    ) {
        let stage = |width| menu.area(cursor, width, STAGE_HEIGHT);
        self.draw_with(frame, true, stage, menu.key_hints());
    }

    /// The same with the result. Nothing is going to land or to be cleared any more.
    pub fn draw_with_result<T: Copy + PartialEq>(
        &self,
        frame: &mut Frame,
        result: &Panel<T>,
        cursor: T,
    ) {
        let stage = |width| result.area(cursor, width, STAGE_HEIGHT);
        self.draw_with(frame, false, stage, result.key_hints());
    }

    /// `stage` gets to know how wide it is.
    fn draw_with<'s>(
        &self,
        frame: &mut Frame,
        goes_on: bool,
        stage: impl FnOnce(usize) -> Area<'s>,
        keys: &str,
    ) {
        let settings = &self.game.settings;
        let (own, unknown) = (self.game.snapshot(), BoardSnapshot::default());
        let players = [&own, self.opponent.unwrap_or(&unknown)];
        let fields = if goes_on {
            [
                Field::of_player(self.game),
                Field::of_opponent(players[1], settings),
            ]
        } else {
            players.map(Field::new)
        };
        // Releases up to 0.7.0 keep these pieces to themselves.
        let secret = Queue {
            next: vec![UNKNOWN_PIECE; settings.next_count as usize],
            hold: Some(UNKNOWN_PIECE),
            hold_used: false,
        };
        let opponent_queue = match self.opponent {
            Some(board) => board.queue.clone().unwrap_or(secret),
            None => Queue::default(),
        };
        let queues = [self.game.queue(), opponent_queue];

        let (gap, shared_width) = spacing(frame.max_width);
        let middle = Middle {
            players,
            queues: &queues,
            has_hold: settings.hold_enabled,
            stage: stage(shared_width),
        };
        Screen {
            left: next_area(&queues[0], settings, 0, gap),
            columns: vec![
                Column {
                    name: "YOU",
                    area: fields[0].area(),
                },
                Column {
                    name: &text::wins(self.wins),
                    area: middle.area(),
                },
                Column {
                    name: "OPPONENT",
                    area: fields[1].area(),
                },
            ],
            right: next_area(&queues[1], settings, gap, 0),
            keys,
        }
        .draw(frame);
    }
}

/// Chooses from `SPACINGS`. Nothing but the last one fits if the width of the window is not known.
fn spacing(max_width: usize) -> (usize, usize) {
    let fits = |&(gap, shared_width): &(usize, usize)| {
        let side = PIECE_WIDTH + gap + 1 + FIELD_WIDTH + 1 + BAR_WIDTH;
        2 * side + shared_width <= max_width
    };
    let least = SPACINGS[SPACINGS.len() - 1];
    SPACINGS.into_iter().find(fits).unwrap_or(least)
}

/// What is between the boards: the same about both players, each on the side of their board.
struct Middle<'a> {
    players: [&'a BoardSnapshot; 2],
    queues: &'a [Queue; 2],
    has_hold: bool,
    stage: Area<'a>,
}

impl Middle<'_> {
    /// What the players share, and next to the board of each the garbage that is on its way there.
    fn area(&self) -> Area<'_> {
        let [own, opponent] = self.players;
        let shared_width = self.stage.width;
        Area::new(BAR_WIDTH + shared_width + BAR_WIDTH, move |frame, row| {
            draw_garbage(frame, own, row);
            let end = frame.column() + shared_width;
            self.draw_shared(frame, row);
            frame.space_until(end);
            draw_garbage(frame, opponent, row);
        })
    }

    fn draw_shared(&self, frame: &mut Frame, row: usize) {
        match row {
            0..=3 if self.has_hold => {
                let end = frame.column() + self.stage.width;
                draw_hold(frame, &self.queues[0], row);
                frame.space_until(end - PIECE_WIDTH);
                draw_hold(frame, &self.queues[1], row);
            }
            5 => draw_caption(frame, "SCORE", self.stage.width),
            6 => self.draw_numbers(frame, |player| player.score),
            8 => draw_caption(frame, "LINES", self.stage.width),
            9 => self.draw_numbers(frame, |player| player.lines),
            STAGE_TOP.. => (self.stage.draw_row)(frame, row - STAGE_TOP),
            _ => {}
        }
    }

    /// Puts a number of each player below their piece on hold.
    fn draw_numbers(&self, frame: &mut Frame, number: fn(&BoardSnapshot) -> u32) {
        // Nobody gets more points than fit in here, but an opponent can claim anything.
        let [own, opponent] = self
            .players
            .map(|player| format!("{:.PIECE_WIDTH$}", number(player).to_string()));
        // Numbers that cannot be exactly in the middle are closer to the board, on both sides.
        let end = frame.column() + self.stage.width;
        let margin = |number: &str| (PIECE_WIDTH - number.len()) / 2;
        frame.space(margin(&own));
        frame.put(&own);
        frame.space_until(end - margin(&opponent) - opponent.len());
        frame.put(&opponent);
    }
}

/// Draws one row of a bar that grows from the bottom, one row for each line.
fn draw_garbage(frame: &mut Frame, player: &BoardSnapshot, row: usize) {
    if row.saturating_add(player.pending_garbage as usize) >= VISIBLE_HEIGHT {
        frame.put_colored("█", ALERT);
    } else {
        frame.space(BAR_WIDTH);
    }
}
