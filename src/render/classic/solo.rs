use super::canvas::{Canvas, bold};
use super::layout::{Area, Column, GAP, Headline, LEFT_WIDTH, PANEL_WIDTH, PIECE_WIDTH, Page};
use super::palette::{ACCENT, FAINT, MUTED, TEXT};
use super::playfield::{draw_hold, field_area, next_area};
use super::{keep, panel};
use crate::game::{Game, GameMode, Progress};
use crate::render::board::Field;
use crate::render::{SoloState, news, text};
use crate::terminal::Frame;

/// Rows of the numbers right of the board, and of what there is above them. Everything has a fixed
/// place, so nothing jumps around. Below is the stage for whatever is going on.
const HOLD_HEIGHT: usize = 5;
const NUMBERS_HEIGHT: usize = 6;
/// The column in which the numbers themselves begin.
const VALUES_LEFT: usize = 6;

pub fn draw(frame: &mut Frame, game: &Game, state: &SoloState, keys: &str) {
    let queue = &game.queue();
    let field = if let SoloState::Over { .. } = state {
        // Nothing is going to land or to be cleared any more.
        Field::new(&game.snapshot())
    } else {
        Field::of_player(game)
    };
    let mut page = Page {
        headline: Headline::title(),
        left: next_area(queue, &game.settings, GAP, GAP),
        columns: vec![Column {
            progress: Progress::of(game).level,
            ..Column::new(text::mode(game.mode), field_area(&field))
        }],
        right: Area::blank(PANEL_WIDTH),
        keys,
    };
    let mut has_hold = game.settings.hold_enabled;
    let mut stage: Box<dyn Fn(&mut Canvas)> = Box::new(|_| {});
    match *state {
        SoloState::Playing { is_waiting, .. } => {
            let shouted = news::headline(game, is_waiting);
            if let Some(news) = &shouted {
                page.headline = Headline::news(news);
            }
            let details = news::details(game);
            if !is_waiting {
                keep(frame, game, [&shouted, &details]);
            } else if !page.announces(frame.size()) {
                // Otherwise the game would seem to be stuck.
                page.columns[0].name = "READY";
            }
            stage = Box::new(move |canvas| {
                for (row, line) in details.iter().flat_map(|news| &news.lines).enumerate() {
                    canvas.put(row, 0, line, ACCENT);
                }
            });
        }
        SoloState::Paused(menu) => {
            let content = menu.content;
            page.headline = Headline::new(&content.title, content.tone);
            page.left = Area::blank(LEFT_WIDTH);
            page.columns[0].area = panel::area(menu);
            if !page.announces(frame.size()) {
                page.columns[0].name = &content.title;
            }
            has_hold = false;
        }
        SoloState::Over { menu, .. } => {
            let content = menu.content;
            page.headline = Headline::new(&content.title, content.tone);
            let has_title = !page.announces(frame.size());
            stage = Box::new(move |canvas| panel::draw_inside(canvas, menu, has_title));
        }
    }
    page.right = Area::new(PANEL_WIDTH, move |canvas| {
        let (width, height) = (canvas.width - GAP, canvas.height);
        if has_hold {
            draw_hold(&mut canvas.part(0, GAP, HOLD_HEIGHT, PIECE_WIDTH), queue);
        }
        draw_numbers(
            &mut canvas.part(HOLD_HEIGHT, GAP, NUMBERS_HEIGHT, width),
            game,
        );
        let top = HOLD_HEIGHT + NUMBERS_HEIGHT;
        stage(&mut canvas.part(top, GAP, height - top, width));
    });
    page.draw(frame);
}

/// The numbers. Below them is how much of the way the last one has covered.
fn draw_numbers(canvas: &mut Canvas, game: &Game) {
    let time = game.time_remaining().unwrap_or(game.elapsed());
    let time = ("TIME", text::time(time));
    let room = canvas.width - VALUES_LEFT;
    let score = ("SCORE", text::grouped_within(room, game.score));
    let lines = match game.goal() {
        Some(goal) => ("LINES", format!("{} / {goal}", game.lines)),
        None => ("LINES", game.lines.to_string()),
    };
    let level = ("LEVEL", game.level.to_string());
    let numbers = match game.mode {
        GameMode::Marathon | GameMode::Endless | GameMode::Versus => vec![score, level, lines],
        GameMode::Sprint => vec![time, level, lines],
        GameMode::Ultra => vec![score, level, lines, time],
        // There is only one level.
        GameMode::Zen => vec![score, lines],
    };
    for (row, (name, value)) in numbers.iter().enumerate() {
        canvas.put(row, 0, name, MUTED);
        canvas.put(row, VALUES_LEFT, value, bold(TEXT));
    }
    if let Some(progress) = Progress::of(game).goal {
        let done = (progress * canvas.width as f32).round() as usize;
        let row = numbers.len();
        canvas.put(row, 0, &"━".repeat(done), ACCENT);
        canvas.put(row, done, &"─".repeat(canvas.width - done), FAINT);
    }
}
