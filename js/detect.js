'use strict';
// The pure detection functions (spec 09): string in, answer out.

const engine = require('./engine.js');
const { AI_CRAWLERS, AI_ASSISTANTS } = require('./rules.js');
const { normalise } = require('./normalise.js');

const NAME = 0;
const TYPE = 3;
const VENDOR = 4;
const BOTS = 0;
const CRAWLERS = 2;
const FETCHERS = 5;
const BOT_TYPES = new Set(['cli', 'crawler', 'fetcher', 'library']);

const isBotType = (type) => BOT_TYPES.has(type.toLowerCase());
const isAICrawlerName = (name) => AI_CRAWLERS.has(name.toLowerCase());
const isAIAssistantName = (name) => AI_ASSISTANTS.has(name.toLowerCase());

/** One browser value of `ua` parsed with one extension in front of the built-in rules. */
function browserValue(ua, ext, key) {
  const str = normalise(ua);
  if (str === '') return undefined;
  const found = engine.extension(str, 'browser', ext) || engine.builtin(str, 'browser');
  return found === undefined ? undefined : found[key];
}

function holds(value, test) {
  return value !== undefined && test(value);
}

const isBot = (ua) => holds(browserValue(ua, BOTS, TYPE), isBotType);
const isAICrawler = (ua) => holds(browserValue(ua, CRAWLERS, NAME), isAICrawlerName);
const isAIAssistant = (ua) => holds(browserValue(ua, FETCHERS, NAME), isAIAssistantName);

function builtinName(ua, comp) {
  const found = engine.builtin(normalise(ua), comp);
  return found === undefined ? undefined : found[NAME];
}

const isChromeFamily = (ua) => builtinName(ua, 'engine') === 'Blink';
const isMacOS = (ua) => holds(builtinName(ua, 'os'), (os) => /^mac ?os$/i.test(os));

function deviceVendor(model) {
  const found = engine.builtin(`droid 9; ${model}) chrome/`, 'device');
  const vendor = found === undefined ? undefined : found[VENDOR];
  return vendor === 'Generic' ? undefined : vendor;
}

const FROZEN = new RegExp('^Mozilla/5\\.0 \\((?:Windows NT 10\\.0; Win64; x64|' +
  'Macintosh; Intel Mac OS X 10_15_7|X11; Linux x86_64|X11; CrOS x86_64 14541\\.0\\.0|Fuchsia|' +
  'Linux; Android 10; K)\\) AppleWebKit/537\\.36 \\(KHTML, like Gecko\\) ' +
  'Chrome/\\d+\\.0\\.0\\.0 (?:Mobile )?Safari/537\\.36');
const isFrozenUA = (ua) => FROZEN.test(ua);

const appleRenderer = (renderer) => renderer.match(/apple m\d/i);

const OUTLOOK = { 15: 'Outlook 2013', 14: 'Outlook 2010', 12: 'Outlook 2007' };

/** getOutlookEdition for a non-empty name; the name itself when nothing applies. */
function outlook(name, version) {
  const low = name.toLowerCase();
  if (!version) return name;
  const parts = version.split('.');
  if (low === 'macoutlook') {
    return parseInt(parts[0]) >= 16 ? 'Outlook for Mac (Modern)' : 'Outlook for Mac (Legacy)';
  }
  if (low !== 'outlook' && low !== 'microsoft outlook') return name;
  const major = Number(parts[0]);
  if (major === 16) {
    return Number(parts[2]) >= 10000 ? 'Outlook 365 / 2019+ (Modern)'
      : 'Outlook 2016 (MSI / Volume License)';
  }
  if (Object.hasOwn(OUTLOOK, major)) return OUTLOOK[major];
  return major < 12 ? 'Outlook (Legacy)' : name;
}

module.exports = {
  isBotType, isAICrawlerName, isAIAssistantName, isBot, isAICrawler, isAIAssistant,
  isChromeFamily, isMacOS, isFrozenUA, deviceVendor, appleRenderer, outlook,
};
