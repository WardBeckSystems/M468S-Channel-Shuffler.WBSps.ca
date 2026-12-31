/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M468S Channel Shuffler (user, 2026-12-13: "we also need a channel shuffler. so N inputs can be
 * shuffled 1:1 or 1 to some or one to 2 or 1:1, so there needs to be a small matrix on the module for shuffling as
 * well"); the DSP (Digital Signal Processing) in this repository's rust/ (wbs-m468s), run by the Audio Tap. Two modules wide: 16 × 16 keys need it.
 *
 *   the matrix   inputs down (rows), outputs across (columns): the router's own crosspoint key and lamp (WebRouter
 *                .wr-matrix-btn), lit = that output takes that input; its lamp red while the input has signal (if it
 *                glows it goes). A click turns the crosspoint on or off. Rows and columns past the flow's channels
 *                are dim. Two inputs on one output sum at the SUM LAW.
 *   PRESET       THRU, SWAP L/R, MONO (L+R to both), L>BOTH, R>BOTH, FILM>SMPTE (Society of Motion Picture and Television Engineers), SMPTE>FILM: square lamp keys, lit
 *                while the matrix is that preset
 *   SUM LAW      -3 decibels (1/√k, the power stays) · -6 decibels (1/k, a correlated pair's level stays)
 *   IN           the red key: in / out (out: straight through)
 *
 * Every change cross-fades over one block (no click). Why a separate file: each module face has its own file. Used
 * by: index.ts.
 */

import type { InsertFace, Panel, PanelItem, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { racks } from '../../src/audio/engine/racks';

/** The width of the panel (two modules), its centre line. Why: 16 × 16 keys need two units (the user's "2 or 3"). */
const PANEL_WIDTH = 2 * 55.49, CENTRE = PANEL_WIDTH / 2;
/** The size of the matrix. Why: it must agree with MAXIMUM_CHANNELS in rust/src/lib.rs. */
const MATRIX_SIZE = 16;
/** A level that counts as signal on a crosspoint's lamp, dBFS. Why: the router's crosspoints light from −60. */
const SIGNAL_DECIBELS = -60;

/** The preset keys: value (the DSP's index), legend lines, what it does. Why: the user's presets (2026-12-13). */
const PRESETS: [number, string[], string][] = [
  [0, ['THRU'], 'THRU: each output its own input (1:1)'],
  [1, ['SWAP', 'L/R'], 'SWAP L/R: output 1 takes input 2, output 2 input 1'],
  [2, ['MONO', 'L+R'], 'MONO: L+R on both outputs 1 and 2, at the SUM LAW'],
  [3, ['L>', 'BOTH'], 'L>BOTH: input 1 on outputs 1 and 2'],
  [4, ['R>', 'BOTH'], 'R>BOTH: input 2 on outputs 1 and 2'],
  [5, ['FILM>', 'SMPTE'], 'FILM>SMPTE: 5.1 in film order (L C R Ls Rs LFE) out in SMPTE order (L R C LFE Ls Rs)'],
  [6, ['SMPTE>', 'FILM'], 'SMPTE>FILM: 5.1 in SMPTE order (L R C LFE Ls Rs) out in film order (L C R Ls Rs LFE)'],
];
/** The pitch of the preset keys, millimetres. Why: seven keys across the two units. */
const PITCH = 15.3;

/** The M468S panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'grid', at: [CENTRE, 141], width: 104 },
    ...PRESETS.map(([value, legend, label], keyIndex): PanelItem => (
      { kind: 'push', key: 'preset', label, at: [CENTRE - 3 * PITCH + keyIndex * PITCH, 77], width: 13.4, diameter: 10, colour: 'white', value: value, square: true, legend })),
    { kind: 'text', at: [CENTRE, 67.5], text: 'PRESET' },
    { kind: 'push', key: 'law_db', label: 'SUM LAW -3 dB: two inputs on one output each at 1/√2 (the power stays)', at: [16, 52], width: 13.4, diameter: 9, colour: 'white', value: 3, square: true, legend: ['-3 dB'] },
    { kind: 'push', key: 'law_db', label: 'SUM LAW -6 dB: two inputs on one output each at 1/2 (a correlated pair keeps its level)', at: [31.3, 52], width: 13.4, diameter: 9, colour: 'white', value: 6, square: true, legend: ['-6 dB'] },
    { kind: 'text', at: [23.65, 43], text: 'SUM LAW' },
    { kind: 'led', label: 'IN', at: [CENTRE + 30, 58], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [CENTRE + 30, 58], to: [CENTRE + 30, 46] },
    { kind: 'push', key: 'insert', label: 'IN (lit: shuffled)', at: [CENTRE + 30, 46], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('SHUF', [CENTRE + 30, 46]),
  ],
};

/** Gives the inputs of each output, from the settings. Why: `route` is 16 lists of inputs (from 1). */
const routeOf = (settings: Record<string, Setting>): number[][] => {
  const route = settings.route as unknown;
  return Array.from({ length: MATRIX_SIZE }, (_, outputIndex) => (Array.isArray(route) && Array.isArray(route[outputIndex]) ? (route[outputIndex] as number[]) : [outputIndex + 1]));
};

/** Draws the matrix: silk numbers and 16 × 16 crosspoint keys. Why: the html part of the panel. */
function gridHtml(id: string, settings: Record<string, Setting>): string {
  const route = routeOf(settings);
  const channelCount = Math.max(0, Math.min(MATRIX_SIZE, Math.round(+(settings.ch ?? 0))));
  const off = (keyNumber: number) => channelCount > 0 && keyNumber > channelCount; // past the flow's channels
  const silk = (number: number, axis: string) => `<span class="msh-silk${off(number) ? ' msh-off' : ''}" aria-hidden="true">${number}</span>${axis}`;
  const head = `<span class="msh-corner" aria-hidden="true">IN\\OUT</span>${Array.from({ length: MATRIX_SIZE }, (_, outputIndex) => silk(outputIndex + 1, '')).join('')}`;
  const rows = Array.from({ length: MATRIX_SIZE }, (_, inputIndex) => silk(inputIndex + 1, '') + Array.from({ length: MATRIX_SIZE }, (_, outputIndex) => {
    const on = route[outputIndex]!.includes(inputIndex + 1);
    const unavailable = off(inputIndex + 1) || off(outputIndex + 1);
    const what = `IN ${inputIndex + 1} > OUT ${outputIndex + 1}`;
    return `<button type="button" class="wr-matrix-btn msh-xp${on ? ' connected' : ''}${unavailable ? ' wr-na' : ''}" data-ir-mod="${id}" data-ir-key="xp" data-ir-kind="choice" data-ir-val="${inputIndex + 1},${outputIndex + 1}" data-msh-in="${inputIndex + 1}" aria-pressed="${on}" aria-label="${what}" title="${what}: ${on ? 'on (click: off)' : 'off (click: on)'}"><span class="wr-matrix-led"></span></button>`;
  }).join('')).join('');
  return `<div class="msh-grid" role="grid" aria-label="crosspoints: inputs down, outputs across">${head}${rows}</div>`;
}

/** Makes an M468S face with id `id`. Why: index.ts puts five in the rack (ten units). */
export function m468s(id: string): InsertFace {
  return {
    id, label: 'CHANNEL SHUFFLER', groups: [], panel: PANEL, units: 2,
    html: (settings: Record<string, Setting>) => ({ grid: gridHtml(id, settings) }),
    // Each frame the meters change: the lamp of a lit crosspoint goes red while its input has signal.
    draw: (moduleElement) => {
      const levels = racks.live(id)?.in_dbfs ?? [];
      moduleElement.querySelectorAll<HTMLElement>('.msh-xp.connected').forEach((button) => {
        const signal = (levels[+button.dataset.mshIn! - 1] ?? -120) > SIGNAL_DECIBELS;
        if (button.classList.contains('wr-signal') !== signal) button.classList.toggle('wr-signal', signal);
      });
    },
  };
}
