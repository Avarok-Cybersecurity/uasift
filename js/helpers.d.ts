import type { ResultOrUA } from './types.js';

/** @deprecated Import from `ua-parser-js/device-detection`. */
export declare function getDeviceVendor(model: string): string | undefined;
/** @deprecated Import from `ua-parser-js/device-detection`. */
export declare function isAppleSilicon(resultOrUA: ResultOrUA): RegExpMatchArray | null | false;
export declare function isAIBot(resultOrUA: ResultOrUA): boolean;
/** @deprecated Import from `ua-parser-js/bot-detection`. */
export declare function isBot(resultOrUA: ResultOrUA): boolean;
/** @deprecated Import from `ua-parser-js/browser-detection`. */
export declare function isChromeFamily(resultOrUA: ResultOrUA): boolean;
/** @deprecated Import from `ua-parser-js/browser-detection`. */
export declare function isElectron(): boolean;
/** @deprecated Import from `ua-parser-js/browser-detection`. */
export declare function isFromEU(): boolean;
export declare function isFrozenUA(ua: string): boolean;
/** @deprecated Import from `ua-parser-js/browser-detection`. */
export declare function isStandalonePWA(): boolean;
export declare function getOutlookEdition(name?: string, version?: string): string | undefined;
