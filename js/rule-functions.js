'use strict';
// The small functions the generated rules name (spec 03 to 06).

/** Names by substring: the first entry with a needle inside the lower-cased text, else
 * `fallback`, else the text itself. */
function lookup(entries, fallback) {
  return (text) => {
    const low = text.toLowerCase();
    for (const [name, needles] of entries) {
      for (const needle of needles) if (low.includes(needle)) return name;
    }
    return fallback === undefined ? text : fallback;
  };
}

const lower = (text) => (text === undefined ? undefined : text.toLowerCase());
const trim = (text) => (text === undefined ? undefined : text.trimStart());

const WINDOWS = {
  '5.0': '2000', 5.01: '2000', 5.1: 'XP', 5.2: 'XP', '6.0': 'Vista', 6.1: '7', 6.2: '8',
  6.3: '8.1', 6.4: '10', 10: '10', '10.0': '10', '4.0': 'NT 4.0', 3.51: 'NT 3.51', '4.90': 'ME',
};

/** The release name of a Windows NT version; any other text is kept, without a leading NT. */
function windowsVersion(text) {
  if (text === undefined) return undefined;
  if (text === ')' || text === ';') return 'NT';
  const rest = text.replace(/^nt ?/i, '');
  return Object.hasOwn(WINDOWS, rest) ? WINDOWS[rest] : rest || undefined;
}

const WEBOS = {
  537.41: '1', 538.2: '2', 38: '3', 53: '4', 68: '5', 79: '6', 87: '22', 94: '23', 108: '24',
  120: '25',
};

/** The webOS release that shipped a browser engine version. */
function webosVersion(text) {
  if (text === undefined) return undefined;
  return Object.hasOwn(WEBOS, text) ? WEBOS[text] : 'TV';
}

/** The part of an HbbTV vendor field after its last slash that a word character follows. */
function hbbtvVendor(text) {
  return text === undefined ? undefined : text.trimStart().replace(/^.*\/(?=\w)/s, '');
}

const whatsAppOs = (text) => (text === 'A' ? 'Android' : 'iOS');

module.exports = { lookup, lower, trim, windowsVersion, webosVersion, hbbtvVendor, whatsAppOs };
