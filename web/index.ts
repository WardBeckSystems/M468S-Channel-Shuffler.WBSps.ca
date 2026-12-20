/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The SHUFFLER rack (PROCESSING → SHUFFLER, beside TRIM): five M468S Channel Shufflers, each an insert on any flow
 * (user, 2026-12-13: "we also need a channel shuffler"). The DSP (Digital Signal Processing) is this repository's rust/ (wbs-m468s), wrapped as the
 * insert "M468S" in Ward-Beck-Plugin-Core/inserts and run by the Audio Tap (/api/racks); its output flow is
 * `<source>.Shuffled`.
 *
 * Why five: each is two modules wide, and a rack is ten modules wide (racks of ten).
 *
 * Used by: src/app.ts (ShufflerView), src/views/data-stream-view.ts (SHUFFLER_FACES).
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { m468s } from './M468S';

/** Gives the id of copy `n` of the M468S (M468S, M468S.2 …). Why: the rack's ids are the model, then .2, .3 … */
const at = (copyNumber: number) => (copyNumber === 1 ? 'M468S' : `M468S.${copyNumber}`);
/** All the faces of the SHUFFLER rack, in rack order. */
export const SHUFFLER_FACES: InsertFace[] = [1, 2, 3, 4, 5].map((copyNumber) => m468s(at(copyNumber)));

/** The SHUFFLER view. Why: src/app.ts builds each footer view through one class with `build()`. */
export class ShufflerView {
  constructor(private element: HTMLElement) {}
  build(): this {
    new InsertRack(this.element, SHUFFLER_FACES, 'SHF').build();
    return this;
  }
}
