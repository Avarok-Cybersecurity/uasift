// ua-parser-js (ESM): the single named export `UAParser`, without the CommonJS self-reference.
import parser from './parser.js';

export const UAParser = parser.makeUAParser(false);
