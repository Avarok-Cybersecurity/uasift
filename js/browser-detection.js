'use strict';
// ua-parser-js/browser-detection (spec 09 §3, §5).

const detect = require('./detect.js');
const env = require('./env.js');

const EU_TIME_ZONES = new Set(['America/Cayenne', 'America/Guadeloupe', 'America/Marigot',
  'America/Martinique', 'Asia/Famagusta', 'Asia/Nicosia', 'Atlantic/Azores', 'Atlantic/Canary',
  'Atlantic/Madeira', 'Europe/Amsterdam', 'Europe/Athens', 'Europe/Berlin', 'Europe/Bratislava',
  'Europe/Brussels', 'Europe/Bucharest', 'Europe/Budapest', 'Europe/Copenhagen', 'Europe/Dublin',
  'Europe/Helsinki', 'Europe/Lisbon', 'Europe/Ljubljana', 'Europe/Luxembourg', 'Europe/Madrid',
  'Europe/Malta', 'Europe/Mariehamn', 'Europe/Paris', 'Europe/Prague', 'Europe/Riga',
  'Europe/Rome', 'Europe/Sofia', 'Europe/Stockholm', 'Europe/Tallinn', 'Europe/Vienna',
  'Europe/Vilnius', 'Europe/Warsaw', 'Europe/Zagreb', 'Indian/Mayotte', 'Indian/Reunion']);

function isChromeFamily(resultOrUA) {
  return typeof resultOrUA === 'string'
    ? detect.isChromeFamily(resultOrUA)
    : resultOrUA.engine.is('blink');
}

function isElectron() {
  return env.hasElectronVersion();
}

/** false without a window; undefined when the window has no `Intl` (2.0.11 does the same). */
function isFromEU() {
  if (!env.hasWindow()) return false;
  const zone = env.windowTimeZone();
  return zone === undefined ? undefined : EU_TIME_ZONES.has(zone);
}

/** false without a window; else the first truthy standalone signal, as given (spec 09 §5). */
function isStandalonePWA() {
  return env.hasWindow() ? env.standaloneSignal() : false;
}

module.exports = { isChromeFamily, isElectron, isFromEU, isStandalonePWA };
