//! Who plays the songs, and how. There are two bands: one out of an old console, and one that goes with
//! a landscape at night.

use std::f32::consts::PI;
use std::sync::OnceLock;

use super::instruments::*;
use super::notation::{self, Chord, Timed};
use super::songs::{
    ARCHING, BEAT, CASCADING, RUNNING, STRIDING, Section, Song, THIRDS_BELOW, WALKING,
};
use super::synth::Instrument;
use crate::game::GameMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Band {
    /// The sound of the consoles that these games come from.
    #[default]
    Chips,
    /// Strings, bells and drums in a wide room.
    Night,
}

/// What a player plays.
#[derive(Clone, Copy)]
enum Line {
    /// The tune or what goes along with it, this many octaves higher than it is written.
    Tune(i32),
    Second(i32),
    /// Notes that nobody else has, written like a tune, this many octaves higher.
    Own(&'static str, i32),
    /// The same with other notes for each section of the song. All of them are equally loud, since a
    /// console has one voice that knows only one loudness.
    Each(&'static [&'static str]),
    /// Two voices of their own in all octaves at once, of which the highest and the lowest can hardly
    /// be heard. When they go down all the time, nobody notices that they never get anywhere.
    Endless([&'static str; 2]),
    /// The notes of the chord one after the other. Each character is a sixteenth: a digit starts a
    /// note, see `Chord::step`, `-` holds it, and `.` is a rest. The number is the lowest pitch.
    Steps(&'static str, i32),
    /// The same with the notes of a chord that is written out.
    Pieces(&'static str, i32),
    /// All of these notes but the lowest at every `x`.
    Above(&'static str),
    /// The whole chord at every `x`, within one octave from this pitch on.
    Strokes(&'static str, i32),
    /// The whole chord for as long as it lasts.
    Chords(i32),
    /// A single voice at every `x` that jumps between the notes of the chord, from this pitch on.
    Flutter(&'static str, i32),
    /// A drum of this pitch: `X`, `x` and `o` are loud, normal and soft strokes.
    Beat(&'static str, i32),
}

#[derive(Clone, Copy)]
struct Part {
    player: &'static Instrument,
    line: Line,
    gain: f32,
    /// From -1 on the left to 1 on the right.
    pan: f32,
    /// How exciting it has to get until this part joins in, from 0 to 1, and until it gives way to
    /// another one.
    from: f32,
    until: f32,
    /// An `x` for every section of the song in which it plays. It plays in all of them if this is
    /// empty.
    during: &'static str,
    /// Beats behind the others, for an echo.
    late: f32,
    /// How much of the length of a note is heard. The rest is silence.
    held: f32,
    /// Only the notes that begin at an `x` are played, or all of them if this is empty.
    only: &'static str,
    /// Notes are struck again after this many sixteenths, as on a balalaika, but not if this is 0.
    strumming: f32,
}

const fn part(player: &'static Instrument, line: Line, gain: f32, pan: f32) -> Part {
    Part {
        player,
        line,
        gain,
        pan,
        from: 0.0,
        until: f32::INFINITY,
        during: "",
        late: 0.0,
        held: 1.0,
        only: "",
        strumming: 0.0,
    }
}

impl Part {
    const fn from(self, from: f32) -> Self {
        Self { from, ..self }
    }

    const fn until(self, until: f32) -> Self {
        Self { until, ..self }
    }

    const fn during(self, during: &'static str) -> Self {
        Self { during, ..self }
    }

    const fn late(self, late: f32) -> Self {
        Self { late, ..self }
    }

    const fn held(self, held: f32) -> Self {
        Self { held, ..self }
    }

    const fn only(self, only: &'static str) -> Self {
        Self { only, ..self }
    }

    const fn strumming(self, strumming: f32) -> Self {
        Self { strumming, ..self }
    }
}

use Line::{
    Above, Beat, Chords, Each, Endless, Flutter, Own, Pieces, Second, Steps, Strokes, Tune,
};

/// The pitches of a large and a smaller drum. For what hisses it does not matter.
const LOW: i32 = 33;
const MIDDLE: i32 = 43;

static KOROBEINIKI_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0),
    part(&CHIP_LEAD, Tune(0), 0.28, 0.6).late(0.75),
    part(&CHIP_ALTO, Second(0), 1.0, -0.35),
    part(&CHIP_BASS, Steps("0.3.0.3.0.3.0.3.", 36), 1.0, 0.0).during("xx.x"),
    part(&CHIP_BASS, Steps("0.2.0.2.0.2.0.2.", 36), 1.0, 0.0).during("..x."),
    part(&CHIP_PLUCK, Steps("3.4.5.4.3.4.5.4.", 60), 0.3, 0.4).during("..x."),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, 0.2).from(0.15),
    part(&CHIP_KICK, Beat("x.......x.......", 38), 1.0, 0.0).from(0.3),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.3),
    part(&CHIP_HAT, Beat("o.x.o.x.o.x.o.xx", 60), 0.8, 0.2).from(0.6),
];

static KOROBEINIKI_NIGHT: &[Part] = &[
    part(&BALALAIKA, Tune(0), 1.0, -0.1).during("x..x"),
    part(&BALALAIKA, Second(0), 0.45, 0.35).during("xx.x"),
    part(&FIDDLE, Tune(0), 1.0, 0.0).during(".x.."),
    part(&FIDDLE, Tune(-1), 1.0, -0.2).during("..x."),
    part(&FIDDLE, Second(-1), 0.6, 0.3).during("..x."),
    part(&HARP, Steps("0.2.3.4.5.4.3.2.", 45), 0.5, 0.3).during("..x."),
    part(&HARP, Strokes("..x...x...x...x.", 57), 0.32, 0.25).during("xx.x"),
    part(&MIST, Chords(57), 1.0, 0.0),
    part(&DEEP, Steps("0--.2--.0--.2--.", 36), 1.0, 0.0),
    part(&SHAKER, Beat("x.o.x.o.x.o.x.o.", 60), 1.0, 0.3).from(0.12),
    part(&FRAME_DRUM, Beat("x.......x.....o.", MIDDLE), 1.0, 0.0).from(0.25),
    part(&SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.4),
    part(&KICK, Beat("x...x...x...x...", LOW), 1.0, 0.0).from(0.55),
    part(&CELESTA, Tune(1), 0.9, 0.3).from(0.7).during("xx.x"),
    part(&FIDDLE, Tune(0), 0.5, 0.0).from(0.7).during("x..x"),
];

/// Bass and chords in the first theme strike on the beat at first, and then between the beats.
const LEAPING: &str = "0....... 0.0.0... 0....... 0.0.0.0. ..0...0. ..0...0. ..0...0. ..0.0...";
/// The same for the way back, and for the whirl at the end.
const TURNING: &str = "0.0---0- --0---0. 0.0---0- --0---0. 0.0---0. 0.0---0. 0.0.0.0. 0.0.0...";
const WHIRLING: &str = "..0...0. ..0...0. ..0...0. ..0...0. ..0...0. ..0...0. ..0...0. ..0...0.
                        ..0...0. ..0...0. ..0...0. ..0...0. ..0...0. ..0...0. ..0...0. ..0.0...";
/// Where all of them strike together on the way back, and when the theme returns.
const BLOWS: &str = "x....... ......x. x....... ......x. x.....x. x.....x. x.x.x.x. x.x.x...";
const OUTBURSTS: &str = "x....... ....x... x....... ........ ........ ........ ........ ........";
/// The snare drum in the first theme, and when that returns. Then it has the rhythm of the tune.
const TAPPING: &str = "....x... ....X... ....x... ....x.x. ..x...x. ..x...x. ..x...x. ..x.x...";
const RATTLING: &str = "x.oox.x. x.x.X... x.oox.x. x.x.x... o.x.o.x. o.x.o.x. o.x.o.x. x.x.x...";
/// The same for the middle, and for the whirl, which ends with a roll and three strokes.
const ROLLING: &str = "o.x.o.x. o.x.o.x. o.x.o.x. o.x.o.x. oox.oox. oox.oox. oox.oox. oox.oox.
                       ooxoooxo ooxoooxo ooxoooxo ooxoooxo ooxoooxo ooxoooxo ooxoooxo x.x.x...";

static TREPAK_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.6)
        .late(0.25)
        .during("xxxx..xxxx"),
    part(&CHIP_PLUCK, Tune(1), 0.35, 0.4).during("..xx...xxx"),
    part(&CHIP_ALTO, Second(0), 1.0, -0.35),
    part(&CHIP_BASS, Tune(-1), 1.0, 0.0).during("....xx...."),
    part(&CHIP_BASS, Steps(LEAPING, 36), 1.0, 0.0).during("xxxx...xx."),
    part(&CHIP_BASS, Steps(TURNING, 36), 1.0, 0.0).during("......x..."),
    part(&CHIP_BASS, Steps(WHIRLING, 36), 1.0, 0.0).during(".........x"),
    part(&CHIP_PLUCK, Strokes(LEAPING, 55), 0.26, -0.2).during("xxxx...xx."),
    part(&CHIP_PLUCK, Strokes(TURNING, 55), 0.26, -0.2).during("......x..."),
    part(&CHIP_PLUCK, Strokes(WHIRLING, 55), 0.32, -0.2).during(".........x"),
    part(&CHIP_PLUCK, Strokes("x...x...", 66), 0.2, -0.5).during("....xx...."),
    part(&CHIP_PLUCK, Strokes("..x...x.", 66), 0.2, 0.5).during("....x....."),
    part(&CHIP_PLUCK, Strokes("..x...x.", 78), 0.15, 0.5).during(".....x...."),
    part(&CHIP_ALTO, Strokes(BLOWS, 67), 0.4, 0.3).during("......x..."),
    part(&CHIP_ALTO, Strokes(OUTBURSTS, 67), 0.4, 0.3).during(".......xx."),
    part(&CHIP_HAT, Beat("x.oox.oo", 60), 1.0, 0.2).from(0.15),
    part(&CHIP_KICK, Beat("x...x...", 38), 0.8, 0.0)
        .from(0.3)
        .during("xxxxxx.xxx"),
    part(&CHIP_KICK, Beat(BLOWS, 38), 0.8, 0.0)
        .from(0.3)
        .during("......x..."),
    part(&CHIP_SNARE, Beat(TAPPING, 60), 1.0, 0.0)
        .from(0.45)
        .during("xxxx......"),
    part(&CHIP_SNARE, Beat(BLOWS, 60), 1.0, 0.0)
        .from(0.45)
        .during("......x..."),
    part(&CHIP_SNARE, Beat(RATTLING, 60), 1.0, 0.0)
        .from(0.45)
        .during(".......xx."),
    part(&CHIP_SNARE, Beat(ROLLING, 60), 1.0, 0.0)
        .from(0.45)
        .during("....xx...x"),
    part(&CHIP_HAT, Beat("xoxoxoxo", 60), 0.8, -0.2)
        .from(0.75)
        .during("xxxxxx.xxx"),
];

static TREPAK_NIGHT: &[Part] = &[
    part(&PIZZICATO, Tune(0), 1.1, -0.15).during("xx........"),
    part(&BALALAIKA, Tune(0), 0.75, -0.15).during("..xx..xxxx"),
    part(&ACCORDION, Tune(0), 0.7, -0.1).during("xxxx..xxxx"),
    part(&WHISTLE, Tune(1), 0.5, 0.15).during("..xx...xxx"),
    part(&BRASS, Tune(0), 1.2, 0.0).during("....xx...."),
    part(&DEEP, Tune(-1), 1.0, 0.0).during("....xx...."),
    part(&BRASS, Second(0), 0.7, 0.3).during(".x.x.....x"),
    part(&ACCORDION, Second(0), 0.5, 0.35).during("x.x.xxxxx."),
    part(&DEEP, Steps(LEAPING, 36), 1.0, 0.0).during("xxxx...xx."),
    part(&DEEP, Steps(TURNING, 36), 1.0, 0.0).during("......x..."),
    part(&DEEP, Steps(WHIRLING, 36), 1.0, 0.0).during(".........x"),
    part(&PIZZICATO, Strokes(LEAPING, 55), 0.26, 0.3).during("xxxx...xx."),
    part(&ACCORDION, Strokes(TURNING, 55), 0.3, -0.3).during("......x..."),
    part(&PIZZICATO, Strokes(WHIRLING, 55), 0.3, 0.3).during(".........x"),
    part(&PIZZICATO, Strokes("x...x...", 66), 0.3, -0.6).during("....xx...."),
    part(&PIZZICATO, Strokes("..x...x.", 66), 0.3, 0.6).during("....x....."),
    part(&WHISTLE, Strokes("..x...x.", 78), 0.3, 0.6).during(".....x...."),
    part(&BRASS, Strokes(BLOWS, 67), 0.4, 0.3).during("......x..."),
    part(&BRASS, Strokes(OUTBURSTS, 55), 0.5, -0.3).during(".......xx."),
    part(&SHAKER, Beat("x.oox.oo", 60), 1.0, 0.3).from(0.12),
    part(&FRAME_DRUM, Beat("x...x.o.", MIDDLE), 0.9, 0.0)
        .from(0.25)
        .during("xxxxxx.xxx"),
    part(&FRAME_DRUM, Beat(BLOWS, MIDDLE), 0.9, 0.0)
        .from(0.25)
        .during("......x..."),
    part(&SNARE, Beat(TAPPING, 60), 1.0, 0.0)
        .from(0.4)
        .during("xxxx......"),
    part(&SNARE, Beat(BLOWS, 60), 1.0, 0.0)
        .from(0.4)
        .during("......x..."),
    part(&SNARE, Beat(RATTLING, 60), 1.0, 0.0)
        .from(0.4)
        .during(".......xx."),
    part(&SNARE, Beat(ROLLING, 60), 1.0, 0.0)
        .from(0.4)
        .during("....xx...x"),
    part(&KICK, Beat("x...x...", LOW), 0.9, 0.0)
        .from(0.55)
        .during("xxxxxx.xxx"),
    part(&NEON, Tune(1), 0.3, -0.2)
        .from(0.65)
        .during("xxxx...xxx"),
    part(&HAT, Beat("xoxoxoxo", 60), 0.8, 0.25)
        .from(0.8)
        .during("xxxxxx.xxx"),
];

/// Drums that lead over to what comes next, at the end of 16 or 32 beats.
const ROLL: &str = "................ ................ ................ ............ooxx";
const LATE_ROLL: &str = "................ ................ ................ ................
                         ................ ................ ................ ........o.o.ooxx";

static KALINKA_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0).during("xx.x.x..xx.x.."),
    part(&CHIP_LEAD, Tune(0), 0.28, 0.6)
        .late(0.75)
        .during("xx.x.x..xx.x.."),
    part(&CHIP_ALTO, Tune(0), 1.6, 0.0).during("..x.x........."),
    part(&CHIP_ALTO, Tune(0), 0.45, 0.6)
        .late(0.75)
        .during("..x.x........."),
    part(&CHIP_PLUCK, Tune(1), 0.3, 0.3).during("....x....xxx.."),
    part(&CHIP_LEAD, Tune(-1), 0.5, 0.0).during("........x..x.."),
    part(&CHIP_PLUCK, Tune(0), 0.85, 0.0).during("......xx..x.x."),
    part(&CHIP_PLUCK, Tune(0), 0.2, 0.6)
        .late(0.75)
        .during("......xx..x.x."),
    part(&CHIP_LEAD, Second(0), 0.5, 0.0).during("............x."),
    part(&CHIP_ALTO, Second(0), 0.9, -0.35).during(".xxx.xxxxxxx.."),
    part(&CHIP_BASS, Steps("2-..0-..", 36), 1.0, 0.0).during("xx............"),
    part(&CHIP_BASS, Steps("2.2.0.3.", 36), 0.9, 0.0).during("....xxxx.xxxxx"),
    part(&CHIP_BASS, Steps("2-..0-----..0-..", 36), 0.8, 0.0).during("..xx....x....."),
    part(&CHIP_PLUCK, Strokes("..x...x.", 54), 0.3, 0.35).during("xx..xxxx.xxxxx"),
    part(&CHIP_PLUCK, Steps("3.4.3.4.5.4.5.4.", 60), 0.3, 0.4).during("..xx.........."),
    part(&CHIP_PLUCK, Steps("5434345434543454", 60), 0.3, 0.4).during("........x....."),
    part(&CHIP_HAT, Beat("..x...x.", 60), 1.0, 0.2).from(0.1),
    part(&CHIP_KICK, Beat("....x...", 38), 1.0, 0.0)
        .from(0.2)
        .during("..xx....x....."),
    part(&CHIP_KICK, Beat("x...x...", 38), 1.0, 0.0)
        .from(0.3)
        .during("xx..xxxx.xxxxx"),
    part(&CHIP_SNARE, Beat("x.......", 60), 1.0, 0.0).from(0.45),
    part(&CHIP_SNARE, Beat(ROLL, 60), 0.8, 0.05)
        .from(0.55)
        .during("x...xxx..xxx.."),
    part(&CHIP_SNARE, Beat(LATE_ROLL, 60), 0.8, 0.05)
        .from(0.55)
        .during("...x....x....."),
    part(&CHIP_HAT, Beat("xoxoxoxo", 60), 0.8, 0.2).from(0.7),
];

/// A wave comes in once in 16 beats.
const TIDE: &str = "x...............................................................";
/// The lowest note of the refrain, for as long as it stays.
const DRONE: &str = "0---0-----------------------0---";

static KALINKA_NIGHT: &[Part] = &[
    part(&BALALAIKA, Tune(0), 1.05, -0.1).during("xx............"),
    part(&BALALAIKA, Tune(0), 0.9, -0.1).during("......xx.xx.x."),
    part(&FIDDLE, Tune(0), 1.0, 0.0).during("..x.x........."),
    part(&ACCORDION, Tune(0), 0.95, -0.1).during("...x.x........"),
    part(&BRASS, Tune(0), 1.1, 0.0).during("........x..x.."),
    part(&ACCORDION, Tune(-1), 0.45, 0.1).during(".x.......x...."),
    part(&BRASS, Tune(-1), 0.6, 0.05).during("........x..x.."),
    part(&WHISTLE, Tune(1), 0.4, 0.2).during("...x.....x...."),
    part(&FIDDLE, Tune(1), 0.4, 0.15).during("........x..x.."),
    part(&BALALAIKA, Second(0), 0.45, 0.35).during(".x..xx.....x.."),
    part(&ACCORDION, Second(0), 0.45, 0.3).during("...x....xx...."),
    part(&ACCORDION, Second(0), 0.65, 0.15).during("......xx..x..."),
    part(&BRASS, Second(0), 0.65, 0.05).during("............x."),
    part(&HARP, Strokes("..x...x.", 54), 0.32, -0.3).during("xx..xxxx.xxxxx"),
    part(&HARP, Steps("3.2.0.2.3.4.5.4.", 41), 0.45, -0.3).during("..xx.........."),
    part(&HARP, Steps("54320234", 41), 0.4, -0.3).during("........x....."),
    part(&MIST, Chords(54), 1.0, 0.0).during("..xx....x....."),
    part(&MIST, Steps(DRONE, 48), 1.6, 0.0).during("xx..xxxx.xxxxx"),
    part(&DEEP, Steps("2-..0-..", 36), 1.0, 0.0).during("xx............"),
    part(&DEEP, Steps("2.2.0.3.", 36), 0.9, 0.0).during("....xxxx.xxxxx"),
    part(&DEEP, Steps("2-..0-----..0-..", 36), 0.9, 0.0).during("..xx....x....."),
    part(&SURF, Beat(TIDE, 60), 1.0, -0.7).during("xxxxxxxxxxxxx."),
    part(&SURF, Beat(TIDE, 60), 1.0, 0.7)
        .late(8.0)
        .during("xxxxxxxxxxxxx."),
    part(&SHAKER, Beat("x.o.x.o.", 60), 1.0, 0.3).from(0.1),
    part(&FRAME_DRUM, Beat("..o.x...", MIDDLE), 1.0, 0.0).from(0.2),
    part(&SNARE, Beat("x.......", 60), 1.0, 0.0).from(0.45),
    part(&SNARE, Beat(ROLL, 60), 0.8, 0.05)
        .from(0.55)
        .during("x...xxx..xxx.."),
    part(&SNARE, Beat(LATE_ROLL, 60), 0.8, 0.05)
        .from(0.55)
        .during("...x....x....."),
    part(&KICK, Beat("x...x...", LOW), 1.0, 0.0).from(0.55),
    part(&CELESTA, Tune(1), 0.8, 0.3)
        .from(0.7)
        .during("xx.xxx..xx.x.."),
    part(&CELESTA, Second(1), 0.8, 0.3)
        .from(0.7)
        .during("......xx..x.x."),
    part(&HAT, Beat("xoxoxoxo", 60), 0.8, 0.25).from(0.8),
    part(&FIDDLE, Second(0), 0.4, 0.0)
        .from(0.85)
        .during("......xx..x.x."),
];

/// The thirds and the sevenths of the chords in the circle of fifths. The two voices take turns in
/// going down a step. When the bass has come round, each of them goes on where the other one has
/// stopped, and after two rounds, they have sunk by an octave. This is the line that never ends.
const FALLING: [&str; 2] = ["bb4:16 | a4 | g4 | f#4:8 f4", "f4:8 eb4:16 d4 c4 bb3:8"];
/// The same where the bass goes down by semitones. There, an octave takes only one round.
const DIVING: [&str; 2] = [
    "d5:8 c#5 | c5 b4 | bb4 a4:4 g4:8 f#4:4 f4:8",
    "bb4:16 | a4:8 ab4 | g4 f#4:4 d4 | c4:8 bb3",
];
/// The rhythm of the theme is also that of a heart.
const HEARTBEAT: &str = "x..o....x..o....";
/// Up during one chord and down during the next one.
const WIDE_ARCH: &str = "0.2.3.4.5.4.3.2.";
/// Up and down during every chord.
const ARCH: &str = "02345432";
/// In the duet that Johan Halvorsen made out of this piece, the viola breaks the chords like this.
const VIOLA: &str = "0212";

static PASSACAILLE_CHIPS: &[Part] = &[
    part(&CHIP_PLUCK, Tune(0), 0.7, -0.1).during("x...................."),
    part(&CHIP_ALTO, Tune(0), 0.95, -0.1).during("x...................."),
    part(&CHIP_PLUCK, Second(0), 0.45, 0.3).during("x...................."),
    part(&CHIP_LEAD, Tune(0), 0.95, -0.1).during(".x..xx........x.xxx.."),
    part(&CHIP_ALTO, Second(0), 0.75, 0.35).during(".xx..............xx.."),
    part(&CHIP_PLUCK, Tune(0), 0.9, 0.0).during("..x...xx....xx.....x."),
    part(&CHIP_ALTO, Tune(0), 0.55, -0.35).during("..x...xx.....x.x...x."),
    part(&CHIP_LEAD, Tune(0), 1.0, 0.1).during("...x................."),
    part(&CHIP_PLUCK, Second(0), 0.45, -0.3).during("...xx................"),
    part(&CHIP_ALTO, Tune(0), 1.15, 0.0).during("........x............"),
    part(&CHIP_PLUCK, Tune(0), 0.7, 0.05).during("..........xx...x....."),
    part(&CHIP_ALTO, Second(0), 0.8, -0.3).during("...........x........."),
    part(&CHIP_PLUCK, Steps(VIOLA, 51), 0.3, 0.4).during("...........x........."),
    part(&CHIP_ALTO, Own(THIRDS_BELOW, 0), 0.75, 0.35).during("................x...."),
    part(&CHIP_PLUCK, Own(ARCHING, 0), 0.28, 0.45).during(".................xx.."),
    part(&CHIP_PLUCK, Own(CASCADING, 1), 0.25, -0.5).during("..................x.."),
    // There are no walls here, so every echo is a part of its own.
    part(&CHIP_PLUCK, Tune(0), 0.3, 0.7)
        .late(0.5)
        .during("xx......x........xx.."),
    part(&CHIP_PLUCK, Tune(0), 0.22, 0.7)
        .late(0.5)
        .during(".......x..xxxxxxx...."),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.75)
        .late(16.0)
        .during(".x.x.x..............."),
    part(&CHIP_PLUCK, Tune(0), 0.35, -0.75)
        .late(16.0)
        .during("..x.x..x............."),
    part(&CHIP_PLUCK, Tune(0), 0.6, -0.65)
        .late(16.0)
        .during("........x..........x."),
    part(&CHIP_BASS, Endless(FALLING), 0.35, 0.02).during("xxxxxxxxxxxxxx..xxxxx"),
    part(&CHIP_BASS, Endless(DIVING), 0.35, 0.02).during("..............xx....."),
    part(&CHIP_ALTO, Endless(FALLING), 0.75, 0.1).during(".........x..........x"),
    part(&CHIP_ALTO, Endless(FALLING), 0.35, 0.05).during(".......x.....x...xx.."),
    part(&CHIP_ALTO, Endless(DIVING), 0.35, 0.05).during("..............xx....."),
    part(&CHIP_BASS, Steps("0-------", 33), 0.65, 0.0).during("xxxxxxxxxxxxxx......x"),
    part(&CHIP_BASS, Second(-1), 0.65, 0.0).during("..............xxx...."),
    part(&CHIP_BASS, Own(STRIDING, -1), 0.65, 0.0).during(".................xx.."),
    part(&CHIP_BASS, Second(0), 0.65, 0.0).during("...................x."),
    part(&CHIP_PLUCK, Steps(WIDE_ARCH, 48), 0.3, 0.4)
        .from(0.08)
        .during("xx...x..xx..........x"),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, 0.2)
        .from(0.14)
        .during(".xxxxxxx..xxxxxxxxx.."),
    part(&CHIP_KICK, Beat("x.......x.......", 38), 0.8, 0.0)
        .from(0.22)
        .during(".xxxxxxx...xxxxxxxxx."),
    part(&CHIP_BASS, Steps("..0...0...0...0.", 45), 0.6, 0.05)
        .from(0.28)
        .during("..xxxxxx...xxx......."),
    part(&CHIP_PLUCK, Tune(1), 0.25, 0.35)
        .from(0.36)
        .during(".xx.xxxx....xx..xx..."),
    part(&CHIP_KICK, Beat(HEARTBEAT, 38), 0.45, 0.0)
        .from(0.42)
        .during("x.......xxx.........x"),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.0, 0.0)
        .from(0.5)
        .during("....xxxx....xxxxxxx.."),
    part(&CHIP_PLUCK, Steps(ARCH, 60), 0.22, 0.5)
        .from(0.58)
        .during("xxxxxx...x......x...x"),
    part(&CHIP_SNARE, Beat(ROLL, 60), 0.8, 0.05)
        .from(0.64)
        .during("...x.x.....x.x.x.x..."),
    part(&CHIP_KICK, Beat("....x.......x...", 38), 0.7, 0.05)
        .from(0.72)
        .during("....xxxx....xxxxxxxx."),
    part(&CHIP_HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.8, -0.2)
        .from(0.86)
        .during("......xx.....xxxxxx.."),
];

static PASSACAILLE_NIGHT: &[Part] = &[
    // First, a celesta and a harp have the theme, then two fiddles, and from there on the tune wanders.
    part(&CELESTA, Tune(0), 2.0, -0.1).during("x...................."),
    part(&CELESTA, Tune(0), 0.6, 0.7)
        .late(0.5)
        .during("x...................."),
    part(&HARP, Tune(0), 0.9, -0.1).during("x...................."),
    part(&HARP, Second(0), 0.65, 0.3).during("x...................."),
    part(&FIDDLE, Tune(0), 0.9, -0.3).during(".x..x................"),
    part(&FIDDLE, Second(0), 0.5, 0.35).during(".xx.................."),
    part(&HARP, Tune(0), 1.5, -0.15).during("..x................x."),
    part(&HARP, Tune(0), 1.25, -0.1).during(".......x.....x......."),
    part(&WHISTLE, Tune(0), 0.85, 0.1).during("...x................."),
    part(&HARP, Second(0), 0.75, -0.25).during("...x................."),
    part(&PIZZICATO, Second(0), 0.55, 0.25).during("....x...........x...."),
    part(&ORGAN, Tune(0), 0.9, 0.0).during(".....x..............."),
    part(&ORGAN, Tune(-1), 0.3, 0.0).during(".....x..............."),
    part(&BALALAIKA, Tune(0), 0.9, -0.15).during("......x........x....."),
    part(&HARP, Tune(0), 0.6, 0.15).during("......x.....x..x....."),
    part(&FAR_HARP, Tune(0), 1.1, 0.1).during("........x............"),
    part(&FAR_HARP, Second(0), 0.6, 0.1).during("........x............"),
    part(&HARP, Tune(0), 1.0, 0.1).during("..........xx........."),
    part(&CELESTA, Second(0), 1.0, -0.3).during("...........x........."),
    part(&HARP, Steps(VIOLA, 51), 0.4, 0.45).during("...........x........."),
    part(&NEON, Tune(0), 0.7, -0.1).during("............x........"),
    part(&NEON, Tune(0), 0.4, 0.2).during(".......x.....x......."),
    part(&HARP, Tune(-1), 0.55, 0.35).during(".............x......."),
    part(&FIDDLE, Tune(0), 1.15, 0.1).during("..............x......"),
    part(&BRASS, Second(0), 0.55, 0.0).during("..............xx....."),
    part(&BRASS, Tune(0), 1.35, -0.2).during("................xxx.."),
    part(&BRASS, Own(THIRDS_BELOW, 0), 0.65, 0.3).during("................x...."),
    part(&BRASS, Second(0), 0.65, 0.3).during(".................xx.."),
    part(&HARP, Own(ARCHING, 0), 0.45, 0.45).during(".................xx.."),
    part(&PIZZICATO, Own(STRIDING, 0), 0.45, -0.4).during(".................xx.."),
    part(&HARP, Own(CASCADING, 1), 0.45, -0.5).during("..................x.."),
    // Some of what has been said comes back from afar when the bass has come round.
    part(&FAR_HARP, Tune(0), 0.4, 0.75)
        .late(16.0)
        .during(".x.x.x..............."),
    part(&FAR_HARP, Tune(0), 0.4, -0.75)
        .late(16.0)
        .during("..x.x..x............."),
    part(&FAR_HARP, Tune(0), 0.6, -0.65)
        .late(16.0)
        .during("........x..........x."),
    // The line without an end is always in the mist, and at times in front.
    part(&MIST, Endless(FALLING), 1.2, 0.0).during("xxxxxxxxxxxxxx..xxxxx"),
    part(&MIST, Endless(DIVING), 1.2, 0.0).during("..............xx....."),
    part(&ORGAN, Endless(FALLING), 0.45, 0.1).during(".........x..........x"),
    part(&ORGAN, Endless(FALLING), 0.3, 0.05).during(".......x.....x...xx.."),
    part(&ORGAN, Endless(DIVING), 0.3, 0.05).during("..............xx....."),
    part(&SURF, Beat(TIDE, 60), 1.0, -0.7).during("xxxx....xxxx.......xx"),
    part(&SURF, Beat(TIDE, 60), 1.0, 0.7)
        .late(8.0)
        .during("xxxx....xxxx.......xx"),
    part(&DEEP, Steps("0-------", 33), 0.75, 0.0).during("xxxxxxxxxxxxxx......x"),
    part(&DEEP, Second(-1), 0.75, 0.0).during("..............xxx...."),
    part(&DEEP, Own(STRIDING, -1), 0.75, 0.0).during(".................xx.."),
    part(&DEEP, Second(0), 0.75, 0.0).during("...................x."),
    // The drums come and go like the waves. In between, there is only a heart.
    part(&HARP, Steps(WIDE_ARCH, 36), 0.4, 0.4)
        .from(0.08)
        .during("xx...x..xx..........x"),
    part(&SHAKER, Beat("x.o.x.o.x.o.x.o.", 60), 1.0, 0.3)
        .from(0.14)
        .during(".xxxxxxx..xxxxxxxxx.."),
    part(&FRAME_DRUM, Beat(HEARTBEAT, MIDDLE), 1.0, 0.0)
        .from(0.22)
        .during(".xxxxxxx...xxxxxxxx.."),
    part(&ENGINE, Steps("..0...0...0...0.", 33), 0.8, 0.0)
        .from(0.28)
        .during("..xxxxxx...xxx......."),
    part(&CELESTA, Tune(1), 0.7, 0.3)
        .from(0.36)
        .during(".xx.xx..........xx..."),
    part(&KICK, Beat("x.......x.......", LOW), 1.0, 0.0)
        .from(0.42)
        .during("..xxxxxx...xxxxxxxxx."),
    part(&KICK, Beat(HEARTBEAT, LOW), 0.5, 0.0)
        .from(0.42)
        .during("xx......xxx.........x"),
    part(&HAT, Beat("..x...x...x...x.", 60), 1.0, 0.25)
        .from(0.5)
        .during("....xxxx....xxxxxxx.."),
    part(&NEON, Steps(ARCH, 48), 0.35, 0.55)
        .from(0.58)
        .during("xxxxxx...x......x...x"),
    part(&SNARE, Beat("....x.......x...", 60), 1.0, 0.0)
        .from(0.64)
        .during("....xxxx....xxxxxxx.."),
    part(&SNARE, Beat(ROLL, 60), 0.8, 0.05)
        .from(0.64)
        .during("...x.x.....x.x.x.x..."),
    part(&KICK, Beat("....x.......x...", LOW), 0.9, 0.05)
        .from(0.72)
        .during("....xxxx....xxxxxxxx."),
    part(&FIDDLE, Tune(0), 0.45, 0.05)
        .from(0.78)
        .during("..xx..xx....xx.x.xx.."),
    part(&HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.8, -0.25)
        .from(0.86)
        .during("......xx.....xxxxxx.."),
    part(&BRASS, Endless(FALLING), 0.3, 0.0)
        .from(0.92)
        .during("......xx....xx......."),
];

const ONE_BASS_NOTE: &str = "0-----------";

static GYMNOPEDIE_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 0.9, 0.0),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.6).late(0.75),
    part(&CHIP_BASS, Pieces(ONE_BASS_NOTE, 0), 0.65, 0.0),
    part(&CHIP_PLUCK, Pieces("....1.2.3.4.", 0), 0.6, -0.3),
];

/// The chord follows the bass, except for the last two bars of all.
const AFTER_THE_BASS: &str = "....x-------";
const TO_THE_END: &str = "....x------- ....x------- ....x------- ....x------- ....x-------
                          ....x---x--- x----------- x-----------";

static GYMNOPEDIE_NIGHT: &[Part] = &[
    part(&WHISTLE, Tune(0), 0.9, -0.1).during("xxxxx....."),
    part(&CELESTA, Tune(0), 1.8, 0.25).during(".....xxxxx"),
    part(&FIDDLE, Tune(0), 0.6, -0.2).during(".....xxxxx"),
    part(&HARP, Pieces(ONE_BASS_NOTE, 0), 1.0, 0.0),
    part(&HARP, Above(AFTER_THE_BASS), 0.6, 0.2).during("xxxx.xxxx."),
    part(&HARP, Above(TO_THE_END), 0.6, 0.2).during("....x....x"),
    part(&MIST, Chords(55), 1.0, 0.0),
];

static MOUNTAIN_KING_CHIPS: &[Part] = &[
    part(&CHIP_PLUCK, Tune(1), 1.0, 0.0),
    part(&CHIP_LEAD, Tune(2), 0.7, 0.0).from(0.45),
    part(&CHIP_BASS, Steps("0...2...0...2...", 36), 1.0, 0.0),
    part(&CHIP_PLUCK, Strokes(OFF_BEATS, 57), 0.3, 0.35).from(0.15),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, 0.2).from(0.15),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 1.0, 0.0).from(0.3),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.45),
    part(&CHIP_HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.8, 0.2).from(0.75),
];

/// Between the beats, but not in every other bar, where the tune takes leave of the chord.
const OFF_BEATS: &str = "..x...x...x...x. ................";

static MOUNTAIN_KING_NIGHT: &[Part] = &[
    part(&PIZZICATO, Tune(0), 1.0, -0.15),
    part(&PIZZICATO, Tune(1), 0.6, 0.2).from(0.12),
    part(&DEEP, Steps("0-..2-..0-..2-..", 30), 1.0, 0.0),
    part(&PIZZICATO, Strokes(OFF_BEATS, 57), 0.3, 0.35).from(0.2),
    part(&HAT, Beat("..x...x...x...x.", 60), 1.0, 0.25).from(0.25),
    part(&FRAME_DRUM, Beat("x.......x.......", MIDDLE), 1.0, 0.0).from(0.15),
    part(&KICK, Beat("x...x...x...x...", LOW), 1.0, 0.0).from(0.35),
    part(&BRASS, Tune(1), 0.7, 0.0).from(0.45),
    part(&SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.5),
    part(&FIDDLE, Tune(2), 0.5, 0.1).from(0.65),
    part(&HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.8, 0.25).from(0.75),
];

/// Between the beats, but the storm holds its breath after every fourth bar.
const OUT_OF_BREATH: &str = "..x...x...x. ..x...x...x. ..x...x...x. ..x...x.....";
/// The same for the thunder, which rolls for three bars at a time.
const IN_THREES: &str = "..x...x...x. ..x...x...x. ..x...x.....";
/// What the others do while a violin plays alone.
const BEHIND_THE_SOLO: &str = "0-.......... 0-..0-..0-.. 0-..0-..0-.. 0-..0-..0-..";
/// Denser and denser.
const RISING_ROLL: &str = "o...o...o... o...o...o... o.o.o.o.o.o. x.x.x.xxxxxx";

static SUMMER_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 1.1, 0.0).during("x.........x"),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.0).during("..xxx.xxx.."),
    part(&CHIP_LEAD, Tune(0), 0.28, 0.6)
        .late(0.5)
        .during("x.xxx.xxx.x"),
    part(&CHIP_LEAD, Tune(0), 0.95, -0.45).during(".x.......x."),
    part(&CHIP_LEAD, Second(0), 0.95, 0.45).during(".x.......x."),
    part(&CHIP_PLUCK, Tune(-1), 0.6, -0.1).during(".....x....."),
    part(&CHIP_PLUCK, Tune(0), 0.45, 0.4).during(".....x....."),
    part(&CHIP_ALTO, Second(-1), 0.6, -0.35).during(".....x....."),
    part(&CHIP_ALTO, Second(0), 0.9, -0.35).during("x.xxx.xx..x"),
    part(&CHIP_ALTO, Tune(-1), 0.9, -0.2).during("........x.."),
    part(&CHIP_PLUCK, Pieces("4...4...4...", 1), 0.3, 0.35).during("...x......."),
    part(&CHIP_BASS, Tune(-1), 0.7, 0.0).during("x.........."),
    part(&CHIP_BASS, Steps("0.0.0.0.0.0.", 36), 0.9, 0.0).during(".x....xx.xx"),
    part(&CHIP_BASS, Steps("0.3.0.3.0.3.", 36), 0.9, 0.0).during("..xx......."),
    part(&CHIP_BASS, Steps("0-..........", 36), 0.9, 0.0).during("....x......"),
    part(&CHIP_BASS, Steps(BEHIND_THE_SOLO, 36), 0.65, 0.0).during(".....x..x.."),
    part(&CHIP_HAT, Beat(OUT_OF_BREATH, 60), 1.0, 0.2).during("xxxx..x..x."),
    part(&CHIP_HAT, Beat(IN_THREES, 60), 1.0, 0.2).during("..........x"),
    part(&CHIP_KICK, Beat("X...x.......", 38), 1.0, 0.0)
        .from(0.2)
        .during("xxxx..xx.xx"),
    part(&CHIP_KICK, Beat("x...........", 38), 0.8, 0.0)
        .from(0.2)
        .during("....xx..x.."),
    part(&CHIP_SNARE, Beat("........x...", 60), 1.0, 0.0)
        .from(0.3)
        .during("xxxx..x..xx"),
    part(&CHIP_SNARE, Beat(RISING_ROLL, 60), 1.0, 0.0)
        .from(0.3)
        .during(".......x..."),
    part(&CHIP_PLUCK, Tune(1), 0.25, 0.3)
        .from(0.55)
        .during("x.........x"),
    part(&CHIP_HAT, Beat("xoxoxoxoxoxo", 60), 0.8, 0.2)
        .from(0.7)
        .during(".xxx..xx.xx"),
    part(&CHIP_KICK, Beat("......x...x.", 38), 0.8, 0.0)
        .from(0.85)
        .during("xxxx..x..xx"),
];

static SUMMER_NIGHT: &[Part] = &[
    part(&NEON, Tune(0), 1.05, 0.0).during("x.........x"),
    part(&NEON, Tune(0), 0.9, 0.0).during("..xxx..xx.."),
    part(&NEON, Tune(0), 0.25, 0.7)
        .late(0.5)
        .during("x.xxx..xx.x"),
    part(&NEON, Tune(0), 0.95, -0.5).during(".x.......x."),
    part(&FIDDLE, Second(0), 1.05, 0.5).during(".x.......x."),
    part(&FIDDLE, Tune(-1), 0.85, -0.1).during(".....x....."),
    part(&FIDDLE, Tune(0), 0.4, 0.3).during("..x.xx....."),
    part(&CELESTA, Second(0), 1.2, 0.3).during(".....x....."),
    part(&BRASS, Tune(0), 1.3, 0.0).during("......x...."),
    part(&NEON, Second(0), 0.65, -0.35).during("......x...."),
    part(&BRASS, Second(0), 0.8, -0.3).during("x......x..x"),
    part(&BRASS, Pieces("4-----------", 0), 0.5, -0.3).during("...x......."),
    part(&BRASS, Tune(-1), 0.7, 0.0).during("........x.."),
    part(&PIZZICATO, Second(0), 0.45, 0.35).during("..xxx......"),
    part(&PIZZICATO, Steps(BEHIND_THE_SOLO, 62), 0.45, -0.35).during(".....x....."),
    part(&ENGINE, Tune(-1), 0.7, 0.0).during("x.........."),
    part(&ENGINE, Steps("0.0.0.0.0.0.", 36), 0.9, 0.0).during(".x....xx.xx"),
    part(&ENGINE, Steps("0.3.0.3.0.3.", 36), 0.9, 0.0).during("..xx......."),
    part(&DEEP, Steps("0-------....", 36), 0.8, 0.0).during("....xx..x.."),
    part(&MIST, Chords(57), 0.9, 0.0),
    part(&HAT, Beat(OUT_OF_BREATH, 60), 1.0, 0.25).during("xxxx..x..x."),
    part(&HAT, Beat(IN_THREES, 60), 1.0, 0.25).during("..........x"),
    part(&KICK, Beat("X...x.......", LOW), 1.0, 0.0)
        .from(0.1)
        .during("xxxx..xx.xx"),
    part(&KICK, Beat("x...........", LOW), 0.8, 0.0)
        .from(0.1)
        .during("....xx..x.."),
    part(&SNARE, Beat("........x...", 60), 1.0, 0.0)
        .from(0.2)
        .during("xxxx..x..xx"),
    part(&SNARE, Beat(RISING_ROLL, 60), 1.0, 0.0)
        .from(0.2)
        .during(".......x..."),
    part(&HAT, Beat("xoxoxoxoxoxo", 60), 0.8, 0.25)
        .from(0.55)
        .during(".xxx..xx.xx"),
    part(&FIDDLE, Tune(0), 0.45, 0.0)
        .from(0.6)
        .during("x..x..xxx.x"),
    part(&CELESTA, Second(1), 0.8, 0.3)
        .from(0.75)
        .during("x......x..."),
    part(&KICK, Beat("......x...x.", LOW), 0.8, 0.0)
        .from(0.85)
        .during("xxxx..x..xx"),
];

/// Chords in the holes that the tune leaves: whenever it holds a note, one of them answers.
const ANSWERING: &str = "..x-............ ..x-......x-.... ..x-......x-..x- ..x-..x-........
                         ....x-....x-.... ..x-x-....x-.... ..x-......x-..x- ..x-..x-..x-....";
/// At the top of the hill, there is a single chord. It comes from an accordion at the fair, which can
/// still be heard on the way out of town.
const BREATHLESS: &str = "................ ................ ................ ........x-------";
const SQUEEZING: &str = "..x-..x-..x-..x- ..x-..x-..x-..x- ..x-..x-..x-..x- ..x-..x-........
                         ................ ................ ................ ................";
/// Two people call each other, and each time, the other side of the valley repeats it.
const FROM_THE_RIGHT: &str = "-:8 d5:4 f5:2 a5 | -:16 | -:8 b4:4 d5:2 f5 | -:16";
const FROM_THE_LEFT: &str = "-:16 | -:8 c5:4 e5:2 g5 | -:32";

/// Steps in the snow. Downhill, they get faster, and at the end of the hill, louder.
const HURRYING: &str = "x...o...x...o... x...o...x...o... x...o...x...o...
                        x...o...x...o... x...o.o.x...o.o. x...o.o.x...o.o.";
const CLIMBING: &str = "x...x...x...x... x...x...x...x... x.o.x.o.x.o.x.o. X.......x.o.oxxX";
const GUSTS: &str = "x-----------.... ................";
/// Something rattles between them. The last beat of a section belongs to a roll.
const RATTLING_ALONG: &str = "..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x...x.
                              ..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x.....";
const RATTLING_DOWNHILL: &str = "..x...x...x...x. ..x...x...x...x. ..x...x...x...x.
                                 ..x...x...x...x. ..x.......x..... ..x.......x.....";
const TUMBLING: &str = "................ ................ ................ ................
                        ................ ................ ................ .............oxX";
/// People clap on two and four, and once there are more of them, some are too early.
const CLAPPING: &str = "....x-......x-.. ....x-......x-.. ....x-......x-.. ....x-......x-..
                        ....x-......x-.. ....x-......x-.. ....x-......x-.. ....x-......x...";
const CROWDED: &str = "....x-......x-.. ....x-......x-.x ....x-......x-.. ....x-......x-.x
                       ....x-......x-.. ....x-......x-.x ....x-......x-.. ....x-......x...";
const CLAPPING_DOWNHILL: &str = "....x-......x-.. ....x-......x-.. ....x-......x-..
                                 ....x-......x-.. ....x.x.....x.x. ....x.x.....x.x.";
const HAMMERING: &str = "x...x...x...x... x...x...x...x... x.x.x.x.x.x.x.x. X.......x.x.xxXX";
/// In a hopak, they do it between the beats.
const HOPAK: &str = "..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x...x.
                     ..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x.x...";

/// There is only one voice for all kinds of noise, so each of them ends before another one can begin.
const fn noise(
    player: &'static Instrument,
    pattern: &'static str,
    pitch: i32,
    gain: f32,
    pan: f32,
) -> Part {
    part(player, Beat(pattern, pitch), gain, pan).held(0.9)
}

/// Two pulses, a triangle and noise: at any moment, there is at most one note for each of them. Both
/// bands play the same, but one of them stands outside.
const fn on_a_console(console: &'static Console) -> [Part; 72] {
    let mut parts = [
        // The first pulse has the tune, unless the triangle has it.
        part(&console.square, Tune(0), 1.15, -0.05)
            .held(0.75)
            .during("x............."),
        part(&console.narrow, Tune(0), 0.95, -0.1)
            .held(0.92)
            .during(".x............"),
        part(&console.narrow, Tune(0), 1.0, -0.2)
            .held(0.85)
            .during("..xx.....x...."),
        part(&console.square, Tune(0), 1.1, -0.2)
            .held(0.85)
            .during("....x........."),
        part(&console.square, Second(0), 0.65, -0.2)
            .held(0.6)
            .during(".....x........"),
        part(&console.frost, Second(0), 0.75, -0.45)
            .until(0.55)
            .held(0.5)
            .during("......x......."),
        part(&console.frost, Second(0), 0.66, -0.45)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during("......x......."),
        part(&console.thin, Tune(0), 1.0, -0.3)
            .held(0.85)
            .during(".......xx....."),
        part(&console.narrow, Tune(0), 1.15, -0.1)
            .until(0.95)
            .held(0.88)
            .during("..........x..."),
        part(&console.narrow, Tune(0), 1.2, -0.1)
            .from(0.95)
            .strumming(2.0)
            .held(0.88)
            .during("..........x..."),
        part(&console.square, Tune(1), 1.1, -0.1)
            .until(0.95)
            .held(0.85)
            .during("...........x.."),
        part(&console.square, Tune(1), 1.15, -0.1)
            .from(0.95)
            .strumming(2.0)
            .held(0.88)
            .during("...........x.."),
        part(&console.narrow, Tune(0), 0.85, -0.15)
            .held(0.88)
            .during("............x."),
        part(&console.call, Tune(0), 0.95, -0.4)
            .held(0.95)
            .during(".............x"),
        part(&console.call, Own(FROM_THE_LEFT, 0), 0.28, -0.4)
            .held(0.95)
            .during(".............x"),
        // The second one answers, and later strums like a balalaika.
        part(&console.thin, Flutter(ANSWERING, 57), 0.7, 0.35)
            .until(0.55)
            .held(0.8)
            .during("x............."),
        part(&console.thin, Flutter(ANSWERING, 57), 0.7, 0.35)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during("x............."),
        part(&console.narrow, Second(0), 0.6, 0.35)
            .held(0.85)
            .during("x............."),
        part(&console.square, Second(0), 0.65, 0.3)
            .until(0.55)
            .held(0.9)
            .during(".x............"),
        part(&console.square, Second(0), 0.7, 0.3)
            .from(0.55)
            .strumming(2.0)
            .held(0.8)
            .during(".x............"),
        part(&console.narrow, Second(0), 0.55, 0.3)
            .until(0.55)
            .held(0.9)
            .during("....x......x.."),
        part(&console.narrow, Second(0), 0.6, 0.3)
            .from(0.55)
            .strumming(2.0)
            .held(0.8)
            .during("....x......x.."),
        part(&console.narrow, Second(0), 0.8, 0.3)
            .held(0.85)
            .during("..x..........."),
        part(&console.square, Second(0), 0.5, 0.3)
            .until(0.55)
            .held(0.9)
            .during("...x.........."),
        part(&console.square, Second(0), 0.55, 0.3)
            .from(0.55)
            .strumming(2.0)
            .held(0.8)
            .during("...x.........."),
        part(&console.square, Tune(-2), 1.3, 0.15)
            .until(0.55)
            .held(0.9)
            .during(".....x........"),
        part(&console.square, Tune(-2), 1.55, 0.15)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during(".....x........"),
        part(&console.frost, Second(0), 0.4, 0.55)
            .until(0.55)
            .late(0.75)
            .held(0.4)
            .during("......x......."),
        part(&console.frost, Second(0), 0.35, 0.55)
            .from(0.55)
            .late(0.75)
            .strumming(1.0)
            .held(0.8)
            .during("......x......."),
        part(&console.square, Second(0), 0.65, 0.35)
            .held(0.9)
            .during(".......x......"),
        part(&console.thin, Second(0), 0.7, 0.35)
            .held(0.9)
            .during("........x....."),
        part(&console.narrow, Second(0), 0.7, 0.2)
            .held(0.8)
            .during(".........x...."),
        part(&console.thin, Flutter(BREATHLESS, 64), 0.6, 0.2)
            .held(0.9)
            .during(".........x...."),
        part(&console.thin, Flutter(SQUEEZING, 57), 1.0, 0.2)
            .held(0.8)
            .during("..........x..."),
        part(&console.square, Second(0), 0.85, 0.2)
            .until(0.55)
            .held(0.88)
            .during("..........x..."),
        part(&console.square, Second(0), 0.85, 0.2)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during("..........x..."),
        part(&console.thin, Flutter("..x...x...x...x.", 64), 0.7, 0.4)
            .held(0.7)
            .during("............x."),
        part(&console.call, Second(0), 0.72, 0.55)
            .held(0.95)
            .during(".............x"),
        part(&console.call, Own(FROM_THE_RIGHT, 0), 0.3, 0.55)
            .held(0.95)
            .during(".............x"),
        // The triangle walks, and later runs and drums at the same time. Twice, it has the tune.
        part(&console.triangle, Each(&WALKING), 1.0, 0.0)
            .held(0.92)
            .during(".....x........"),
        part(&console.flute, Each(&WALKING), 1.0, 0.0)
            .held(0.95)
            .during("......x......."),
        part(&console.triangle, Each(&WALKING), 1.0, 0.0)
            .until(0.15)
            .held(0.65)
            .during("xxxxx..xxxxxxx"),
        part(&console.drum, Each(&WALKING), 1.0, 0.0)
            .from(0.15)
            .until(0.35)
            .held(0.65)
            .during("xxxxx..xxxxxxx"),
        part(&console.drum, Each(&RUNNING), 1.0, 0.0)
            .only("x.......")
            .from(0.35)
            .until(0.75)
            .held(0.8)
            .during("xxxxx..xxxxxxx"),
        part(&console.triangle, Each(&RUNNING), 1.0, 0.0)
            .only(".xxxxxxx")
            .from(0.35)
            .until(0.75)
            .held(0.8)
            .during("xxxxx..xxxxxxx"),
        part(&console.drum, Each(&RUNNING), 1.0, 0.0)
            .only("x...")
            .from(0.75)
            .held(0.8)
            .during("xxxxx..xxxxxxx"),
        part(&console.triangle, Each(&RUNNING), 1.0, 0.0)
            .only(".xxx")
            .from(0.75)
            .held(0.8)
            .during("xxxxx...xxxxxx"),
        // There is snow on the road. In the valley, it is deeper, and in front of the windows, a clock
        // ticks.
        noise(&console.snow, "x...o...", 72, 1.0, 0.1)
            .until(0.25)
            .during("xx...x..x...xx"),
        noise(&console.snow, "x...............", 72, 1.0, 0.1).during("...x.........."),
        noise(&console.snow, "........o.......", 72, 1.0, 0.1)
            .until(0.25)
            .during("...x.........."),
        noise(&console.snow, HURRYING, 72, 1.0, 0.1)
            .until(0.25)
            .during("..x..........."),
        noise(&console.snow, CLIMBING, 72, 1.0, 0.1)
            .until(0.25)
            .during(".........x...."),
        noise(&console.snow, "x.......", 72, 1.0, 0.1)
            .until(0.25)
            .during("..........xx.."),
        noise(&console.snow, "x.......", 72, 1.0, 0.1)
            .from(0.25)
            .during("xxx.xx..x.xxxx"),
        noise(&console.tick, "x...o...", 100, 1.0, 0.2)
            .until(0.25)
            .during("....x........."),
        // Everything else joins in on the way.
        noise(&console.tick, RATTLING_ALONG, 100, 1.0, 0.2)
            .from(0.05)
            .until(0.85)
            .during("xx.xxx....xxx."),
        noise(&console.tick, RATTLING_DOWNHILL, 100, 1.0, 0.2)
            .from(0.05)
            .until(0.85)
            .during("..x..........."),
        noise(&console.clap, "....x-..", 84, 0.6, 0.0)
            .until(0.25)
            .during("..........xx.."),
        noise(&console.clap, CLAPPING, 84, 1.0, 0.0)
            .from(0.25)
            .until(0.45)
            .during("xx..xx......x."),
        noise(&console.clap, CROWDED, 84, 1.0, 0.0)
            .from(0.45)
            .until(0.85)
            .during("xx..xx......x."),
        noise(&console.clap, CROWDED, 84, 1.0, 0.0)
            .from(0.25)
            .until(0.85)
            .during("..........xx.."),
        noise(&console.clap, CLAPPING_DOWNHILL, 84, 1.0, 0.0)
            .from(0.25)
            .until(0.85)
            .during("..x..........."),
        noise(&console.clap, "........x-......", 84, 1.0, 0.0)
            .from(0.25)
            .until(0.85)
            .during("...x.........."),
        noise(&console.clap, "....x-..", 84, 1.0, 0.0)
            .from(0.25)
            .during("........x....."),
        noise(&console.clap, HAMMERING, 84, 1.0, 0.0)
            .from(0.25)
            .during(".........x...."),
        noise(&console.clap, TUMBLING, 84, 1.0, 0.0)
            .from(0.25)
            .during("xx.xx.....xx.."),
        noise(&console.tick, ".o.o...o.o.o....", 100, 1.0, 0.2)
            .from(0.65)
            .during("xxx.xxxx..xxx."),
        noise(&console.clap, HOPAK, 84, 1.0, 0.0)
            .from(0.85)
            .during("xxxxxx....xxx."),
        noise(&console.wind, GUSTS, 90, 1.0, 0.3)
            .until(0.25)
            .during("......x......."),
        noise(&console.tick, "..x...x...x...x.", 100, 0.7, 0.2)
            .from(0.25)
            .during("......x......x"),
        noise(&console.tick, "....x...", 100, 0.8, 0.2)
            .until(0.45)
            .during(".......x......"),
        noise(&console.clap, "....x...", 84, 0.5, 0.0)
            .from(0.45)
            .during(".......x......"),
    ];
    let mut i = 0;
    while i < parts.len() {
        parts[i].pan *= console.width;
        i += 1;
    }
    parts
}

static PEDDLER_CHIPS: &[Part] = &on_a_console(&CONSOLE);
static PEDDLER_NIGHT: &[Part] = &on_a_console(&CONSOLE_OUTSIDE);

fn parts(mode: GameMode, band: Band) -> &'static [Part] {
    match (mode, band) {
        (GameMode::Marathon, Band::Chips) => KOROBEINIKI_CHIPS,
        (GameMode::Marathon, Band::Night) => KOROBEINIKI_NIGHT,
        (GameMode::Sprint, Band::Chips) => TREPAK_CHIPS,
        (GameMode::Sprint, Band::Night) => TREPAK_NIGHT,
        (GameMode::Ultra, Band::Chips) => KALINKA_CHIPS,
        (GameMode::Ultra, Band::Night) => KALINKA_NIGHT,
        (GameMode::Classic, Band::Chips) => PEDDLER_CHIPS,
        (GameMode::Classic, Band::Night) => PEDDLER_NIGHT,
        (GameMode::Endless, Band::Chips) => PASSACAILLE_CHIPS,
        (GameMode::Endless, Band::Night) => PASSACAILLE_NIGHT,
        (GameMode::Zen, Band::Chips) => GYMNOPEDIE_CHIPS,
        (GameMode::Zen, Band::Night) => GYMNOPEDIE_NIGHT,
        (GameMode::Challenge, Band::Chips) => MOUNTAIN_KING_CHIPS,
        (GameMode::Challenge, Band::Night) => MOUNTAIN_KING_NIGHT,
        (GameMode::Versus, Band::Chips) => SUMMER_CHIPS,
        (GameMode::Versus, Band::Night) => SUMMER_NIGHT,
    }
}

/// Sixteenths between two notes of the same pitch.
const GAP: f32 = 0.5;

/// A pitch and how loud it is played.
type Stroke = (i32, f32);

impl Part {
    /// All that it plays in the section with this number and these chords.
    fn play(
        &self,
        number: usize,
        section: &Section,
        chords: &[Timed<Chord>],
    ) -> Vec<Timed<Stroke>> {
        let end = chords.last().map_or(0.0, |last| last.at + last.length);
        // Every character of a pattern can stand for any number of pitches.
        let follow = |pattern, pitches: &dyn Fn(usize, &Chord) -> Vec<i32>| {
            let strokes = marks(pattern, end).into_iter().flat_map(|mark| {
                let step = mark.what.to_digit(10).unwrap_or(0) as usize;
                let pitches = pitches(step, chord_at(chords, mark.at));
                pitches
                    .into_iter()
                    .map(move |pitch| mark.with((pitch, accent(mark.at))))
            });
            strokes.collect()
        };
        let sing = |voice, octaves: i32| {
            let mut notes = notation::notes(voice);
            for i in 1..notes.len() {
                // Without a gap, a note that comes twice would sound like a long one.
                if notes[i - 1].what == notes[i].what {
                    notes[i - 1].length -= GAP;
                }
            }
            let notes = notes.into_iter();
            let notes = notes.map(|note| note.with((note.what + 12 * octaves, accent(note.at))));
            notes.collect::<Vec<_>>()
        };
        let mut notes: Vec<Timed<Stroke>> = match self.line {
            Tune(octaves) => sing(section.tune, octaves),
            Second(octaves) => sing(section.second, octaves),
            Own(notes, octaves) => sing(notes, octaves),
            Each(voices) => sing(voices[number], 0)
                .into_iter()
                .map(|note| note.with((note.what.0, 1.0)))
                .collect(),
            Endless(voices) => (-OCTAVES..=OCTAVES)
                .flat_map(|octaves| voices.map(|voice| sing(voice, octaves)))
                .flatten()
                .map(|note| {
                    let (pitch, gain) = note.what;
                    note.with((pitch, gain * share(pitch)))
                })
                .filter(|note| note.what.1 > UNHEARD)
                .collect(),
            Steps(pattern, lowest) => {
                follow(pattern, &|step, chord| vec![chord.step(step, lowest)])
            }
            Pieces(pattern, octaves) => follow(pattern, &|step, chord| {
                let pitch = chord.written.get(step);
                pitch
                    .map(|pitch| pitch + 12 * octaves)
                    .into_iter()
                    .collect()
            }),
            Above(pattern) => follow(pattern, &|_, chord| {
                chord.written.iter().skip(1).copied().collect()
            }),
            Strokes(pattern, lowest) => follow(pattern, &|_, chord| chord.within(lowest)),
            Flutter(pattern, lowest) => follow(pattern, &|_, chord| vec![chord.rung(0, lowest)]),
            Chords(lowest) => chords
                .iter()
                .flat_map(|chord| {
                    let pitches = chord.what.within(lowest).into_iter();
                    pitches.map(|pitch| chord.with((pitch, 1.0)))
                })
                .collect(),
            Beat(pattern, pitch) => marks(pattern, end)
                .into_iter()
                .map(|mark| {
                    let gain = match mark.what {
                        'X' => 1.0,
                        'x' => 0.8,
                        _ => 0.45,
                    };
                    mark.with((pitch, gain))
                })
                .collect(),
        };
        if !self.only.is_empty() {
            let chosen = marks(self.only, end);
            notes.retain(|note| chosen.iter().any(|mark| mark.at == note.at.floor()));
        }
        if self.strumming > 0.0 {
            notes = notes
                .iter()
                .flat_map(|note| strum(note, self.strumming))
                .collect();
        }
        for note in &mut notes {
            note.length *= self.held;
        }
        notes
    }

    /// The intervals between which its notes jump when this is the chord.
    fn jumps(&self, chord: &Chord) -> [f32; 4] {
        match self.line {
            Flutter(_, lowest) => {
                [0, 1, 2, 3].map(|rung| (chord.rung(rung, lowest) - chord.rung(0, lowest)) as f32)
            }
            _ => [0.0; 4],
        }
    }
}

fn chord_at(chords: &[Timed<Chord>], at: f32) -> &Chord {
    let index = chords.partition_point(|chord| chord.at <= at);
    &chords[index.saturating_sub(1)].what
}

/// Many short strokes instead of a long one. The first of them is the loudest.
fn strum(note: &Timed<Stroke>, every: f32) -> impl Iterator<Item = Timed<Stroke>> {
    let (start, length, (pitch, gain)) = (note.at, note.length, note.what);
    (0..(length / every).ceil() as usize).map(move |i| {
        let since = i as f32 * every;
        Timed {
            at: start + since,
            length: every.min(length - since),
            what: (pitch, if i == 0 { gain } else { 0.7 * gain }),
        }
    })
}

/// Lines without an end are loudest at this pitch, and silent from so many semitones away from it on.
/// To fill these three octaves, every note is tried so many octaves higher and lower.
const LOUDEST: i32 = 62;
const REACH: i32 = 18;
const OCTAVES: i32 = 3;
/// Notes of such a line that are even softer are not worth playing.
const UNHEARD: f32 = 0.05;

/// How loud such a line is at a pitch. All octaves of a note together are always equally loud.
fn share(pitch: i32) -> f32 {
    let distance = (pitch - LOUDEST).abs().min(REACH) as f32 / REACH as f32;
    0.5 + 0.5 * (PI * distance).cos()
}

/// Notes on the beat are a little louder than those in between.
fn accent(at: f32) -> f32 {
    if at % BEAT == 0.0 { 1.0 } else { 0.82 }
}

/// The marks of a pattern, which is repeated until the end, with the time that each of them holds.
fn marks(pattern: &str, end: f32) -> Vec<Timed<char>> {
    let mut marks: Vec<Timed<char>> = Vec::new();
    let pattern = pattern.chars().filter(|mark| !mark.is_whitespace());
    let pattern = pattern.cycle();
    for (at, mark) in pattern.take(end as usize).enumerate() {
        match (mark, marks.last_mut()) {
            ('.', _) => {}
            ('-', Some(last)) => last.length += 1.0,
            _ => marks.push(Timed {
                at: at as f32,
                length: 1.0,
                what: mark,
            }),
        }
    }
    marks
}

/// A note of a song. All times are in beats.
#[derive(Debug)]
pub struct Cue {
    pub at: f32,
    pub length: f32,
    /// How exciting it has to get until it is played, and until it is not any more.
    pub from: f32,
    pub until: f32,
    pub instrument: &'static Instrument,
    pub pitch: f32,
    pub gain: f32,
    pub pan: f32,
    /// See `Note`.
    pub jumps: [f32; 4],
}

/// Everything that a band makes of a song.
pub struct Score {
    /// In the order of their times.
    pub cues: Vec<Cue>,
    /// All chords with the beat on which they start.
    pub chords: Vec<(f32, Chord)>,
    /// After this many beats, everything starts again.
    pub length: f32,
    pub tempo: [f32; 2],
    /// Players join in and leave at the beginning of a bar, which has so many beats.
    pub bar: f32,
}

impl Score {
    /// The song that goes with a mode. It is worked out when it is needed for the first time.
    pub fn of(mode: GameMode, band: Band) -> &'static Self {
        const COUNT: usize = 2 * GameMode::ALL.len();
        static SCORES: [OnceLock<Score>; COUNT] = [const { OnceLock::new() }; COUNT];
        SCORES[2 * mode as usize + band as usize].get_or_init(|| Self::new(mode, band))
    }

    fn new(mode: GameMode, band: Band) -> Self {
        let song = Song::of(mode);
        let mut score = Self {
            cues: Vec::new(),
            chords: Vec::new(),
            length: 0.0,
            tempo: song.tempo,
            bar: song.bar,
        };
        for (i, section) in song.sections.iter().enumerate() {
            let start = score.length;
            let chords = notation::chords(section.chords);
            let plays = |part: &&Part| part.during.chars().nth(i).is_none_or(|mark| mark == 'x');
            for part in parts(mode, band).iter().filter(plays) {
                let notes = part.play(i, section, &chords).into_iter();
                score.cues.extend(notes.map(|note| Cue {
                    at: start + note.at / BEAT + part.late,
                    length: note.length / BEAT,
                    from: part.from,
                    until: part.until,
                    instrument: part.player,
                    pitch: note.what.0 as f32,
                    gain: part.gain * note.what.1,
                    pan: part.pan,
                    jumps: part.jumps(chord_at(&chords, note.at)),
                }));
            }
            let chords = chords.into_iter();
            score
                .chords
                .extend(chords.map(|chord| (start + chord.at / BEAT, chord.what)));
            score.length += notation::length(section.chords) / BEAT;
        }
        for cue in &mut score.cues {
            // An echo of the end is heard at the beginning.
            cue.at %= score.length;
        }
        score.cues.sort_by(|a, b| a.at.total_cmp(&b.at));
        score
    }
}

#[cfg(test)]
mod tests {
    use super::super::synth::Wave;
    use super::*;

    const BANDS: [Band; 2] = [Band::Chips, Band::Night];

    #[test]
    fn the_voices_of_every_section_are_equally_long() {
        for mode in GameMode::ALL {
            for section in Song::of(mode).sections {
                let length = notation::length(section.chords);
                assert_eq!(notation::length(section.tune), length, "{}", section.tune);
                let second = notation::length(section.second);
                assert!([0.0, length].contains(&second), "{}", section.second);
            }
        }
    }

    #[test]
    fn notes_of_their_own_are_as_long_as_the_section() {
        for mode in GameMode::ALL {
            for part in BANDS.iter().flat_map(|band| parts(mode, *band)) {
                for (i, section) in Song::of(mode).sections.iter().enumerate() {
                    if part.during.chars().nth(i) == Some('.') {
                        continue;
                    }
                    let voices = match part.line {
                        Own(notes, _) => vec![notes],
                        Each(voices) => vec![voices[i]],
                        Endless(voices) => voices.to_vec(),
                        _ => vec![],
                    };
                    for notes in voices {
                        let words = notes.split_whitespace();
                        let count = words.filter(|word| !word.starts_with(['|', '-'])).count();
                        assert_eq!(notation::notes(notes).len(), count, "{notes}");
                        let length = notation::length(section.chords);
                        assert_eq!(notation::length(notes), length, "{notes}");
                    }
                }
            }
        }
    }

    #[test]
    fn lines_without_an_end_are_always_equally_loud() {
        for pitch in 0..12 {
            let shares = (0..10).map(|octave| share(pitch + 12 * octave));
            assert!((shares.sum::<f32>() - 1.5).abs() < 0.001, "{pitch}");
        }
        // They come out of nowhere at one end and disappear at the other one.
        assert_eq!([share(LOUDEST - REACH), share(LOUDEST + REACH)], [0.0; 2]);
        assert_eq!(share(LOUDEST), 1.0);
    }

    #[test]
    fn lines_without_an_end_only_go_down() {
        // The voices of the first line take turns, those of the other one go on by themselves.
        let falling = FALLING.join(" ");
        for (voice, most) in [(falling.as_str(), 2), (DIVING[0], 3), (DIVING[1], 4)] {
            let notes = notation::notes(voice);
            let mut line: Vec<_> = notes.iter().map(|note| note.what).collect();
            // In the end, it begins again an octave lower.
            line.push(line[0] - 12);
            assert!(
                line.windows(2)
                    .all(|two| (0..=most).contains(&(two[0] - two[1]))),
                "{voice}"
            );
        }
    }

    #[test]
    fn everything_in_the_songs_can_be_read() {
        for mode in GameMode::ALL {
            for section in Song::of(mode).sections {
                let words =
                    |text: &str| text.split_whitespace().filter(|word| *word != "|").count();
                let rests = |text: &str| {
                    text.split_whitespace()
                        .filter(|word| word.starts_with('-'))
                        .count()
                };
                for voice in [section.tune, section.second] {
                    assert_eq!(
                        notation::notes(voice).len(),
                        words(voice) - rests(voice),
                        "{voice}"
                    );
                }
                assert_eq!(
                    notation::chords(section.chords).len(),
                    words(section.chords)
                );
            }
        }
    }

    #[test]
    fn every_part_has_something_to_play_in_every_song() {
        for mode in GameMode::ALL {
            let sections = Song::of(mode).sections;
            for band in BANDS {
                for part in parts(mode, band) {
                    assert!([0, sections.len()].contains(&part.during.len()));
                    for (i, section) in sections.iter().enumerate() {
                        if part.during.chars().nth(i) == Some('.') {
                            continue;
                        }
                        let notes = part.play(i, section, &notation::chords(section.chords));
                        let is_empty = |line| match line {
                            Tune(_) => notation::notes(section.tune).is_empty(),
                            Second(_) => section.second.is_empty(),
                            _ => false,
                        };
                        assert!(is_empty(part.line) || !notes.is_empty());
                    }
                }
            }
        }
    }

    /// Which voice of a console plays this: one of the two pulses, the triangle or the noise.
    fn console_voice(wave: Wave) -> usize {
        match wave {
            Wave::Pulse(_) => 0,
            Wave::Steps => 1,
            Wave::Gravel => 2,
            _ => panic!("A console has no {wave:?}"),
        }
    }

    #[test]
    fn a_console_never_needs_more_than_its_four_voices() {
        for band in BANDS {
            let score = Score::new(GameMode::Classic, band);
            // Faster than it ever gets, even in danger, since notes always need some time to end.
            let beats_per_second = 1.2 * score.tempo[1] / 60.0;
            for step in 0..=100 {
                let tension = step as f32 / 100.0;
                // When each of them is free again.
                let free: [&mut [f32]; 3] = [&mut [0.0; 2], &mut [0.0], &mut [0.0]];
                // At its end, the song begins again.
                for start in [0.0, score.length] {
                    for cue in &score.cues {
                        if !(cue.from..cue.until).contains(&tension) {
                            continue;
                        }
                        let (at, instrument) = (start + cue.at, cue.instrument);
                        let length = cue.length + beats_per_second * instrument.release;
                        let mut voices = free[console_voice(instrument.wave)].iter_mut();
                        let voice = voices.find(|free| **free <= at);
                        assert!(voice.is_some(), "{band:?} {tension}: {cue:?}");
                        *voice.unwrap() = at + length;
                        // Others can take over at the beginning of every bar.
                        assert!(
                            cue.at % score.bar + length <= score.bar,
                            "{band:?}: {cue:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_triangle_of_a_console_is_always_equally_loud() {
        for band in BANDS {
            let score = Score::new(GameMode::Classic, band);
            let cues = score.cues.iter();
            for cue in cues.filter(|cue| console_voice(cue.instrument.wave) == 1) {
                let loudness = [cue.gain, cue.instrument.sustain, cue.instrument.level];
                assert_eq!(loudness, [1.0, 1.0, CONSOLE.triangle.level], "{cue:?}");
            }
        }
    }

    #[test]
    fn scores_are_in_order() {
        for mode in GameMode::ALL {
            for band in BANDS {
                let score = Score::new(mode, band);
                assert!(score.cues.is_sorted_by_key(|cue| cue.at));
                assert!(
                    score
                        .cues
                        .iter()
                        .all(|cue| (0.0..score.length).contains(&cue.at))
                );
                // What people and loudspeakers can hear.
                assert!(
                    score
                        .cues
                        .iter()
                        .all(|cue| (28.0..=108.0).contains(&cue.pitch))
                );
                assert!(score.chords.is_sorted_by_key(|(at, _)| *at));
                // A game that has just begun is not silent.
                assert!(
                    score
                        .cues
                        .iter()
                        .any(|cue| cue.from == 0.0 && cue.at == 0.0)
                );
            }
        }
    }
}
