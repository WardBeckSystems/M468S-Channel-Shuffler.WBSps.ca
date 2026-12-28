# Block diagrams: Channel-Shuffler.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M468S Channel Shuffler

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/m468s/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/m468s/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/m468s/pre_drive` |
| IN | switch | IN out: the matrix fades to 1:1 | `racks/m468s/insert` |
| PRESETS | store | THRU, SWAP L/R, MONO, L>BOTH, R>BOTH, FILM>SMPTE, SMPTE>FILM; -1 = custom matrix | `racks/m468s/preset` |
| SUM LAW | control | Output fed by n inputs: each at 1/sqrt(n) (3 dB) or 1/n (6 dB) | `racks/m468s/law_db` |
| CROSS-FADE | control | Linear fade from old to new gains over one block (32 samples at least) | – |
| 16 x 16 MATRIX | mixer | Each output is the sum of its inputs; channels past 16 pass | `racks/m468s/ch` |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/m468s/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/m468s/out_db` |
| OUTPUT | output | The flow after the insert | – |
