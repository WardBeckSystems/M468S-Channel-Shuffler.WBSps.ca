// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M468S Channel Shuffler (user, 2026-12-13, at the TRIM rack: "trim is cool, we also need a channel shuffler. so N
//! inputs can be shuffled 1:1 or 1 to some or one to 2 or 1:1, so there needs to be a small matrix on the module for
//! shuffling as well"). Numbered in the M468 family (8 Way Relay Switcher, M468AN Routing Switcher): a router of a
//! flow's own channels.
//!
//! One flow in (1 … 16 channels, as many as its source has) and the same number out. Every output takes the inputs
//! that its column of the crosspoint matrix picks:
//! - one input: that input, sample for sample (1:1, swaps, reorders, one input to many outputs);
//! - no input: silence;
//! - two or more inputs: their sum, each at the pan law (`law_db` 3: 1/√k, the power stays; 6: 1/k, the level stays
//!   for a correlated pair).
//!
//! A change of the matrix (a crosspoint, a preset, the law, IN) never clicks: the gains go from the old matrix to the
//! new one in a straight line over one block (at least `MIN_FADE` samples), a cross-fade between the two mixes. At
//! the end of the fade the gains are exact (1.0 and 0.0), so THRU is the input itself.
//!
//! Settings (JSON (JavaScript Object Notation), as every insert of Ward-Beck-Plugin-Core/inserts):
//! - `insert` IN / OUT (OUT: straight through, faded too)
//! - `route` 16 lists, one per output, of the inputs (1 … 16) it takes
//! - `law_db` 3 or 6: the sum law
//! - `preset` 0 … 6 sets the matrix (THRU, SWAP L/R, MONO, L→BOTH, R→BOTH, FILM→SMPTE (Society of Motion Picture and Television Engineers), SMPTE→FILM); read back, the
//!   preset the matrix is now (−1: none)
//! - `xp` "i,o": turns the crosspoint of input i and output o on or off (write only: the face's matrix keys)
//! - `ch` the channels of the flow now (read only)
//!
//! Meters: `lamp` (IN).

use serde_json::{json, Map, Value};

/// The most channels the matrix has. Why: the user's "up to 16" (2026-12-13); the face's 16 × 16 keys.
pub const MAXIMUM_CHANNELS: usize = 16;
/// The shortest cross-fade, samples. Why: "crossfade over one block"; a block of a few samples would still click.
pub const MINIMUM_FADE: usize = 32;

/// The presets, in the order of the face's keys. Why: the user's keys (THRU, SWAP L/R, MONO, L→BOTH, R→BOTH, 5.1
/// reorders), 2026-12-13.
pub const PRESETS: [&str; 7] = ["THRU", "SWAP L/R", "MONO", "L>BOTH", "R>BOTH", "FILM>SMPTE", "SMPTE>FILM"];

/// One output's inputs, bit i = input i + 1. Why: 16 inputs fit a u16; a sum is its popcount.
type Column = u16;

/// The bit of input `i` (from 0). Why: reads better than shifts in the presets.
const fn bit(input_index: usize) -> Column {
    1 << input_index
}

/// Gives THRU: each output its own input. Why: a new module changes nothing (identity by default).
fn thru() -> [Column; MAXIMUM_CHANNELS] {
    let mut route = [0; MAXIMUM_CHANNELS];
    for (output_index, inputs) in route.iter_mut().enumerate() {
        *inputs = bit(output_index);
    }
    route
}

/// Gives the matrix of preset `p` (index of PRESETS); the channels it does not name stay 1:1.
///
/// Why: 5.1 film order is L C R Ls Rs LFE (Low-Frequency Effects), SMPTE order L R C LFE Ls Rs (ITU (International Telecommunication Union) / SMPTE); FILM>SMPTE takes a film-order
/// flow in and gives SMPTE order out, SMPTE>FILM the other way.
pub fn preset(index: usize) -> Option<[Column; MAXIMUM_CHANNELS]> {
    let mut route = thru();
    // out n takes in m: (n, m) from 1
    let mut take = |pairs: &[(usize, Column)]| {
        for &(output_number, inputs) in pairs {
            route[output_number - 1] = inputs;
        }
    };
    match index {
        0 => {}
        1 => take(&[(1, bit(1)), (2, bit(0))]),
        2 => take(&[(1, bit(0) | bit(1)), (2, bit(0) | bit(1))]),
        3 => take(&[(1, bit(0)), (2, bit(0))]),
        4 => take(&[(1, bit(1)), (2, bit(1))]),
        // FILM (L C R Ls Rs LFE) in → SMPTE (L R C LFE Ls Rs) out
        5 => take(&[(1, bit(0)), (2, bit(2)), (3, bit(1)), (4, bit(5)), (5, bit(3)), (6, bit(4))]),
        // SMPTE (L R C LFE Ls Rs) in → FILM (L C R Ls Rs LFE) out
        6 => take(&[(1, bit(0)), (2, bit(2)), (3, bit(1)), (4, bit(4)), (5, bit(5)), (6, bit(3))]),
        _ => return None,
    }
    Some(route)
}

/// A gain matrix, [output][input]. Why: the mix is the sum over the inputs of gain × input.
type Gains = [[f32; MAXIMUM_CHANNELS]; MAXIMUM_CHANNELS];

/// The M468S: the matrix, the law, IN, and the gains on their cross-fade.
pub struct Shuffler {
    insert: bool,
    route: [Column; MAXIMUM_CHANNELS],
    law_decibels: u8,
    /// The gains the fade starts from and goes to; the fade's length and the samples done.
    from: Gains,
    to: Gains,
    fade_length: usize,
    fade_position: usize,
    /// The channels and rate of the last block (0: none yet).
    channel_count: usize,
    rate: u32,
    /// The inputs of a block, copied: the outputs are written over them.
    scratch: Vec<f32>,
}

impl Default for Shuffler {
    fn default() -> Self {
        Shuffler::new()
    }
}

/// Reads a flag. Why: the keys are true / false.
fn flag(key: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{key} must be true or false"))
}

/// Reads an input or output number 1 … 16. Why: the matrix's rows and columns are counted from 1 on the face.
fn channel_number(key: &str, value: &Value) -> Result<usize, String> {
    let number = value.as_f64().ok_or_else(|| format!("{key} must be a number 1 … {MAXIMUM_CHANNELS}"))?;
    if number.fract() != 0.0 || !(1.0..=MAXIMUM_CHANNELS as f64).contains(&number) {
        return Err(format!("{key} {number} is outside 1 … {MAXIMUM_CHANNELS}"));
    }
    Ok(number as usize)
}

/// Reads a crosspoint "i,o" (or [i, o]). Why: the face's keys send their place as one word.
fn crosspoint(value: &Value) -> Result<(usize, usize), String> {
    let parts: Vec<Value> = match value {
        Value::String(text) => text.split(',').map(|part| part.trim().parse::<f64>().map(Value::from).unwrap_or(Value::Null)).collect(),
        Value::Array(array) => array.clone(),
        _ => vec![],
    };
    if parts.len() != 2 {
        return Err("xp must be \"input,output\"".into());
    }
    Ok((channel_number("xp input", &parts[0])?, channel_number("xp output", &parts[1])?))
}

impl Shuffler {
    /// THRU, −3 decibels law, IN. Why: Plugin-Core's ModuleDefinition makes each new rack module with it.
    pub fn new() -> Shuffler {
        let gains = Shuffler::gains_of(&thru(), 3, MAXIMUM_CHANNELS);
        Shuffler { insert: true, route: thru(), law_decibels: 3, from: gains, to: gains, fade_length: 0, fade_position: 0, channel_count: 0, rate: 0, scratch: Vec::new() }
    }

    /// Gives the gains of matrix `route` on a flow of `n` channels at law `law_db`.
    ///
    /// Why: an output's sum counts only the inputs the flow has (input 12 of a stereo flow adds nothing and takes no
    /// share of the law).
    fn gains_of(route: &[Column; MAXIMUM_CHANNELS], law_decibels: u8, channel_count: usize) -> Gains {
        let mut gains = [[0.0; MAXIMUM_CHANNELS]; MAXIMUM_CHANNELS];
        let have: Column = if channel_count >= MAXIMUM_CHANNELS { Column::MAX } else { (1 << channel_count) - 1 };
        for (output_index, row) in gains.iter_mut().enumerate() {
            let inputs = route[output_index] & have;
            let input_count = inputs.count_ones();
            if input_count == 0 {
                continue;
            }
            let each = match (input_count, law_decibels) {
                (1, _) => 1.0,
                (_, 6) => 1.0 / input_count as f32,
                _ => 1.0 / (input_count as f32).sqrt(),
            };
            for (input_index, gain) in row.iter_mut().enumerate() {
                if inputs & bit(input_index) != 0 {
                    *gain = each;
                }
            }
        }
        gains
    }

    /// Gives the gains as set now (OUT: THRU). Why: the fade goes to them.
    fn target(&self, channel_count: usize) -> Gains {
        if self.insert { Shuffler::gains_of(&self.route, self.law_decibels, channel_count) } else { Shuffler::gains_of(&thru(), 3, channel_count) }
    }

    /// Gives the gains `pos` samples into the fade. Why: a new change mid-fade starts from where the gains are.
    fn now(&self) -> Gains {
        if self.fade_position >= self.fade_length {
            return self.to;
        }
        let fraction = self.fade_position as f32 / self.fade_length as f32;
        let mut gains = self.from;
        for (output_index, row) in gains.iter_mut().enumerate() {
            for (input_index, gain) in row.iter_mut().enumerate() {
                *gain += (self.to[output_index][input_index] - *gain) * fraction;
            }
        }
        gains
    }

    /// Runs one block: each output the sum of its inputs at their gains, the gains on their cross-fade.
    ///
    /// Why: the Tap's rack worker and the browser's wasm call it for each block of a flow. Channels past 16 pass.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        let channel_count = channels.len().min(MAXIMUM_CHANNELS);
        let block_length = channels[0].len();
        let target = self.target(channel_count);
        if sample_rate != self.rate || channel_count != self.channel_count {
            // A new flow: the matrix as set at once (no fade from another flow's gains).
            self.rate = sample_rate;
            self.channel_count = channel_count;
            self.from = target;
            self.to = target;
            self.fade_length = 0;
            self.fade_position = 0;
        } else if target != self.to {
            // A change: a straight line from the gains now to the new ones, over this block.
            self.from = self.now();
            self.to = target;
            self.fade_length = block_length.max(MINIMUM_FADE);
            self.fade_position = 0;
        }
        let fading = self.fade_position < self.fade_length;
        // THRU and not fading: nothing to do (the output is the input, exactly).
        if !fading && (0..channel_count).all(|output_index| (0..channel_count).all(|input_index| self.to[output_index][input_index] == if output_index == input_index { 1.0 } else { 0.0 })) {
            return;
        }
        if self.scratch.len() < channel_count * block_length {
            self.scratch.resize(channel_count * block_length, 0.0);
        }
        for (input_index, channel) in channels.iter().enumerate().take(channel_count) {
            let length = channel.len().min(block_length);
            self.scratch[input_index * block_length..input_index * block_length + length].copy_from_slice(&channel[..length]);
        }
        for (output_index, channel) in channels.iter_mut().enumerate().take(channel_count) {
            let (from_gains, to_gains) = (self.from[output_index], self.to[output_index]);
            let length = channel.len().min(block_length);
            for (sample_index, output_sample) in channel[..length].iter_mut().enumerate() {
                let position = self.fade_position + sample_index + 1;
                let mut sum = 0.0;
                if fading && position < self.fade_length {
                    let fraction = position as f32 / self.fade_length as f32;
                    for input_index in 0..channel_count {
                        let gain = from_gains[input_index] + (to_gains[input_index] - from_gains[input_index]) * fraction;
                        if gain != 0.0 {
                            sum += gain * self.scratch[input_index * block_length + sample_index];
                        }
                    }
                } else {
                    for input_index in 0..channel_count {
                        if to_gains[input_index] != 0.0 {
                            sum += to_gains[input_index] * self.scratch[input_index * block_length + sample_index];
                        }
                    }
                }
                *output_sample = sum;
            }
        }
        if fading {
            self.fade_position = (self.fade_position + block_length).min(self.fade_length);
        }
    }

    /// Gives the preset the matrix is now, or −1. Why: the face lights that preset's key (lit = live).
    fn matched(&self) -> i64 {
        (0..PRESETS.len()).find(|&index| preset(index) == Some(self.route)).map_or(-1, |index| index as i64)
    }

    /// Gives the settings (JSON). Why: the Tap's API (Application Programming Interface), its racks.json and the face of the XTM (Ward-Beck XTM console) read them.
    pub fn settings(&self) -> Value {
        let route: Vec<Vec<usize>> = self.route.iter().map(|inputs| (0..MAXIMUM_CHANNELS).filter(|&input_index| inputs & bit(input_index) != 0).map(|input_index| input_index + 1).collect()).collect();
        json!({"insert": self.insert, "route": route, "law_db": self.law_decibels, "preset": self.matched(), "ch": self.channel_count})
    }

    /// Changes settings. Everything is checked first: a bad value changes nothing. `route` goes first, then
    /// `preset`, then `xp`, whatever the order of the keys.
    ///
    /// Why: a load sets the whole saved map at once (its `preset` agrees with its `route`); a key's toggle lands on
    /// the matrix as it is.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut route = self.route;
        let (mut insert, mut law) = (self.insert, self.law_decibels);
        if let Some(value) = changes.get("route") {
            let outputs = value.as_array().ok_or("route must be a list of 16 lists of inputs")?;
            if outputs.len() > MAXIMUM_CHANNELS {
                return Err(format!("route has {} outputs, at most {MAXIMUM_CHANNELS}", outputs.len()));
            }
            for (output_index, listed) in outputs.iter().enumerate() {
                let input_list = listed.as_array().ok_or_else(|| format!("route output {} must be a list of inputs", output_index + 1))?;
                route[output_index] = 0;
                for input in input_list {
                    route[output_index] |= bit(channel_number("route input", input)? - 1);
                }
            }
        }
        if let Some(value) = changes.get("preset") {
            let index = value.as_i64().ok_or("preset must be a number")?;
            if index >= 0 {
                route = preset(index as usize).ok_or_else(|| format!("preset {index} is outside 0 … {}", PRESETS.len() - 1))?;
            } else if index != -1 {
                return Err(format!("preset {index} is outside -1 … {}", PRESETS.len() - 1));
            }
        }
        if let Some(value) = changes.get("xp") {
            let (input_number, output_number) = crosspoint(value)?;
            route[output_number - 1] ^= bit(input_number - 1);
        }
        for (key, value) in changes {
            match key.as_str() {
                "route" | "preset" | "xp" => {}
                "insert" => insert = flag(key, value)?,
                "law_db" => {
                    law = match value.as_f64() {
                        Some(number) if number == 3.0 => 3,
                        Some(number) if number == 6.0 => 6,
                        _ => return Err("law_db must be 3 or 6".into()),
                    }
                }
                // read only: the flow's channels
                "ch" => {}
                _ => return Err(format!("M468S has no control '{key}'")),
            }
        }
        self.route = route;
        self.insert = insert;
        self.law_decibels = law;
        Ok(())
    }

    /// Gives the meters. Why: the face lights IN.
    pub fn meters(&self) -> Value {
        json!({"lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(shuffler: &mut Shuffler, value: Value) {
        shuffler.set(value.as_object().unwrap()).unwrap();
    }

    /// Runs `input` (one channel per list) through in blocks of `block_length`, as a host does; gives the output.
    fn run_in(shuffler: &mut Shuffler, input: &[Vec<f32>], block_length: usize) -> Vec<Vec<f32>> {
        let mut output = input.to_vec();
        let length = input[0].len();
        let mut start = 0;
        while start < length {
            let end = (start + block_length).min(length);
            let mut block: Vec<&mut [f32]> = output.iter_mut().map(|channel| &mut channel[start..end]).collect();
            shuffler.process(48000, &mut block);
            start = end;
        }
        output
    }
    fn run(shuffler: &mut Shuffler, input: &[Vec<f32>]) -> Vec<Vec<f32>> {
        run_in(shuffler, input, 64)
    }

    /// A noise-like test signal (fixed): no two samples alike, both signs.
    fn signal(length: usize, seed: u32) -> Vec<f32> {
        let mut state = seed;
        (0..length).map(|_| { state = state.wrapping_mul(1664525).wrapping_add(1013904223); (state >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0 }).collect()
    }
    fn flow(channel_count: usize, length: usize) -> Vec<Vec<f32>> {
        (0..channel_count).map(|channel| signal(length, channel as u32 + 1)).collect()
    }

    /// Runs one block first (the flow is met), sets `value`, runs `input` twice; gives the second run (the fade is over).
    fn settled(value: Value, input: &[Vec<f32>]) -> Vec<Vec<f32>> {
        let mut shuffler = Shuffler::new();
        run(&mut shuffler, input);
        set(&mut shuffler, value);
        run(&mut shuffler, input);
        run(&mut shuffler, input)
    }

    #[test]
    fn thru_is_the_input_sample_for_sample() {
        let input = flow(16, 512);
        let mut shuffler = Shuffler::new();
        assert_eq!(run(&mut shuffler, &input), input);
        assert_eq!(shuffler.settings()["preset"], json!(0));
        assert_eq!(settled(json!({"preset": 0}), &input), input);
    }

    #[test]
    fn every_preset_gives_its_known_answer() {
        let input = flow(6, 512);
        let (left, right) = (&input[0], &input[1]);
        // SWAP L/R
        let output = settled(json!({"preset": 1}), &input);
        assert_eq!((&output[0], &output[1], &output[2..]), (right, left, &input[2..]));
        // MONO: L+R on both, the −3 decibels law: (L + R) / √2
        let output = settled(json!({"preset": 2}), &input);
        let mono: Vec<f32> = left.iter().zip(right).map(|(left_sample, right_sample)| left_sample * 0.5f32.sqrt() + right_sample * 0.5f32.sqrt()).collect();
        assert_eq!((&output[0], &output[1], &output[2..]), (&mono, &mono, &input[2..]));
        // L>BOTH, R>BOTH
        let output = settled(json!({"preset": 3}), &input);
        assert_eq!((&output[0], &output[1], &output[2..]), (left, left, &input[2..]));
        let output = settled(json!({"preset": 4}), &input);
        assert_eq!((&output[0], &output[1], &output[2..]), (right, right, &input[2..]));
        // FILM (L C R Ls Rs LFE) → SMPTE (L R C LFE Ls Rs)
        let output = settled(json!({"preset": 5}), &input);
        assert_eq!(output, vec![input[0].clone(), input[2].clone(), input[1].clone(), input[5].clone(), input[3].clone(), input[4].clone()]);
        // SMPTE (L R C LFE Ls Rs) → FILM (L C R Ls Rs LFE)
        let output = settled(json!({"preset": 6}), &input);
        assert_eq!(output, vec![input[0].clone(), input[2].clone(), input[1].clone(), input[4].clone(), input[5].clone(), input[3].clone()]);
        // The two 5.1 reorders undo each other: FILM>SMPTE then SMPTE>FILM is the film flow again.
        let mut first = Shuffler::new();
        let mut second = Shuffler::new();
        set(&mut first, json!({"preset": 5}));
        set(&mut second, json!({"preset": 6}));
        let output = run(&mut second, &run(&mut first, &input));
        assert_eq!(output, input);
    }

    #[test]
    fn the_matched_preset_reads_back() {
        let mut shuffler = Shuffler::new();
        for preset_number in 0..PRESETS.len() as i64 {
            set(&mut shuffler, json!({"preset": preset_number}));
            assert_eq!(shuffler.settings()["preset"], json!(preset_number), "{}", PRESETS[preset_number as usize]);
        }
        set(&mut shuffler, json!({"preset": 0, "xp": "3,1"}));
        assert_eq!(shuffler.settings()["preset"], json!(-1));
    }

    #[test]
    fn one_input_to_many_outputs() {
        // Input 3 on outputs 1, 2, 3 and 4 (each alone): four copies of it, exactly.
        let input = flow(4, 512);
        let output = settled(json!({"route": [[3], [3], [3], [3]]}), &input);
        assert!(output.iter().all(|channel| channel == &input[2]));
    }

    #[test]
    fn two_inputs_sum_at_the_law() {
        let input = flow(3, 512);
        // −3 decibels: each 1/√2; −6 decibels: each 1/2; three inputs: 1/√3, 1/3.
        let output = settled(json!({"route": [[1, 2], [2], [3]]}), &input);
        let want: Vec<f32> = (0..512).map(|sample_index| input[0][sample_index] * 0.5f32.sqrt() + input[1][sample_index] * 0.5f32.sqrt()).collect();
        assert_eq!(output[0], want);
        let output = settled(json!({"route": [[1, 2], [2], [3]], "law_db": 6}), &input);
        let want: Vec<f32> = (0..512).map(|sample_index| input[0][sample_index] * 0.5 + input[1][sample_index] * 0.5).collect();
        assert_eq!(output[0], want);
        let output = settled(json!({"route": [[1, 2, 3], [2], [3]], "law_db": 6}), &input);
        let third = 1.0f32 / 3.0;
        let want: Vec<f32> = (0..512).map(|sample_index| input[0][sample_index] * third + input[1][sample_index] * third + input[2][sample_index] * third).collect();
        assert_eq!(output[0], want);
        // A correlated pair at −6 decibels: the level stays (L = R = x: out = x).
        let same = vec![input[0].clone(), input[0].clone()];
        let output = settled(json!({"preset": 2, "law_db": 6}), &same);
        assert_eq!(output[0], input[0]);
        // An input the flow does not have adds nothing and takes no share: stereo, out 1 = in 1 + in 12 → in 1.
        let output = settled(json!({"route": [[1, 12], [2]]}), &input[..2]);
        assert_eq!(output[0], input[0]);
    }

    #[test]
    fn an_output_with_no_input_is_silent() {
        let input = flow(4, 512);
        let output = settled(json!({"route": [[1], [], [3], []]}), &input);
        assert_eq!((&output[0], &output[2]), (&input[0], &input[2]));
        assert!(output[1].iter().chain(&output[3]).all(|&value| value == 0.0));
        // The crosspoint key: out 1's input 1 off → out 1 silent; on again → in 1.
        let mut shuffler = Shuffler::new();
        set(&mut shuffler, json!({"xp": "1,1"}));
        assert_eq!(shuffler.settings()["route"][0], json!([]));
        set(&mut shuffler, json!({"xp": [1, 1]}));
        assert_eq!(shuffler.settings()["route"][0], json!([1]));
    }

    #[test]
    fn a_change_cross_fades_over_one_block_without_a_click() {
        // DC: in 1 = +1, in 2 = −1. SWAP: out 1 goes +1 → −1 in a straight line over the next block (256), no step
        // bigger than the line's, then exactly −1.
        let input = vec![vec![1.0f32; 1024], vec![-1.0f32; 1024]];
        let mut shuffler = Shuffler::new();
        run_in(&mut shuffler, &input, 256);
        set(&mut shuffler, json!({"preset": 1}));
        let output = run_in(&mut shuffler, &input, 256);
        let step = 2.0 / 256.0;
        for (sample_index, pair) in output[0].windows(2).enumerate() {
            assert!((pair[0] - pair[1]).abs() <= step * 1.001, "step {} at {sample_index}", (pair[0] - pair[1]).abs());
        }
        assert!((output[0][127]).abs() < 0.01, "half way {}", output[0][127]);
        assert!(output[0][255..].iter().all(|&value| value == -1.0) && output[1][255..].iter().all(|&value| value == 1.0));
        // A tiny block still fades over MINIMUM_FADE samples, across blocks.
        let mut shuffler = Shuffler::new();
        run_in(&mut shuffler, &input, 4);
        set(&mut shuffler, json!({"preset": 1}));
        let output = run_in(&mut shuffler, &input, 4);
        let worst = output[0].windows(2).map(|pair| (pair[0] - pair[1]).abs()).fold(0.0, f32::max);
        assert!(worst <= 2.0 / MINIMUM_FADE as f32 * 1.001, "worst step {worst}");
        assert_eq!(output[0][MINIMUM_FADE - 1], -1.0);
        // Noise: a crosspoint off fades out over the block (no sample jumps from the signal to zero).
        let noise = flow(1, 512);
        let mut shuffler = Shuffler::new();
        run_in(&mut shuffler, &noise, 128);
        set(&mut shuffler, json!({"xp": "1,1"}));
        let output = run_in(&mut shuffler, &noise, 128);
        for sample_index in 0..128 {
            let gain = 1.0 - (sample_index + 1) as f32 / 128.0;
            assert!((output[0][sample_index] - gain * noise[0][sample_index]).abs() < 1e-6, "sample {sample_index}");
        }
        assert!(output[0][127..].iter().all(|&value| value == 0.0));
    }

    #[test]
    fn out_is_straight_through_and_fades_too() {
        let input = flow(2, 512);
        let output = settled(json!({"preset": 1, "insert": false}), &input);
        assert_eq!(output, input);
    }

    #[test]
    fn settings_round_trip_and_bad_values_change_nothing() {
        let mut first = Shuffler::new();
        set(&mut first, json!({"route": [[2], [1, 3], []], "law_db": 6, "insert": false}));
        let saved = first.settings();
        let mut second = Shuffler::new();
        second.set(saved.as_object().unwrap()).unwrap();
        assert_eq!(second.settings(), saved);
        let before = second.settings();
        assert!(second.set(json!({"law_db": 4}).as_object().unwrap()).is_err());
        assert!(second.set(json!({"preset": 7}).as_object().unwrap()).is_err());
        assert!(second.set(json!({"xp": "17,1"}).as_object().unwrap()).is_err());
        assert!(second.set(json!({"route": [[0]]}).as_object().unwrap()).is_err());
        assert!(second.set(json!({"preset": 1, "colour": 1}).as_object().unwrap()).is_err());
        assert_eq!(second.settings(), before);
    }

    #[test]
    fn channels_past_sixteen_pass() {
        let input = flow(18, 256);
        let output = settled(json!({"preset": 1}), &input);
        assert_eq!((&output[0], &output[1]), (&input[1], &input[0]));
        assert_eq!(&output[16..], &input[16..]);
    }
}
