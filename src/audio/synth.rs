//! Makes sounds out of nothing: waves, how they swell and fade, filters, and the room around them.
//!
//! Each step goes through a whole block before the next one begins: first the phases of a wave, then
//! how high it is at each of them, then the filter, and so on. In short loops like these, a processor
//! can work on several samples at once.

use std::array::from_fn;
use std::f32::consts::PI;
use std::mem::swap;

/// Samples for the left and the right ear.
pub type Stereo = [f32; 2];

/// How many samples are made at a time. What changes slowly stands still in the meantime.
pub const BLOCK: usize = 64;
pub type Block = [Stereo; BLOCK];
pub const SILENCE: Block = [[0.0; 2]; BLOCK];
/// A block for one ear.
type Samples = [f32; BLOCK];

/// Below this level, a note has ended.
const FAINTEST: f32 = 0.000_5;
/// How many times a second a long note trembles, and after how many seconds it does so.
const VIBRATO_RATE: f32 = 5.4;
const VIBRATO_DELAY: f32 = 0.2;
/// How fast a bell loses what makes it more than a sine.
const BELL_DECAY: f32 = 5.0;
/// Where a string gets plucked, as a part of its length.
const PLUCKED_AT: f32 = 0.18;
/// How much of a wave that belongs to one ear also gets to the other one.
const CROSSING: f32 = 0.3;
/// How little filters ring by themselves.
const DAMPING: f32 = 1.2;
/// Seconds until a note is silent that has to make way.
const STOP_TIME: f32 = 0.02;
/// How many times a second a note can jump. Consoles do so once for every picture on the screen.
const JUMP_RATE: f32 = 60.0;
/// How many times in every cycle gravel goes somewhere else.
const GRAINS: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    Sine,
    /// Up and down in 16 steps, as in the sound chips of old consoles.
    Steps,
    /// Up for this part of every cycle.
    Pulse(f32),
    Saw,
    /// A sine that another one keeps pushing around: how much faster that one is, and how strong.
    Bell(f32, f32),
    /// A string that is plucked once: how bright it sounds, and for how many seconds.
    String(f32, f32),
    Noise,
    /// Noise as consoles make it: up or down at random. The lower the note, the rougher it is.
    Gravel,
}

/// Which frequencies are left of a wave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Filter {
    Open,
    Below(f32),
    Around(f32),
    Above(f32),
}

/// What notes sound like. All times are in seconds, all intervals in semitones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instrument {
    pub wave: Wave,
    pub filter: Filter,
    /// How many octaves further up the filter is when a note begins, and how long it takes to come
    /// down.
    pub sweep: (f32, f32),
    /// How long it takes until a note is loudest, and then until it has faded to the level that it
    /// keeps, which is a part of the loudest one. If that is 0, the note rings for as long as it likes.
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    /// How long it takes to fall silent at the end.
    pub release: f32,
    /// How much too high a note begins, and how long it takes to come down. Makes a drum of a sine.
    pub fall: (f32, f32),
    /// The interval between two waves, one for each ear. A single one is in the middle.
    pub spread: f32,
    /// By how much long notes tremble.
    pub vibrato: f32,
    pub level: f32,
    /// How much of it gets into the room and comes back from its walls.
    pub room: f32,
}

impl Instrument {
    pub const PLAIN: Self = Self {
        wave: Wave::Sine,
        filter: Filter::Open,
        sweep: (0.0, 0.1),
        attack: 0.002,
        decay: 0.3,
        sustain: 1.0,
        release: 0.05,
        fall: (0.0, 0.05),
        spread: 0.0,
        vibrato: 0.0,
        level: 1.0,
        room: 0.0,
    };
}

/// A note as it is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub instrument: &'static Instrument,
    /// In semitones, where 69 is the A with 440 Hz.
    pub pitch: f32,
    /// Seconds from now until it begins, and from there until it ends.
    pub delay: f32,
    pub length: f32,
    pub gain: f32,
    /// From -1 on the left to 1 on the right.
    pub pan: f32,
    /// The intervals between which it keeps jumping. This is so fast that they sound like a chord.
    pub jumps: [f32; 4],
}

fn frequency(pitch: f32) -> f32 {
    440.0 * ((pitch - 69.0) / 12.0).exp2()
}

/// How far something gets with every step if all but a twentieth of the way takes this long.
fn approach(seconds: f32, steps_per_second: f32) -> f32 {
    1.0 - (-3.0 / (seconds * steps_per_second).max(0.01)).exp()
}

/// Adds a part of a sound to others.
fn add(others: &mut Block, sound: &Block, part: f32) {
    let samples = sound.as_flattened();
    for (other, sample) in others.as_flattened_mut().iter_mut().zip(samples) {
        *other += part * sample;
    }
}

/// Goes round `step` times with every sample, and writes down how much of the round is over.
fn go(phase: &mut f32, step: f32, output: &mut [f32]) {
    for sample in output {
        *sample = *phase;
        *phase += step;
        // This is seldom true. With an `if`, the compiler would work it out for every sample.
        while *phase >= 1.0 {
            *phase -= 1.0;
        }
    }
}

/// Takes a phase that has gone a little too far back to where it belongs, between 0 and 1.
fn wrap(phase: f32) -> f32 {
    if phase >= 1.0 {
        phase - 1.0
    } else if phase < 0.0 {
        phase + 1.0
    } else {
        phase
    }
}

/// The sine of a phase. Faster than the real one, and close enough for the ear.
fn sine(phase: f32) -> f32 {
    let x = 0.5 - phase;
    // A parabola of the right height, bent into the right shape.
    let y = 8.0 * x - 16.0 * x * x.abs();
    y * (0.775 + 0.225 * y.abs())
}

/// Rounds off a wave where it jumps, which is when `phase` starts again. Otherwise high notes would
/// come with lower ones that do not belong to them. A round has so many samples.
fn corner(phase: f32, round: f32) -> f32 {
    // This is 0 except for the last sample before the jump and the first one after it.
    let since = phase * round;
    let near = since - since.clamp(1.0, round - 1.0);
    near * near.abs()
}

/// Numbers from -1 to 1 without any order.
struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 23) as f32 - 1.0
    }
}

/// Something that goes round and round.
#[derive(Clone, Copy, Default)]
struct Oscillator {
    /// How much of the round is over, from 0 to 1. Bells have another wave that pushes them. With
    /// gravel, that is where it is right now.
    phase: f32,
    pusher: f32,
}

impl Oscillator {
    /// Goes round `step` times with every sample. The height of the wave depends on the phase.
    fn draw(&mut self, output: &mut [f32], step: f32, mut height: impl FnMut(f32) -> f32) {
        go(&mut self.phase, step, output);
        for sample in output {
            *sample = height(*sample);
        }
    }

    /// `push` is how much bells are still pushed around.
    fn play(&mut self, output: &mut [f32], wave: Wave, step: f32, push: f32, noise: &mut Noise) {
        let round = 1.0 / step;
        match wave {
            Wave::Sine => self.draw(output, step, sine),
            Wave::Steps => self.draw(output, step, |phase| {
                let height = 1.0 - (2.0 * phase - 1.0).abs();
                (15.0 * height + 0.5) as i32 as f32 / 7.5 - 1.0
            }),
            Wave::Pulse(width) => self.draw(output, step, |phase| {
                let is_up = if phase < width { 1.0 } else { 0.0 };
                // While it is up, the last time that this ended was in the round before.
                let since_end = phase - width + is_up;
                // The shorter it is up, the higher it gets. This keeps the wave in the middle.
                2.0 * (is_up - width) + corner(phase, round) - corner(since_end, round)
            }),
            Wave::Saw => self.draw(output, step, |phase| {
                2.0 * phase - 1.0 - corner(phase, round)
            }),
            Wave::Bell(ratio, depth) => {
                let mut pushers = [0.0; BLOCK];
                let pushers = &mut pushers[..output.len()];
                go(&mut self.pusher, (ratio * step).fract(), pushers);
                go(&mut self.phase, step, output);
                for (sample, pusher) in output.iter_mut().zip(pushers) {
                    *sample = sine(wrap(*sample + depth * push * sine(*pusher)));
                }
            }
            Wave::Noise => output.fill_with(|| noise.next()),
            Wave::Gravel => {
                let step = (GRAINS * step).min(1.0);
                let mut grain = self.pusher;
                self.draw(output, step, |phase| {
                    if phase < step {
                        grain = noise.next().signum();
                    }
                    grain
                });
                self.pusher = grain;
            }
            Wave::String(..) => {}
        }
    }
}

/// What it takes to run a filter at a certain frequency.
struct FilterShape {
    /// How much of what is in each of the two integrators stays there with every sample, how much gets
    /// from one to the other, and how much comes in.
    stays: [f32; 2],
    crosses: f32,
    enters: [f32; 2],
}

impl FilterShape {
    fn new(frequency: f32, rate: f32) -> Self {
        let g = (PI * (frequency / rate).min(0.45)).tan();
        let a = 1.0 / (1.0 + g * (g + DAMPING));
        let [b, c] = [g * a, g * g * a];
        Self {
            stays: [2.0 * a - 1.0, 1.0 - 2.0 * c],
            crosses: 2.0 * b,
            enters: [b, c],
        }
    }
}

/// Two integrators in a loop for each ear, one for what is around the frequency and one for what is
/// below it. Unlike others, this kind of filter stays calm while it moves.
#[derive(Default)]
struct FilterState {
    around: Stereo,
    below: Stereo,
}

impl FilterState {
    /// Leaves only a part of a sound. The filter is so many octaves further up than usual.
    fn play(&mut self, block: &mut Block, filter: Filter, octaves: f32, rate: f32) {
        let shape = |frequency: f32| FilterShape::new(frequency * octaves.exp2(), rate);
        // Which part it is gets decided once, and not again for every sample.
        match filter {
            Filter::Open => {}
            Filter::Below(it) => self.run(block, &shape(it), |_, _, below| below),
            Filter::Around(it) => self.run(block, &shape(it), |_, around, _| around),
            Filter::Above(it) => {
                self.run(block, &shape(it), |all, around, below| all - around - below);
            }
        }
    }

    fn run(&mut self, block: &mut Block, shape: &FilterShape, part: impl Fn(f32, f32, f32) -> f32) {
        for frame in block {
            for ear in 0..2 {
                let input = frame[ear];
                let [around, below] = [self.around[ear], self.below[ear]];
                self.around[ear] =
                    shape.stays[0] * around + shape.enters[0] * input - shape.crosses * below;
                self.below[ear] =
                    shape.stays[1] * below + shape.enters[1] * input + shape.crosses * around;
                // The integrators hold one half of it before the sample and one half after it.
                let around = DAMPING * (around + self.around[ear]);
                let below = below + self.below[ear];
                frame[ear] = part(input, around, below);
            }
        }
    }
}

/// Lets only what is low get through, like a wall.
#[derive(Default)]
pub struct Muffler(FilterState);

impl Muffler {
    pub fn play(&mut self, block: &mut Block, frequency: f32, rate: f32) {
        self.0.play(block, Filter::Below(frequency), 0.0, rate);
    }
}

/// Holds sounds for a while.
struct Delay {
    samples: Vec<f32>,
    next: usize,
}

impl Delay {
    fn new(length: usize) -> Self {
        Self {
            samples: vec![0.0; length],
            next: 0,
        }
    }

    /// Goes through some samples, each together with the one that was put in long enough ago. What is
    /// left in the place of that one comes out the next time.
    fn pass<T>(&mut self, mut samples: &mut [T], mut exchange: impl FnMut(&mut T, &mut f32)) {
        while !samples.is_empty() {
            let held = &mut self.samples[self.next..];
            let count = held.len().min(samples.len());
            let (now, later) = samples.split_at_mut(count);
            for (sample, held) in now.iter_mut().zip(held) {
                exchange(sample, held);
            }
            self.next += count;
            if self.next == self.samples.len() {
                self.next = 0;
            }
            samples = later;
        }
    }
}

/// A string. What runs along it comes back a little weaker and duller each time.
struct Rope {
    length: Delay,
    /// How much of the sample before gets mixed in, and what is left after a round.
    dullness: f32,
    loss: f32,
    /// The string is a whole number of samples long. A filter that only delays makes up for the rest.
    tuning: f32,
    last_sample: f32,
    last_dulled: f32,
    last_tuned: f32,
}

impl Rope {
    fn new(frequency: f32, brightness: f32, seconds: f32, rate: f32, noise: &mut Noise) -> Self {
        let dullness = 0.5 * (1.0 - brightness);
        let length = rate / frequency - dullness;
        let whole = (length - 0.1).floor().max(2.0);
        let rest = (length - whole).max(0.0);
        let count = whole as usize;

        // A pluck is a jumble of all frequencies. The string keeps those that fit.
        let mut last = 0.0;
        let mut jumble = || {
            last += (0.2 + 0.8 * brightness) * (noise.next() - last);
            last
        };
        let pluck: Vec<f32> = (0..count).map(|_| jumble()).collect();
        let shift = ((whole * PLUCKED_AT) as usize).max(1);
        let mut samples: Vec<f32> = (0..count)
            .map(|i| pluck[i] - pluck[(i + shift) % count])
            .collect();
        // Now every one has to be equally loud.
        let power = samples.iter().map(|sample| sample * sample).sum::<f32>() / whole;
        let scale = 0.4 / power.sqrt().max(0.01);
        for sample in &mut samples {
            *sample *= scale;
        }
        Self {
            length: Delay { samples, next: 0 },
            dullness,
            loss: 0.001_f32.powf(1.0 / (frequency * seconds)),
            tuning: (1.0 - rest) / (1.0 + rest),
            last_sample: 0.0,
            last_dulled: 0.0,
            last_tuned: 0.0,
        }
    }

    fn play(&mut self, output: &mut [f32]) {
        self.length.pass(output, |output, held| {
            let sample = *held;
            let mixed = sample + self.dullness * (self.last_sample - sample);
            let dulled = self.loss * mixed;
            let tuned = self.tuning * (dulled - self.last_tuned) + self.last_dulled;
            self.last_sample = sample;
            self.last_dulled = dulled;
            self.last_tuned = tuned;
            *held = tuned;
            *output = sample;
        });
    }
}

/// How a level gets closer and closer to another one.
struct Fade {
    seconds: f32,
    rate: f32,
    /// What is left of the way after so many samples.
    left: Samples,
}

impl Fade {
    fn new(seconds: f32, rate: f32) -> Self {
        let step = approach(seconds, rate);
        let mut left = 1.0;
        let left = from_fn(|_| {
            left -= step * left;
            left
        });
        Self {
            seconds,
            rate,
            left,
        }
    }

    /// Writes down where the level is with every sample.
    fn play(&mut self, level: &mut f32, goal: f32, output: &mut [f32], rate: f32) {
        // Another device may have taken over.
        if rate != self.rate {
            *self = Self::new(self.seconds, rate);
        }
        let way = *level - goal;
        for (output, left) in output.iter_mut().zip(&self.left) {
            *output = goal + way * left;
        }
        if let Some(last) = output.last() {
            *level = *last;
        }
    }
}

/// A note that is being played.
pub struct Voice {
    note: Note,
    /// Samples until it begins, from there until it ends, and since it has begun.
    delay: usize,
    length: usize,
    age: usize,
    /// One for each ear, but only the first one is used if both hear the same.
    waves: [Oscillator; 2],
    filter: FilterState,
    rope: Option<Rope>,
    noise: Noise,
    level: f32,
    /// Set once the level has been at its highest.
    is_fading: bool,
    is_stopped: bool,
    /// How the level gets from its highest to the one that it keeps, and at the end to silence.
    decay: Fade,
    release: Fade,
}

impl Voice {
    /// `seed` makes notes with noise in them differ from each other.
    pub fn new(note: Note, seed: u32, rate: f32) -> Self {
        let mut noise = Noise::new(seed);
        let rope = match note.instrument.wave {
            Wave::String(brightness, seconds) => {
                let frequency = frequency(note.pitch);
                Some(Rope::new(frequency, brightness, seconds, rate, &mut noise))
            }
            _ => None,
        };
        let samples = |seconds: f32| (seconds * rate).max(0.0) as usize;
        let wave = |phase| Oscillator { phase, pusher: 0.0 };
        Self {
            delay: samples(note.delay),
            length: samples(note.length),
            age: 0,
            waves: [wave(0.0), wave(0.37)],
            filter: FilterState::default(),
            rope,
            noise,
            level: 0.0,
            is_fading: false,
            is_stopped: false,
            decay: Fade::new(note.instrument.decay, rate),
            release: Fade::new(note.instrument.release, rate),
            note,
        }
    }

    #[cfg(test)]
    pub fn pitch(&self) -> f32 {
        self.note.pitch
    }

    /// Ends the note at once, but without a crack.
    pub fn stop(&mut self) {
        self.is_stopped = true;
    }

    /// Adds what comes next to what goes directly to the ears, and to what goes to the room. Returns
    /// whether there is more to come.
    pub fn play(&mut self, direct: &mut Block, room: &mut Block, rate: f32) -> bool {
        if self.is_stopped && self.age == 0 {
            return false;
        }
        let silent = self.delay.min(BLOCK);
        self.delay -= silent;
        if silent == BLOCK {
            return true;
        }
        let instrument = self.note.instrument;
        let age = self.age as f32 / rate;
        let fading = |(amount, seconds): (f32, f32)| amount * (-3.0 * age / seconds).exp();
        let trembling = instrument.vibrato
            * ((age - VIBRATO_DELAY) * 4.0).clamp(0.0, 1.0)
            * (2.0 * PI * VIBRATO_RATE * age).sin();
        let jump = self.note.jumps[(age * JUMP_RATE) as usize % self.note.jumps.len()];
        let pitch = self.note.pitch + jump + fading(instrument.fall) + trembling;
        let push = (-BELL_DECAY * age).exp();

        let has_two = instrument.spread > 0.0 && self.rope.is_none();
        let mut waves = [[0.0; BLOCK]; 2];
        for (side, wave) in waves.iter_mut().enumerate().take(1 + usize::from(has_two)) {
            let wave = &mut wave[silent..];
            if let Some(rope) = &mut self.rope {
                rope.play(wave);
            } else {
                let pitch = pitch + (side as f32 - 0.5) * instrument.spread;
                let step = (frequency(pitch) / rate).min(0.5);
                self.waves[side].play(wave, instrument.wave, step, push, &mut self.noise);
            }
        }
        let [left, right] = &waves;
        let mut sound: Block = if has_two {
            from_fn(|i| [left[i] + CROSSING * right[i], right[i] + CROSSING * left[i]])
        } else {
            from_fn(|i| [left[i]; 2])
        };
        let (filter, octaves) = (instrument.filter, fading(instrument.sweep));
        self.filter.play(&mut sound, filter, octaves, rate);

        let mut levels = [0.0; BLOCK];
        self.swell(&mut levels[silent..], rate);
        self.age += BLOCK - silent;
        let gain = instrument.level * self.note.gain;
        let sides = [-1.0, 1.0].map(|side| gain * (0.5 + 0.5 * side * self.note.pan).sqrt());
        for ([left, right], level) in sound.iter_mut().zip(levels) {
            *left *= sides[0] * level;
            *right *= sides[1] * level;
        }
        add(direct, &sound, 1.0);
        if instrument.room > 0.0 {
            add(room, &sound, instrument.room);
        }
        let is_ending = match instrument.sustain {
            _ if self.is_stopped => true,
            0.0 => self.is_fading,
            _ => self.age >= self.length,
        };
        !(is_ending && self.level < FAINTEST)
    }

    /// Writes down how loud the note is with each of the next samples.
    fn swell(&mut self, levels: &mut [f32], rate: f32) {
        let instrument = self.note.instrument;
        let until_end = match instrument.sustain {
            _ if self.is_stopped => 0,
            0.0 => levels.len(),
            _ => self.length.saturating_sub(self.age).min(levels.len()),
        };
        let (before, after) = levels.split_at_mut(until_end);
        let rise = 1.0 / (instrument.attack * rate).max(1.0);
        let mut risen = 0;
        while !self.is_fading && risen < before.len() {
            self.level += rise;
            self.is_fading = self.level >= 1.0;
            before[risen] = self.level;
            risen += 1;
        }
        let fading = &mut before[risen..];
        let level = &mut self.level;
        self.decay.play(level, instrument.sustain, fading, rate);
        let end = if self.is_stopped {
            &mut Fade::new(STOP_TIME, rate)
        } else {
            &mut self.release
        };
        end.play(level, 0.0, after, rate);
    }
}

/// How far apart the walls of the room are, in milliseconds. No two of them have much in common, so
/// their echoes blur into each other.
const WALLS: [f32; 8] = [31.7, 37.3, 41.9, 47.1, 53.3, 59.9, 67.1, 73.7];
/// What stands around in the room scatters sounds before they get to the walls. These are the ways
/// between things to the left and to the right of the listener.
const THINGS: [[f32; 4]; 2] = [[4.3, 6.7, 9.1, 12.9], [4.7, 6.1, 9.7, 12.1]];
const SCATTERING: f32 = 0.65;
/// How long it takes until an echo cannot be heard any more, and from which frequency on the walls
/// swallow a good part of it.
pub const ECHO_TIME: f32 = 2.4;
const DULL_FROM: f32 = 6500.0;
/// With this, as much comes back in the end as has gone in if it is noise, and two or three times as
/// much if it is music, which has fewer high notes.
const ECHO_LEVEL: f32 = 0.37;
/// This goes into the room all the time. Nobody can hear it, but without it, echoes would fade away to
/// numbers so close to zero that many processors need far longer for them.
const HUM: f32 = 1e-20;

/// A large, soft room. What goes in keeps coming back from its walls.
pub struct Room {
    things: [[Delay; 4]; 2],
    /// What comes back from each wall with the next block. The rest of the way is a block shorter for
    /// that.
    echoes: [[f32; WALLS.len()]; BLOCK],
    distances: [Delay; WALLS.len()],
    losses: [f32; WALLS.len()],
    last: [f32; WALLS.len()],
    softness: f32,
}

impl Room {
    pub fn new(rate: f32) -> Self {
        // In samples. The numbers are odd, because such ways have little in common.
        let way = |ms: f32| (ms / 1000.0 * rate) as usize | 1;
        let distance = |ms| way(ms).saturating_sub(BLOCK).max(1);
        Self {
            things: THINGS.map(|side| side.map(|ms| Delay::new(way(ms)))),
            echoes: [[0.0; WALLS.len()]; BLOCK],
            distances: WALLS.map(|ms| Delay::new(distance(ms))),
            losses: WALLS.map(|ms| 0.001_f32.powf(ms / 1000.0 / ECHO_TIME)),
            last: [0.0; WALLS.len()],
            softness: 1.0 - (-2.0 * PI * DULL_FROM / rate).exp(),
        }
    }

    /// Adds what comes back while this goes in.
    pub fn play(&mut self, input: &Block, output: &mut Block) {
        let scattered = self.scatter(input);
        for (i, echoes) in self.echoes.iter_mut().enumerate() {
            for (wall, echo) in echoes.iter().enumerate() {
                output[i][wall % 2] += ECHO_LEVEL * echo;
            }
            let last = self.last;
            self.last = from_fn(|wall| last[wall] + self.softness * (echoes[wall] - last[wall]));
            let back: [f32; WALLS.len()] = from_fn(|wall| self.last[wall] * self.losses[wall]);
            // Every wall sends a part of its echo to all others.
            let shared = back.iter().sum::<f32>() * 2.0 / WALLS.len() as f32;
            *echoes = from_fn(|wall| scattered[wall % 2][i] + back[wall] - shared);
        }
        for (wall, distance) in self.distances.iter_mut().enumerate() {
            distance.pass(&mut self.echoes, |echoes, held| {
                swap(&mut echoes[wall], held)
            });
        }
    }

    /// What gets to the walls on the left and on the right.
    fn scatter(&mut self, input: &Block) -> [Samples; 2] {
        let mut scattered: [Samples; 2] = from_fn(|side| input.map(|frame| frame[side] + HUM));
        for (samples, things) in scattered.iter_mut().zip(&mut self.things) {
            for way in things {
                way.pass(samples, |sample, held| {
                    let before = *held;
                    *held = *sample + SCATTERING * before;
                    *sample = before - SCATTERING * *held;
                });
            }
        }
        scattered
    }
}

#[cfg(test)]
mod tests {
    use super::super::instruments::*;
    use super::*;

    const RATE: f32 = 48_000.0;

    /// All that is heard of a note, but not more than a few seconds.
    fn play(note: Note) -> Vec<f32> {
        let mut voice = Voice::new(note, 1, RATE);
        let mut samples = Vec::new();
        let mut goes_on = true;
        while goes_on && samples.len() < 10 * RATE as usize {
            let mut direct = SILENCE;
            goes_on = voice.play(&mut direct, &mut SILENCE.clone(), RATE);
            samples.extend(direct.map(|[left, _]| left));
        }
        samples
    }

    fn note(instrument: &'static Instrument, pitch: f32) -> Note {
        Note {
            instrument,
            pitch,
            delay: 0.0,
            length: 0.5,
            gain: 1.0,
            pan: 0.0,
            jumps: [0.0; 4],
        }
    }

    /// How much of a frequency there is in some samples.
    fn part(samples: &[f32], frequency: f32) -> f32 {
        let angle = |i: usize| 2.0 * PI * (i as f32 * frequency / RATE).fract();
        let sums = samples
            .iter()
            .enumerate()
            .fold([0.0; 2], |[a, b], (i, sample)| {
                [a + sample * angle(i).cos(), b + sample * angle(i).sin()]
            });
        sums[0].hypot(sums[1]) / samples.len() as f32
    }

    #[test]
    fn every_instrument_is_in_tune() {
        static SINE: Instrument = Instrument::PLAIN;
        for instrument in [
            &SINE,
            &CHIP_LEAD,
            &CHIP_BASS,
            &CONSOLE.thin,
            &CONSOLE.triangle,
            &BALALAIKA,
            &HARP,
            &PIZZICATO,
            &CELESTA,
            &DEEP,
        ] {
            for pitch in [45.0, 69.0, 81.0] {
                let samples = play(note(instrument, pitch));
                let samples = &samples[RATE as usize / 20..][..RATE as usize / 4];
                let near = |cents: f32| part(samples, frequency(pitch + cents / 100.0));
                let best = (-40..=40).step_by(5).map(|cents| cents as f32);
                let best = best.max_by(|a, b| near(*a).total_cmp(&near(*b))).unwrap();
                assert!(best.abs() <= 5.0, "{instrument:?} {pitch}: {best} cents");
            }
        }
    }

    #[test]
    fn every_note_ends() {
        for instrument in [&FIDDLE, &HARP, &KICK, &MIST, &CHIP_LEAD, &CONSOLE.wind] {
            let samples = play(note(instrument, 60.0));
            assert!(samples.len() < 10 * RATE as usize, "{instrument:?}");
            assert!(samples.iter().all(|sample| sample.abs() <= 1.0));
            assert!(samples.last().unwrap().abs() < 0.001, "{instrument:?}");
        }
    }

    #[test]
    fn a_note_that_jumps_sounds_like_a_chord() {
        let samples = play(Note {
            jumps: [0.0, 4.0, 7.0, 12.0],
            ..note(&CONSOLE.triangle, 57.0)
        });
        let share = |interval: f32| part(&samples, frequency(57.0 + interval));
        for interval in [0.0, 4.0, 7.0, 12.0] {
            assert!(share(interval) > 2.0 * share(9.5), "{interval}");
        }
    }

    #[test]
    fn notes_begin_exactly_when_they_should() {
        let delay = 1000.0 / RATE;
        let samples = play(Note {
            delay,
            ..note(&CHIP_LEAD, 69.0)
        });
        let first = samples.iter().position(|sample| *sample != 0.0);
        assert!((998..=1001).contains(&first.unwrap()), "{first:?}");
    }

    #[test]
    fn a_delay_changes_nothing_about_a_note() {
        static SINE: Instrument = Instrument::PLAIN;
        let at_once = play(note(&SINE, 69.0));
        let later = play(Note {
            delay: 10.5 / RATE,
            ..note(&SINE, 69.0)
        });
        for (sample, later) in at_once.iter().zip(&later[10..]) {
            assert!((sample - later).abs() < 1e-4, "{sample} {later}");
        }
    }

    #[test]
    fn a_note_that_is_stopped_does_not_crack() {
        let mut voice = Voice::new(note(&CHIP_BASS, 45.0), 1, RATE);
        let mut last = 0.0;
        let mut blocks = 0;
        loop {
            let mut block = SILENCE;
            let goes_on = voice.play(&mut block, &mut SILENCE.clone(), RATE);
            for [left, _] in block {
                // The steps of the wave itself.
                assert!((left - last).abs() < 0.04, "{last} {left}");
                last = left;
            }
            blocks += 1;
            if blocks == 100 {
                voice.stop();
            }
            if !goes_on {
                break;
            }
        }
        assert!(blocks < 150, "{blocks}");
    }

    #[test]
    fn levels_are_the_same_as_step_by_step() {
        // How long each note is, and after how many blocks it is stopped.
        for (instrument, seconds, stop) in [
            (&FIDDLE, 0.1003, 200),
            (&FIDDLE, 0.01, 200),
            (&BRASS, 0.2, 90),
            (&MIST, 0.25, 2),
            (&CELESTA, 0.1, 150),
            (&KICK, 0.1, 200),
        ] {
            let mut voice = Voice::new(note(instrument, 60.0), 1, RATE);
            voice.length = (seconds * RATE) as usize;
            let (mut expected, mut is_fading) = (0.0, false);
            for block in 0..200 {
                // Another device takes over.
                let rate = if block < 40 { RATE } else { RATE / 3.0 };
                voice.is_stopped = block >= stop;
                let mut levels = [0.0; BLOCK];
                voice.swell(&mut levels, rate);
                for level in levels {
                    let is_over = instrument.sustain > 0.0 && voice.age >= voice.length;
                    let (goal, seconds) = match () {
                        () if voice.is_stopped => (0.0, STOP_TIME),
                        () if is_over => (0.0, instrument.release),
                        () => (instrument.sustain, instrument.decay),
                    };
                    if voice.is_stopped || is_over || is_fading {
                        expected += approach(seconds, rate) * (goal - expected);
                    } else {
                        expected += 1.0 / (instrument.attack * rate);
                        is_fading = expected >= 1.0;
                    }
                    voice.age += 1;
                    let is_same = (level - expected).abs() < 0.001;
                    assert!(is_same, "{instrument:?} {level} {expected}");
                }
            }
        }
    }

    #[test]
    fn only_samples_next_to_a_jump_are_rounded_off() {
        for step in [0.001, 0.02, 0.3, 0.5] {
            for phase in (0..1000).map(|i| i as f32 / 1000.0) {
                let expected = if phase < step {
                    -(1.0 - phase / step).powi(2)
                } else if phase > 1.0 - step {
                    (1.0 - (1.0 - phase) / step).powi(2)
                } else {
                    0.0
                };
                let found = corner(phase, 1.0 / step);
                assert!((found - expected).abs() < 0.001, "{phase} {step}");
            }
        }
    }

    #[test]
    fn waves_are_in_the_middle() {
        for wave in [
            Wave::Sine,
            Wave::Steps,
            Wave::Pulse(0.125),
            Wave::Pulse(0.5),
            Wave::Saw,
        ] {
            let mut samples = [0.0; 1000];
            Oscillator::default().play(&mut samples, wave, 0.01, 0.0, &mut Noise::new(1));
            let sum: f32 = samples.iter().sum();
            let loudest = samples.into_iter().fold(0.0, f32::max);
            assert!(sum.abs() < 2.0, "{wave:?} {sum}");
            assert!((0.9..=1.8).contains(&loudest), "{wave:?} {loudest}");
        }
    }

    /// How loud each ear hears a tone of its own through a filter.
    fn filtered(filter: Filter, frequencies: Stereo) -> Stereo {
        let mut state = FilterState::default();
        let mut tones = [Oscillator::default(); 2];
        let mut loudest = [0.0_f32; 2];
        for block in 0..100 {
            let mut sound = SILENCE;
            for ear in 0..2 {
                let mut samples = [0.0; BLOCK];
                tones[ear].draw(&mut samples, frequencies[ear] / RATE, sine);
                for (frame, sample) in sound.iter_mut().zip(samples) {
                    frame[ear] = sample;
                }
            }
            state.play(&mut sound, filter, 0.0, RATE);
            // The beginning of a tone has all kinds of frequencies.
            if block > 50 {
                for [left, right] in sound {
                    loudest = [loudest[0].max(left.abs()), loudest[1].max(right.abs())];
                }
            }
        }
        loudest
    }

    #[test]
    fn filters_let_through_what_they_should_for_each_ear() {
        for (filter, expected) in [
            (Filter::Open, [1.0, 1.0]),
            (Filter::Below(1000.0), [1.0, 0.0]),
            (Filter::Around(1000.0), [0.0, 0.0]),
            (Filter::Above(1000.0), [0.0, 1.0]),
        ] {
            let [low, high] = filtered(filter, [50.0, 15_000.0]);
            assert!((low - expected[0]).abs() < 0.1, "{filter:?} {low}");
            assert!((high - expected[1]).abs() < 0.1, "{filter:?} {high}");
            assert_eq!(filtered(filter, [15_000.0, 50.0]), [high, low]);
            let [silence, middle] = filtered(filter, [0.0, 1000.0]);
            assert!(silence == 0.0 && middle > 0.8, "{filter:?} {middle}");
        }
    }

    #[test]
    fn the_room_gets_its_part_of_every_note() {
        for instrument in [&HARP, &MIST, &CHIP_LEAD] {
            let mut voice = Voice::new(note(instrument, 60.0), 1, RATE);
            let [mut direct, mut room] = [SILENCE; 2];
            voice.play(&mut direct, &mut room, RATE);
            assert_ne!(direct, SILENCE);
            for (direct, room) in direct.as_flattened().iter().zip(room.as_flattened()) {
                assert!((instrument.room * direct - room).abs() < 1e-6);
            }
        }
    }

    /// What comes back from a room for so many seconds after a click.
    fn echoes(room: &mut Room, click: Stereo, seconds: f32, rate: f32) -> Vec<Stereo> {
        let mut input = SILENCE;
        input[0] = click;
        let mut heard = Vec::new();
        for _ in 0..(seconds * rate) as usize / BLOCK {
            let mut output = SILENCE;
            room.play(&input, &mut output);
            input = SILENCE;
            heard.extend(output);
        }
        heard
    }

    #[test]
    fn echoes_fade_away() {
        let echoes = echoes(&mut Room::new(RATE), [1.0; 2], 5.0, RATE);
        let loudest = |second: &[Stereo]| {
            let samples = second.as_flattened().iter();
            samples.fold(0.0_f32, |a, b| a.max(b.abs()))
        };
        let seconds: Vec<f32> = echoes.chunks(RATE as usize).map(loudest).collect();
        assert!(seconds[0] > 0.01 && seconds[4] < 0.000_01, "{seconds:?}");
        assert!(seconds.is_sorted_by(|a, b| a > b));
    }

    #[test]
    fn echoes_take_the_same_time_on_every_device() {
        for rate in [8000.0, 44_100.0, 96_000.0] {
            let echoes = echoes(&mut Room::new(rate), [1.0; 2], 0.1, rate);
            // The first two walls are the nearest ones, one on each side.
            for (ear, expected) in WALLS.into_iter().take(2).enumerate() {
                let first = echoes.iter().position(|frame| frame[ear].abs() > 0.01);
                let ms = 1000.0 * first.unwrap() as f32 / rate;
                assert!((ms - expected).abs() < 2000.0 / rate, "{rate} {ms}");
            }
        }
    }

    #[test]
    fn echoes_from_one_side_get_to_the_other_one() {
        let echoes = echoes(&mut Room::new(RATE), [1.0, 0.0], 1.0, RATE);
        let [left, right] = [0, 1].map(|ear| echoes.iter().map(|it| it[ear].powi(2)).sum::<f32>());
        assert!(right > 0.1 * left, "{left} {right}");
    }

    #[test]
    fn echoes_never_get_too_faint_for_the_processor() {
        let mut room = Room::new(RATE);
        echoes(&mut room, [1.0; 2], 2.0 * ECHO_TIME, RATE);
        let delays = room.things.iter().flatten().chain(&room.distances);
        let samples = delays.flat_map(|delay| &delay.samples);
        assert!(samples.chain(&room.last).all(|it| !it.is_subnormal()));
    }

    #[test]
    fn delays_can_be_shorter_than_a_block() {
        for length in [1, 35, BLOCK - 1, BLOCK, BLOCK + 1, 1000] {
            for count in [BLOCK, 23] {
                let mut delay = Delay::new(length);
                let mut samples: Vec<f32> = (0..5000).map(|i| i as f32).collect();
                for part in samples.chunks_mut(count) {
                    delay.pass(part, swap);
                }
                for (i, sample) in samples.into_iter().enumerate() {
                    assert_eq!(sample, i.saturating_sub(length) as f32);
                }
            }
        }
    }

    #[test]
    fn slow_devices_cannot_upset_anything() {
        for instrument in [&CHIME, &GLITTER, &HARP, &NEON, &CHIP_LEAD] {
            let mut voice = Voice::new(note(instrument, 108.0), 1, 8000.0);
            for _ in 0..100 {
                let mut block = SILENCE;
                voice.play(&mut block, &mut SILENCE.clone(), 8000.0);
                assert!(block.as_flattened().iter().all(|sample| sample.abs() < 2.0));
            }
        }
    }
}
