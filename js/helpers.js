'use strict';
// ua-parser-js/helpers (spec 09 §1, §3, §4). The functions it shares with the detection subpaths
// are the same function objects.

const bots = require('./bot-detection.js');
const browsers = require('./browser-detection.js');
const devices = require('./device-detection.js');
const detect = require('./detect.js');

/** The AI-crawler test under its helpers name; it leaves AI assistants out (spec 09 §2). */
function isAIBot(resultOrUA) {
  return bots.isAICrawler(resultOrUA);
}

function isFrozenUA(ua) {
  return typeof ua === 'string' && detect.isFrozenUA(ua);
}

function getOutlookEdition(name, version) {
  if (!name) return name;
  const text = String(name);
  const edition = detect.outlook(text, version ? String(version) : undefined);
  return edition === text ? name : edition;
}

module.exports = {
  getDeviceVendor: devices.getDeviceVendor,
  isAppleSilicon: devices.isAppleSilicon,
  isAIBot,
  isBot: bots.isBot,
  isChromeFamily: browsers.isChromeFamily,
  isElectron: browsers.isElectron,
  isFromEU: browsers.isFromEU,
  isFrozenUA,
  isStandalonePWA: browsers.isStandalonePWA,
  getOutlookEdition,
};
