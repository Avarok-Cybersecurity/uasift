import type { ResultOrUA } from './types.js';

export declare function getDeviceVendor(model: string): string | undefined;
/** A one-element match of the WebGL renderer, `null`, or `false` without WebGL (spec 09 §3). */
export declare function isAppleSilicon(resultOrUA: ResultOrUA): RegExpMatchArray | null | false;
