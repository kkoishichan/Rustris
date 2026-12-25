//! What happens, as it sounds. Tunes are made of the chord that the music has reached, unless they
//! bring bad news.

use super::band::Band;
use super::instruments::*;
use super::notation::Chord;
use super::synth::{Instrument, Note};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Move,
    Rotate,
    HardDrop,
    Hold,
    Lock,
    LineClear(u32),
    LevelUp,
    /// The stack had to go, but the game goes on.
    Emptied,
    GameOver,
    MenuMove,
    MenuSelect,
    MenuBack,
    Pause,
    Resume,
    TSpinMini,
    TSpin,
    TSpinClear(u32),
    AllClear,
    Combo(u32),
    BackToBack,
    /// A game has reached its end, and not the player.
    Clear,
    NewRecord,
    /// A second of the countdown.
    Count,
    /// The game starts.
    Go,
    /// One of the last seconds.
    Tick,
    /// Garbage is on its way to the player, or to the opponent.
    GarbageReceived,
    GarbageSent,
    GarbageRising,
    VersusWin,
    VersusLose,
}

/// Combos sound higher and higher up to this one.
const MAX_COMBO: u32 = 10;
/// Most tunes begin above the second of these: the C in the middle of a piano, and the next one.
const LOW: i32 = 60;
const HIGH: i32 = 72;

/// Where the notes of an effect are written down.
struct Sheet<'a> {
    chord: &'a Chord,
    /// Seconds until the effect begins.
    start: f32,
    notes: Vec<Note>,
}

impl Sheet<'_> {
    fn hit(&mut self, instrument: &'static Instrument, pitch: i32, delay: f32, gain: f32) {
        self.note(instrument, pitch, delay, 0.1, gain, 0.0);
    }

    fn note(
        &mut self,
        instrument: &'static Instrument,
        pitch: i32,
        delay: f32,
        length: f32,
        gain: f32,
        pan: f32,
    ) {
        self.notes.push(Note {
            instrument,
            pitch: pitch as f32,
            delay: self.start + delay,
            length,
            gain,
            pan,
            jumps: [0.0; 4],
        });
    }

    /// Pitches one after the other, this many seconds apart.
    fn run(&mut self, instrument: &'static Instrument, pitches: &[i32], gap: f32, gain: f32) {
        for (i, &pitch) in pitches.iter().enumerate() {
            // They wander a little from one ear to the other.
            let pan = [-0.25, 0.25][i % 2];
            self.note(instrument, pitch, i as f32 * gap, gap, gain, pan);
        }
    }

    /// The same with notes of the chord, counted from the lowest one above `HIGH`.
    fn climb(
        &mut self,
        instrument: &'static Instrument,
        rungs: impl IntoIterator<Item = usize>,
        gap: f32,
        gain: f32,
    ) {
        self.climb_from(HIGH, instrument, rungs, gap, gain);
    }

    fn climb_from(
        &mut self,
        lowest: i32,
        instrument: &'static Instrument,
        rungs: impl IntoIterator<Item = usize>,
        gap: f32,
        gain: f32,
    ) {
        let rungs = rungs.into_iter();
        let pitches: Vec<i32> = rungs.map(|rung| self.chord.rung(rung, lowest)).collect();
        self.run(instrument, &pitches, gap, gain);
    }

    /// The whole chord at once.
    fn chord(&mut self, instrument: &'static Instrument, lowest: i32, delay: f32, gain: f32) {
        for pitch in self.chord.within(lowest) {
            self.note(instrument, pitch, delay, 0.5, gain, 0.0);
        }
    }
}

/// The notes of effects that happen at the same time. They start one after the other, or nobody could
/// tell them apart.
pub fn notes(effects: &[Sfx], band: Band, chord: &Chord) -> Vec<Note> {
    let mut sheet = Sheet {
        chord,
        start: 0.0,
        notes: Vec::new(),
    };
    for &effect in effects {
        match band {
            Band::Chips => chips(effect, &mut sheet),
            Band::Night => night(effect, &mut sheet),
        }
        sheet.start += match effect {
            Sfx::HardDrop | Sfx::Lock => 0.03,
            Sfx::LineClear(lines) | Sfx::TSpinClear(lines) => 0.1 + 0.05 * lines as f32,
            Sfx::Combo(_) | Sfx::BackToBack => 0.12,
            Sfx::AllClear => 0.3,
            _ => 0.0,
        };
    }
    sheet.notes
}

fn chips(effect: Sfx, sheet: &mut Sheet) {
    match effect {
        Sfx::Move => sheet.hit(&BLIP, 69, 0.0, 0.5),
        Sfx::Rotate => sheet.climb(&BLIP, [0, 1], 0.025, 0.6),
        Sfx::HardDrop => {
            sheet.hit(&BOOM, 45, 0.0, 0.9);
            sheet.hit(&CRASH, 60, 0.0, 0.7);
        }
        Sfx::Hold => sheet.climb(&BLIP, [1, 2], 0.03, 0.8),
        Sfx::Lock => sheet.hit(&BOOM, 57, 0.0, 0.4),
        Sfx::LineClear(4..) => {
            sheet.hit(&CRASH, 60, 0.0, 1.0);
            sheet.climb(&BEEP, 2..7, 0.05, 1.0);
        }
        Sfx::LineClear(lines) => sheet.climb(&BEEP, 0..=lines as usize, 0.045, 0.9),
        Sfx::LevelUp => sheet.climb(&BEEP, 0..5, 0.065, 0.9),
        Sfx::Emptied => sheet.climb(&BLIP, (0..8).rev(), 0.06, 0.6),
        Sfx::GameOver | Sfx::VersusLose => sheet.run(&BEEP, &[69, 66, 63, 59], 0.17, 1.0),
        Sfx::MenuMove => sheet.climb(&BLIP, [1], 0.1, 0.5),
        Sfx::MenuSelect => sheet.climb(&BEEP, [0, 2, 3], 0.045, 0.7),
        Sfx::MenuBack => sheet.climb_from(LOW, &BEEP, [3, 1], 0.045, 0.7),
        Sfx::Pause => sheet.climb_from(LOW, &BEEP, [2, 1], 0.07, 0.8),
        Sfx::Resume => sheet.climb_from(LOW, &BEEP, [1, 2], 0.07, 0.8),
        Sfx::TSpinMini => sheet.climb(&BLIP, [1, 2, 1], 0.035, 0.9),
        Sfx::TSpin => sheet.climb(&BEEP, [0, 2, 3], 0.035, 0.9),
        Sfx::TSpinClear(lines) => sheet.climb(&BEEP, 1..lines as usize + 4, 0.045, 1.0),
        Sfx::AllClear => sheet.climb(&BEEP, [3, 4, 5, 6, 5, 6, 7], 0.05, 1.0),
        Sfx::Combo(combo) => {
            let rung = combo.min(MAX_COMBO) as usize;
            sheet.climb_from(LOW, &BEEP, [rung, rung + 1], 0.035, 0.8);
        }
        Sfx::BackToBack => sheet.climb(&BEEP, [3, 4, 5], 0.035, 0.8),
        Sfx::Clear | Sfx::VersusWin => sheet.climb(&BEEP, FANFARE, 0.09, 1.0),
        Sfx::NewRecord => {
            let finale = FANFARE.into_iter().chain([4, 5, 6]);
            sheet.climb(&BEEP, finale, 0.09, 1.0);
        }
        Sfx::Count => sheet.hit(&BEEP, 69, 0.0, 0.9),
        Sfx::Go => sheet.climb(&BEEP, [3], 0.12, 1.0),
        Sfx::Tick => sheet.climb(&BLIP, [3], 0.1, 0.7),
        Sfx::GarbageReceived => sheet.run(&BEEP, &[55, 49], 0.06, 0.8),
        Sfx::GarbageSent => sheet.climb_from(LOW, &BLIP, [2, 4, 5], 0.03, 0.8),
        Sfx::GarbageRising => {
            sheet.hit(&BOOM, 38, 0.0, 0.8);
            sheet.hit(&CRASH, 60, 0.0, 0.6);
        }
    }
}

/// The rungs of what victory sounds like, and of what glitters in the air.
const FANFARE: [usize; 6] = [0, 1, 2, 3, 2, 3];
const SPARKS: [usize; 12] = [3, 5, 4, 6, 5, 7, 6, 8, 7, 9, 8, 9];

fn night(effect: Sfx, sheet: &mut Sheet) {
    match effect {
        Sfx::Move => sheet.hit(&TICK, 86, 0.0, 0.6),
        Sfx::Rotate => sheet.run(&KNOCK, &[76, 81], 0.02, 0.4),
        Sfx::HardDrop => {
            sheet.hit(&THUMP, 36, 0.0, 0.9);
            sheet.hit(&DUST, 60, 0.0, 0.8);
        }
        Sfx::Hold => {
            sheet.hit(&WIND, 60, 0.0, 0.8);
            sheet.climb(&CHIME, [1, 2], 0.05, 0.7);
        }
        Sfx::Lock => {
            sheet.hit(&THUMP, 43, 0.0, 0.35);
            sheet.hit(&TICK, 79, 0.0, 0.4);
        }
        Sfx::LineClear(lines) => {
            let lines = lines.min(4);
            sheet.hit(&WIND, 60, 0.0, 0.3 + 0.15 * lines as f32);
            sheet.climb(&CHIME, 0..lines as usize + 2, 0.06, 0.75);
            if lines == 4 {
                sheet.hit(&THUMP, 31, 0.0, 1.0);
                sheet.chord(&SWELL, 60, 0.0, 1.0);
                sheet.climb(&GLITTER, 3..10, 0.045, 0.9);
            }
        }
        Sfx::LevelUp => {
            sheet.climb(&CHIME, [0, 1, 2, 3, 4, 6], 0.08, 0.7);
            sheet.chord(&SWELL, 60, 0.4, 0.8);
        }
        Sfx::Emptied => {
            sheet.hit(&WIND, 60, 0.0, 0.8);
            sheet.climb(&CHIME, (0..8).rev(), 0.09, 0.55);
        }
        Sfx::GameOver | Sfx::VersusLose => {
            sheet.run(&HORN, &[57, 54, 51, 47], 0.26, 1.1);
            sheet.run(&CHIME, &[69, 66, 63, 59], 0.26, 0.9);
            sheet.hit(&THUMP, 31, 0.78, 0.8);
        }
        Sfx::MenuMove => sheet.hit(&KNOCK, 72, 0.0, 0.4),
        Sfx::MenuSelect => {
            sheet.hit(&KNOCK, 76, 0.0, 0.4);
            sheet.climb(&CHIME, [1, 3], 0.06, 0.5);
        }
        Sfx::MenuBack => sheet.climb(&CHIME, [2, 0], 0.06, 0.6),
        Sfx::Pause => sheet.climb_from(LOW, &CHIME, [4, 2, 1], 0.08, 0.7),
        Sfx::Resume => sheet.climb_from(LOW, &CHIME, [1, 2, 4], 0.08, 0.7),
        Sfx::TSpinMini => sheet.run(&KNOCK, &[84, 79, 84], 0.04, 0.8),
        Sfx::TSpin => {
            sheet.hit(&WIND, 60, 0.0, 0.7);
            sheet.run(&KNOCK, &[74, 79, 84, 79, 84, 91], 0.03, 0.6);
        }
        Sfx::TSpinClear(lines) => {
            night(Sfx::TSpin, sheet);
            sheet.chord(&SWELL, 60, 0.05, 0.9);
            sheet.climb(&CHIME, 2..lines as usize + 5, 0.055, 0.85);
        }
        Sfx::AllClear => {
            sheet.chord(&SWELL, 60, 0.0, 1.0);
            sheet.climb(&CHIME, 0..9, 0.06, 0.8);
            sheet.climb(&GLITTER, SPARKS, 0.045, 1.0);
        }
        Sfx::Combo(combo) => {
            let rung = combo.min(MAX_COMBO) as usize;
            sheet.climb_from(LOW, &CHIME, [rung, rung + 1], 0.05, 0.8);
        }
        Sfx::BackToBack => sheet.climb(&GLITTER, [4, 6, 8], 0.05, 1.0),
        Sfx::Clear | Sfx::VersusWin => fanfare(sheet),
        Sfx::NewRecord => {
            fanfare(sheet);
            sheet.start += 0.75;
            sheet.climb(&GLITTER, SPARKS, 0.06, 1.0);
            sheet.start -= 0.75;
        }
        Sfx::Count => {
            sheet.hit(&CHIME, 69, 0.0, 1.0);
            sheet.hit(&THUMP, 38, 0.0, 0.5);
        }
        Sfx::Go => {
            sheet.climb(&CHIME, [0, 2, 3], 0.03, 0.7);
            sheet.hit(&THUMP, 33, 0.0, 0.7);
        }
        Sfx::Tick => sheet.hit(&KNOCK, 86, 0.0, 0.7),
        Sfx::GarbageReceived => {
            sheet.note(&HORN, 50, 0.0, 0.1, 0.8, 0.5);
            sheet.note(&HORN, 49, 0.09, 0.1, 0.9, 0.2);
        }
        Sfx::GarbageSent => {
            // From the player over to the opponent.
            for (i, pan) in [-0.6, 0.0, 0.6].into_iter().enumerate() {
                sheet.note(&WIND, 60, i as f32 * 0.07, 0.1, 1.2, pan);
            }
        }
        Sfx::GarbageRising => {
            sheet.hit(&DUST, 60, 0.0, 1.0);
            sheet.run(&THUMP, &[31, 33], 0.06, 0.7);
        }
    }
}

fn fanfare(sheet: &mut Sheet) {
    sheet.climb(&CHIME, FANFARE, 0.11, 0.9);
    for (rung, delay) in FANFARE.into_iter().zip([0.0, 0.11, 0.22, 0.33, 0.44, 0.55]) {
        sheet.hit(&HORN, sheet.chord.rung(rung, LOW), delay, 0.5);
    }
    sheet.chord(&SWELL, 60, 0.33, 0.8);
    sheet.chord(&SWELL, 60, 0.55, 1.0);
}

#[cfg(test)]
mod tests {
    use super::super::score::Score;
    use super::*;
    use crate::game::GameMode;

    const ALL: &[Sfx] = &[
        Sfx::Move,
        Sfx::Rotate,
        Sfx::HardDrop,
        Sfx::Hold,
        Sfx::Lock,
        Sfx::LineClear(1),
        Sfx::LineClear(4),
        Sfx::LevelUp,
        Sfx::Emptied,
        Sfx::GameOver,
        Sfx::MenuMove,
        Sfx::MenuSelect,
        Sfx::MenuBack,
        Sfx::Pause,
        Sfx::Resume,
        Sfx::TSpinMini,
        Sfx::TSpin,
        Sfx::TSpinClear(1),
        Sfx::TSpinClear(3),
        Sfx::AllClear,
        Sfx::Combo(1),
        Sfx::Combo(100),
        Sfx::BackToBack,
        Sfx::Clear,
        Sfx::NewRecord,
        Sfx::Count,
        Sfx::Go,
        Sfx::Tick,
        Sfx::GarbageReceived,
        Sfx::GarbageSent,
        Sfx::GarbageRising,
        Sfx::VersusWin,
        Sfx::VersusLose,
    ];

    #[test]
    fn everything_can_be_heard_with_every_chord() {
        for mode in GameMode::ALL {
            for band in [Band::Chips, Band::Night] {
                for (_, chord) in &Score::of(mode, band).chords {
                    for &effect in ALL {
                        let notes = notes(&[effect], band, chord);
                        assert!(!notes.is_empty(), "{effect:?}");
                        let is_fine = |note: &Note| (30.0..=112.0).contains(&note.pitch);
                        assert!(notes.iter().all(is_fine), "{effect:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn effects_at_the_same_time_start_one_after_the_other() {
        let chord = Chord::at_rest();
        let effects = [
            Sfx::HardDrop,
            Sfx::LineClear(4),
            Sfx::Combo(2),
            Sfx::LevelUp,
        ];
        for band in [Band::Chips, Band::Night] {
            let start = |count: usize| {
                let all = notes(&effects[..count], band, &chord);
                let before = notes(&effects[..count - 1], band, &chord).len();
                all[before].delay
            };
            assert!([1, 2, 3, 4].map(start).is_sorted_by(|a, b| a < b));
        }
    }
}
