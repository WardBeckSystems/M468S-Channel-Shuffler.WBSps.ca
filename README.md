# M468S-Channel-Shuffler.WBSps.ca

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M468S Channel Shuffler

```mermaid
flowchart LR
    M468S__input(["INPUT"])
    M468S__chain_on{{"CHAIN ON"}}
    M468S__pre_gain[/"PRE GAIN"\]
    M468S__drive_in["DRIVE IN"]
    M468S__in_switch{{"IN"}}
    M468S__presets[("PRESETS")]
    M468S__law[["SUM LAW"]]
    M468S__fade[["CROSS-FADE"]]
    M468S__matrix(("16 x 16 MATRIX"))
    M468S__drive_out["DRIVE OUT"]
    M468S__trim_out[/"OUTPUT TRIM"\]
    M468S__output(["OUTPUT"])
    M468S__input --> M468S__chain_on
    M468S__chain_on --> M468S__pre_gain
    M468S__pre_gain --> M468S__drive_in
    M468S__drive_in --> M468S__in_switch
    M468S__in_switch --> M468S__matrix
    M468S__presets -.-> M468S__fade
    M468S__law -.-> M468S__fade
    M468S__in_switch -.-> M468S__fade
    M468S__fade -.-> M468S__matrix
    M468S__matrix --> M468S__drive_out
    M468S__drive_out --> M468S__trim_out
    M468S__trim_out --> M468S__output
    M468S__chain_on --> M468S__output
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M468S Channel Shuffler** | EACH OUTPUT PICKS ITS INPUTS | [#shuffler](https://xtm.wbsps.ca/#shuffler) | new; from [M468](https://github.com/WardBeckSystems/MODULES.ROUTING.M468) | [wbs-m468s](https://github.com/WardBeckSystems/M468S-Channel-Shuffler.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M468S Channel Shuffler** is a module of the Ward-Beck XTM (FILTERS → SHUFFLER, adjacent to TRIM).

- One flow goes in, with 1 … 16 channels (as many as its source has). The same number of channels goes out.
- Each output takes the inputs that its column of a small crosspoint matrix picks.
- It is an insert on any flow in the Audio Tap.
- It is two modules wide. A bucket of ten holds five.
- Its number is in the M468 family (8 Way Relay Switcher, M468AN Routing Switcher).

New in 2026|59 (user, 2026-12-13, at the TRIM bucket: "we also need a channel shuffler. so N inputs can be shuffled 1:1 or 1 to some or
one to 2 or 1:1, so there needs to be a small matrix on the module for shuffling as well").

Use it to do these jobs in the Tap:

- Put the channels of a feed in the correct order.
- Swap left and right.
- Fold a stereo pair to mono.
- Send one microphone to the two sides.
- Change 5.1 between film order and SMPTE (Society of Motion Picture and Television Engineers) order.
- Silence a channel.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M468S Channel Shuffler

#### What it is for

The M468S puts the channels of a flow in another order. Use it to swap left and right, to make mono, or to change the order of a 5.1 programme.

#### How it works

The Audio Tap runs the M468S as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Shuffled at the end; the source flow does not change. The matrix has 16 inputs as rows and 16 outputs as columns. A lit crosspoint sends its input to its output. A change makes a short fade, so you hear no click.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Shuffled, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Matrix** | Each key connects an input with an output. The lamp in the key lights while they are connected. It turns red while the input has a signal above −60 dBFS. |
| 3 | **PRESET** | Seven keys set the whole matrix: THRU, SWAP L/R, MONO L+R, L>BOTH, R>BOTH, FILM>SMPTE and SMPTE>FILM. It starts at THRU, each output with its own input. |
| 4 | **SUM LAW** | Sets the level when two inputs go to one output: −3 dB or −6 dB each. It starts at −3 dB. −6 dB suits two channels with the same sound. |
| 5 | **IN lamp** | The red lamp lights while the module is in. |
| 6 | **SHUF** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to correct a feed with left and right exchanged

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push SHUF until the IN lamp lights.
3. Push SWAP L/R.
4. At an M470W, pick the .Shuffled flow at HEADPHONE and push LISTEN.

**Result:** Left and right are correct in the .Shuffled flow.

#### How to change the order of a 5.1 film track

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push FILM>SMPTE when the source has the order L C R Ls Rs LFE.
3. Play a voice, and look at the red lamps.

**Result:** The .Shuffled flow has the order L R C LFE Ls Rs. The voice is on output 3.

#### How to send one channel to two outputs

1. Push THRU.
2. Push the key at row 1 and column 2.
3. Push the key at row 2 and column 2 to remove the old input.

**Result:** Outputs 1 and 2 both have input 1.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| An output is silent. | Its column has no lit key. | Push the key at the row of the input that you want. |
| Mono is too loud on sound that is the same in both channels. | SUM LAW is at −3 dB. | Push −6 dB at SUM LAW. |
| Some numbers of the matrix are grey. | The flow has fewer channels than the matrix. | Use the rows and columns with dark numbers. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- SMPTE (Society of Motion Picture and Television Engineers) is the usual channel order in television. FILM is the order of film sound.
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M468S Channel Shuffler" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: SHUFFLER in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M468S for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#shuffler](https://xtm.wbsps.ca/#shuffler). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. PUSH a PRESET, such as SWAP L/R.
5. PUSH a matrix key: row in, column out.
6. WATCH the matrix lamps. Red means signal.
<!-- /made:use -->

The steps are in [module.json](module.json). Start with a PRESET, then change single crosspoints: a row is an input, a column
is an output. The key with SUM LAW chooses how loud two inputs on one output are. The new order is in the flow
`<source>.Shuffled`; pick that flow where you want it. With IN off the sound goes straight through.

## Controls

| Control | |
|---|---|
| matrix | 16 inputs down × 16 outputs across, the router's own crosspoint key and lamp: lit = that output takes that input, its lamp red while the input has signal. A click turns it on or off. Rows and columns past the flow's channels are dim |
| PRESET | THRU · SWAP L/R · MONO (L+R to both) · L>BOTH · R>BOTH · FILM>SMPTE · SMPTE>FILM: square lamp keys, lit while the matrix is that preset |
| SUM LAW | −3 dB (each of k inputs at 1/√k: the power stays) · −6 dB (1/k: a correlated pair keeps its level) |
| IN (the red key SHUF) | in / out (out: straight through) |

What it does with each output:

- one input: that input, sample for sample (1:1, swaps, reorders, one input to many outputs);
- no input: silence;
- two or more inputs: their sum at the SUM LAW (an input the flow does not have adds nothing and takes no share).

5.1 orders: film is L C R Ls Rs LFE, SMPTE is L R C LFE Ls Rs. FILM>SMPTE takes film order in and gives SMPTE order
out; SMPTE>FILM the other way; the two undo each other. The channels a preset does not name stay 1:1.

A change of the matrix, a preset, the law or IN never clicks: the gains cross-fade from the old matrix to the new one
in a straight line over one block (at least 32 samples), and end exact. Output flow `<source>.Shuffled`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M468S | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M468S | out | `wbs-rack-m468s`, named `<source>.Shuffled` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m468s/law_db` is `GetRacksM468sLawDb` and `SetRacksM468sLawDb`; by OSC, the address `/racks/m468s/law_db`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M468S.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M468S",
  "module": "M468S",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "route": [[1], "… 15 more"],
    "law_db": 3,
    "preset": 0,
    "ch": 6,
    "pre_gain_db": 0,
    "pre_drive": 0,
    "out_drive": 0,
    "…": "1 more key"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M468S","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M468S","settings":{"law_db":3}}'
curl -s localhost:8467/api/racks -d '{"id":"M468S","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m468s/on` | M468S · IN | bool | true, false | – | – | get, set |
| `racks/m468s/insert` | M468S · INSERT | bool | true, false | – | – | get, set |
| `racks/m468s/law_db` | M468S · SUM LAW (3 or 6) | number | 3 … 6 | dB | 3 | get, set |
| `racks/m468s/preset` | M468S · PRESET (0 THRU, 1 SWAP L/R, 2 MONO, 3 L>BOTH, 4 R>BOTH, 5 FILM>SMPTE, 6 SMPTE>FILM; -1 none) | number | −1 … 6 | – | 1 | get, set |
| `racks/m468s/ch` | M468S · CHANNELS (read only) | number | 0 … 16 | – | 1 | get, set |
| `racks/m468s/pre_gain_db` | M468S · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m468s/pre_drive` | M468S · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m468s/out_drive` | M468S · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m468s/out_db` | M468S · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-m468s`](https://github.com/WardBeckSystems/M468S-Channel-Shuffler.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const MAXIMUM_CHANNELS: usize = 16` | The most channels the matrix has. |
| `const MINIMUM_FADE: usize = 32` | The shortest cross-fade, samples. |
| `const PRESETS: [&str; 7] = ["THRU", "SWAP L/R", "MONO", "L>BOTH", "R>BOTH" …` | The presets, in the order of the face's keys. |
| `fn preset(index: usize) -> Option<[Column; MAXIMUM_CHANNELS]>` | Gives the matrix of preset `p` (index of PRESETS); the channels it does not name stay 1:1. |
| `struct Shuffler` | The M468S: the matrix, the law, IN, and the gains on their cross-fade. |
| `fn new() -> Shuffler` (`Shuffler`) | THRU, −3 decibels law, IN. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`Shuffler`) | Runs one block: each output the sum of its inputs at their gains, the gains on their cross-fade. |
| `fn settings(&self) -> Value` (`Shuffler`) | Gives the settings (JSON). |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`Shuffler`) | Changes settings. |
| `fn meters(&self) -> Value` (`Shuffler`) | Gives the meters. |

Insert id: `M468S`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `m468s(id)` | [web/M468S.ts](web/M468S.ts) | Makes an M468S face with id `id`. |
| `const SHUFFLER_FACES` | [web/index.ts](web/index.ts) | All the faces of the SHUFFLER bucket, in bucket order. |
| `class ShufflerView` | [web/index.ts](web/index.ts) | The SHUFFLER view. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `xp`, `preset`, `law_db`, `insert`.

`data-*` handles (the code looks for them): `data-msh-in`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-key`, `data-ir-kind`, `data-ir-mod`, `data-ir-val`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-m468s = { git = "https://github.com/WardBeckSystems/M468S-Channel-Shuffler.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Swaps left and right of a stereo block with the M468S Channel Shuffler.

use wbs_m468s::Shuffler;

fn main() {
    let mut shuffler = Shuffler::new();
    shuffler.set(serde_json::json!({"preset": 1}).as_object().unwrap()).unwrap(); // 1 = SWAP L/R
    let (mut left, mut right) = ([0.25_f32; 480], [0.5_f32; 480]);
    shuffler.process(48_000, &mut [&mut left, &mut right]);
    println!("left {}, right {}", left[0], right[0]);
    assert_eq!((left[0], right[0]), (0.5, 0.25));
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-m468s` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M468S` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Channel-Shuffler.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(shufflerStageElement, () => import('../Channel-Shuffler.WBSps.ca/web'), (loaded, element) => new loaded.ShufflerView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

The crate `wbs-m468s` needs only `serde_json`: no Tap, no XTM, no thread, no file. Make a `Shuffler`, give it settings with
`set` (a JSON map) and call `process` with each block, one slice for each channel. The output is written over the input.
There is no delay. A wrong setting gives an error text and changes nothing. Channels past 16 pass as they are.
[rust/examples/use_it.rs](rust/examples/use_it.rs) swaps left and right.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Channel-Shuffler.WBSps.ca
```
<!-- /made:test -->

## Files

| Path | |
|---|---|
| [rust/src/lib.rs](rust/src/lib.rs) | `wbs-m468s`: the DSP (`Shuffler`: process, settings, set, meters) and its known-answer tests |
| [rust/examples/use_it.rs](rust/examples/use_it.rs) | the smallest program that uses it |
| [web/M468S.ts](web/M468S.ts) | the face, as data for the XTM's `src/modules/insert-rack.ts` |
| [web/index.ts](web/index.ts) | the bucket of five (`SHUFFLER_FACES`, `ShufflerView`) |
| [web/shuffler.css](web/shuffler.css) | the matrix, scaled to the panel |

[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) `inserts` wraps the crate as the
insert `M468S` (the same DSP in the Tap's buckets and in the XTM's WebAssembly); the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) runs it (`apps/racks`, `/api/racks`),
where this repo is also mounted at `modules/Channel-Shuffler.WBSps.ca`.

## MIDI 2.0

The MIDI (Musical Instrument Digital Interface) 2.0 profile is a draft: [midi/README.md](midi/README.md) and
[midi/profile.json](midi/profile.json). `tools/midi2_profiles.py` of the WBSps.ca workspace generates the two files. Do not edit them by hand.
The profile lists the parameters of the full `racks` plugin of the Audio Tap. The parameters of this module start with `racks/m468s/`.

## Install

A module has no installer of its own. The DSP (Digital Signal Processing) is part of the Audio Tap. The face is part of the XTM.

1. Install the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) from its latest release:
   - Linux: unpack `ward-beck-audio-tap-linux.tar.gz`. Then run `bash install.sh`.
   - macOS 14.2 or later (developer preview): unzip `ward-beck-audio-tap-macos.zip`. Then run `bash install.sh`.
   - Windows (developer preview): unzip `ward-beck-audio-tap-dos.zip`. Then start `WARD-BECK-TAP.bat`.
2. Open https://xtm.wbsps.ca. Allow the browser to reach devices on your network, if it asks.

A release holds a change to this module only if it was built after that change.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
