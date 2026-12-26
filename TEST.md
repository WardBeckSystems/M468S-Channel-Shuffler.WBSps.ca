# Test: M468S Channel Shuffler

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP, in the Audio Tap's workspace (where this repo is `modules/Channel-Shuffler.WBSps.ca`): `cargo test -p wbs-m468s`.
Known answers:

- **thru_is_the_input_sample_for_sample**: 16 channels through THRU are the input, every sample.
- **every_preset_gives_its_known_answer**: SWAP L/R, MONO ((L+R)/√2 on both), L>BOTH, R>BOTH, FILM>SMPTE,
  SMPTE>FILM each give their channels exactly; FILM>SMPTE then SMPTE>FILM is the film flow again.
- **one_input_to_many_outputs**: input 3 on four outputs: four exact copies.
- **two_inputs_sum_at_the_law**: −3 dB: 1/√2 each; −6 dB: 1/2 each; three inputs 1/3 each; a correlated pair at −6 dB
  keeps its level; an input the flow does not have adds nothing.
- **an_output_with_no_input_is_silent**: outputs with no input are 0.0; the crosspoint key turns one off and on.
- **a_change_cross_fades_over_one_block_without_a_click**: SWAP on DC +1 / −1: a straight line over the next block
  (256 samples), no step larger than the line's, then exactly −1; blocks of 4 samples still fade over 32; a crosspoint
  off on noise fades the signal out sample by sample, then 0.
- **the_matched_preset_reads_back**, **out_is_straight_through_and_fades_too**,
  **settings_round_trip_and_bad_values_change_nothing**, **channels_past_sixteen_pass**.

The insert wrapper: `cargo test -p wbs-inserts` in Ward-Beck-Plugin-Core (golden M468S.json: SWAP L/R).

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Channel-Shuffler.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on FILTERS →
SHUFFLER (five modules, M468S shown, nothing spilling out of a module), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM, FILTERS → SHUFFLER.

1. On an M468S pick a stereo flow on the RECEIVER. THRU is lit; the crosspoints 1>1 and 2>2 are lit, their lamps red
   while the flow has signal; rows and columns 3 … 16 are dim.
2. Press SWAP L/R: left comes out on the right and right on the left, no click; SWAP L/R lit.
3. Press MONO: both outputs carry L+R; switch SUM LAW between −3 dB and −6 dB: a mono tone on both inputs is 3 dB
   louder at −3 dB than at −6 dB.
4. Click crosspoint 1>1 off: output 1 goes silent, no click; no preset lit.
5. Pick a 5.1 flow in film order, press FILM>SMPTE: the centre comes out on output 3 and the LFE on 4.
6. IN off: straight through.

Last test by hand: not recorded.
