//! Menus and messages.

use super::canvas::{Canvas, bold};
use super::layout::{Area, Column, Headline, LEFT_WIDTH, PANEL_WIDTH, Page};
use super::palette::{ACCENT, MUTED, ON_ACCENT, TEXT, tone_color};
use crate::render::panel::{Content, Line, Menu, Value};
use crate::terminal::Frame;

/// Draws a panel on a page of its own. Its box is where a solo game has the board.
pub fn draw(frame: &mut Frame, menu: Menu, keys: &str) {
    Page {
        headline: Headline::title(),
        left: Area::blank(LEFT_WIDTH),
        columns: vec![Column::new(&menu.content.title, area(menu))],
        right: Area::blank(PANEL_WIDTH),
        keys,
    }
    .draw(frame);
}

/// The inside of the box around a panel. The title belongs into the border.
pub fn area(menu: Menu<'_>) -> Area<'_> {
    Area::new(PANEL_WIDTH, move |canvas| draw_inside(canvas, menu, false))
}

/// A panel as a part of another page. There is no border, so the title goes above it, unless that is
/// already there in large letters.
pub fn draw_inside(canvas: &mut Canvas, menu: Menu, has_title: bool) {
    let Content {
        title, tone, lines, ..
    } = menu.content;
    let title_height = if has_title && !title.is_empty() { 2 } else { 0 };
    // Where there is nothing but items, they get more space.
    let is_simple = lines.iter().all(|line| matches!(line, Line::Items(_)));
    let distance = if is_simple && 2 * lines.len() <= canvas.height {
        2
    } else {
        1
    };
    let rows = |line: &Line| match line {
        Line::Hint(halves) => halves.len(),
        _ => distance,
    };
    let height = title_height + lines.iter().map(rows).sum::<usize>();
    let top = (canvas.height + distance - 1).saturating_sub(height) / 2;
    if title_height > 0 {
        canvas.put_centered(top, title, tone_color(*tone));
    }

    // What is typed starts in the same column everywhere.
    let width = canvas.width;
    let input_widths = lines.iter().map(|line| match line {
        Line::Input { max_len, .. } => max_len + 1,
        _ => 0,
    });
    let input_width = input_widths.max().unwrap_or(0);
    let indent = width.saturating_sub(input_width) / 2;
    let mut row = top + title_height;
    for (i, line) in lines.iter().enumerate() {
        let mut place = canvas.part(row, 0, rows(line), width);
        draw_line(&mut place, line, menu.selected(i), indent);
        row += rows(line);
    }
}

/// Draws a line that has the whole canvas for itself.
fn draw_line(canvas: &mut Canvas, line: &Line, selected: Option<usize>, indent: usize) {
    let width = canvas.width;
    match line {
        Line::Text(text, tone) => canvas.put_centered(0, text, tone_color(*tone)),
        Line::Hint(halves) => {
            for (row, half) in halves.iter().enumerate() {
                canvas.put_centered(row, half, MUTED);
            }
        }
        Line::Label(text) => canvas.put(0, indent, text, MUTED),
        Line::Items(labels) => {
            let width = width / labels.len();
            for (i, label) in labels.iter().enumerate() {
                let mut place = canvas.part(0, i * width, 1, width);
                draw_item(&mut place, label, selected == Some(i));
            }
        }
        Line::Choice(name, value) => {
            draw_item(canvas, &choice(name, value, width), selected.is_some());
        }
        Line::Input { text, .. } if selected.is_some() => {
            canvas.fill(ACCENT);
            canvas.put(0, indent, &format!("{text}█"), bold(ON_ACCENT));
        }
        Line::Input { text, .. } => canvas.put(0, indent, text, TEXT),
        Line::Pair(name, value) => {
            let mut inside = canvas.part(0, 1, 1, width.saturating_sub(2));
            inside.put(0, 0, name, MUTED);
            let room = inside.width.saturating_sub(name.chars().count());
            let value: String = value.chars().take(room).collect();
            inside.put(0, inside.width - value.chars().count(), &value, TEXT);
        }
    }
}

/// Draws something that can be selected. The cursor is as wide as the canvas.
pub fn draw_item(canvas: &mut Canvas, text: &str, is_selected: bool) {
    if is_selected {
        canvas.fill(ACCENT);
        canvas.put_centered(0, text, bold(ON_ACCENT));
    } else {
        canvas.put_centered(0, text, TEXT);
    }
}

/// A name and its value, for a canvas of this width.
fn choice(name: &str, value: &Value, width: usize) -> String {
    if width < PANEL_WIDTH {
        format!("{name} <{value:^5}>")
    } else {
        format!("{name:<8}<{value:^7}>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Setting, Settings};
    use crate::render::text;

    #[test]
    fn everything_about_a_setting_fits_into_a_panel() {
        for setting in Setting::all() {
            for line in text::about_setting(setting) {
                // Text should not touch the box.
                assert!(line.chars().count() <= PANEL_WIDTH - 2, "{line}");
            }
            for up in [true, false] {
                let mut settings = Settings::default();
                for _ in 0..100 {
                    setting.adjust(&mut settings, up);
                    // The mark of a changed value needs room as well.
                    let (name, value) = text::setting(setting, &settings);
                    let line = choice(&format!("{name}*"), &value, PANEL_WIDTH);
                    assert_eq!(line.len(), 17, "{line}");
                }
            }
        }
    }
}
