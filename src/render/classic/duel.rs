use super::canvas::{Canvas, bold};
use super::layout::{Area, Column, Headline, PIECE_WIDTH, Page};
use super::palette::{ACCENT, ALERT, TEXT};
use super::playfield::{draw_caption, draw_hold, field_area, next_area};
use super::{keep, letters, panel};
use crate::render::duel::{Side, spacing};
use crate::render::panel::Tone;
use crate::render::{Duel, DuelState, news, text};
use crate::terminal::Frame;

/// Width of the bars that show garbage.
const BAR_WIDTH: usize = 1;
/// What is above this row in the middle never changes its place. Below is the stage for whatever is
/// going on: the countdown, line clears, a menu, the result.
const STAGE_TOP: usize = 11;

pub fn draw(frame: &mut Frame, duel: &Duel, state: &DuelState, keys: &str) {
    let settings = &duel.game.settings;
    let sides = duel.sides(!matches!(state, DuelState::Over { .. }));
    let [own, opponent] = &sides;
    let (gap, shared_width) = spacing(frame.size().0);
    let wins = text::wins(duel.wins);
    let mut page = Page {
        headline: Headline::title(),
        left: next_area(&own.queue, settings, 0, gap),
        columns: vec![
            Column::new("YOU", field_area(&own.field)),
            Column::new(&wins, Area::blank(BAR_WIDTH + shared_width + BAR_WIDTH)),
            Column::new("OPPONENT", field_area(&opponent.field)),
        ],
        right: next_area(&opponent.queue, settings, gap, 0),
        keys,
    };
    let stage: Box<dyn Fn(&mut Canvas)> = match *state {
        DuelState::Countdown(count) => Box::new(move |canvas| draw_count(canvas, count)),
        DuelState::Playing { .. } => {
            let shouted = news::headline(duel.game, false);
            if let Some(news) = &shouted {
                page.headline = Headline::new(news.lines.join(" "), Tone::Highlight);
            }
            let details = news::details(duel.game);
            keep(frame, duel.game, [&shouted, &details]);
            Box::new(move |canvas| {
                for (row, line) in details.iter().flat_map(|news| &news.lines).enumerate() {
                    canvas.put_centered(row, line, ACCENT);
                }
            })
        }
        DuelState::Menu(menu) => Box::new(move |canvas| panel::draw_inside(canvas, menu, true)),
        DuelState::Over { menu, .. } => {
            page.headline = Headline::new(&menu.content.title, menu.content.tone);
            let has_title = !page.announces(frame.size());
            Box::new(move |canvas| panel::draw_inside(canvas, menu, has_title))
        }
    };
    page.columns[1].area = Middle {
        sides: &sides,
        has_hold: settings.hold_enabled,
        width: shared_width,
        stage,
    }
    .into_area();
    page.draw(frame);
}

/// Seconds are left before the match begins, unless the host has not told how many.
fn draw_count(canvas: &mut Canvas, count: Option<u8>) {
    let text = count.map_or("...".to_string(), |count| count.to_string());
    let (width, center) = (canvas.width, canvas.width / 2);
    // The host decides where to start.
    if count.is_none() || letters::width(&text) > width {
        canvas.put_centered(canvas.height / 2, &text, ACCENT);
    } else {
        let top = (canvas.height - letters::HEIGHT) / 2;
        let mut place = canvas.part(top, 0, letters::HEIGHT, width);
        letters::draw(&mut place, center, &text, &[ACCENT]);
    }
}

/// What is between the boards: the same about both players, each on the side of their board.
struct Middle<'a> {
    sides: &'a [Side; 2],
    has_hold: bool,
    width: usize,
    stage: Box<dyn Fn(&mut Canvas) + 'a>,
}

impl<'a> Middle<'a> {
    /// What the players share, and next to the board of each the garbage that is on its way there.
    fn into_area(self) -> Area<'a> {
        Area::new(BAR_WIDTH + self.width + BAR_WIDTH, move |canvas| {
            let height = canvas.height;
            for (side, left) in self.sides.iter().zip([0, BAR_WIDTH + self.width]) {
                draw_garbage(&mut canvas.part(0, left, height, BAR_WIDTH), side);
            }
            self.draw_shared(&mut canvas.part(0, BAR_WIDTH, height, self.width));
        })
    }

    fn draw_shared(&self, canvas: &mut Canvas) {
        let (width, height) = (canvas.width, canvas.height);
        if self.has_hold {
            for (side, left) in self.sides.iter().zip([0, width - PIECE_WIDTH]) {
                draw_hold(&mut canvas.part(0, left, 4, PIECE_WIDTH), &side.queue);
            }
        }
        draw_caption(canvas, 5, "SCORE");
        self.draw_numbers(canvas, 6, |side| side.score);
        draw_caption(canvas, 8, "LINES");
        self.draw_numbers(canvas, 9, |side| side.lines);
        (self.stage)(&mut canvas.part(STAGE_TOP, 0, height - STAGE_TOP, width));
    }

    /// Puts a number of each player below their piece on hold.
    fn draw_numbers(&self, canvas: &mut Canvas, row: usize, number: fn(&Side) -> u32) {
        let [own, opponent] = self
            .sides
            .each_ref()
            .map(|side| text::grouped_within(PIECE_WIDTH, number(side)));
        // Numbers that cannot be exactly in the middle are closer to the board, on both sides.
        let margin = |number: &str| (PIECE_WIDTH - number.len()) / 2;
        canvas.put(row, margin(&own), &own, bold(TEXT));
        let end = canvas.width - margin(&opponent);
        canvas.put(row, end - opponent.len(), &opponent, bold(TEXT));
    }
}

/// Draws a bar that grows from the bottom, one row for each line.
fn draw_garbage(canvas: &mut Canvas, side: &Side) {
    let lines = canvas.height.min(side.pending_garbage as usize);
    for row in canvas.height - lines..canvas.height {
        canvas.put(row, 0, "█", ALERT);
    }
}
