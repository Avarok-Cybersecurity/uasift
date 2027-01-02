'use strict';
// ua-parser-js/device-detection (spec 09 §3).

const env = require('./env.js');
const detect = require('./detect.js');

function getDeviceVendor(model) {
  if (typeof model !== 'string' || model === '') return undefined;
  return detect.deviceVendor(model);
}

function isAppleSilicon(resultOrUA) {
  const macos = typeof resultOrUA === 'string'
    ? detect.isMacOS(resultOrUA)
    : resultOrUA.os.is('macos');
  if (!macos) return false;
  const renderer = env.webglRenderer();
  const text = typeof renderer === 'string' || renderer instanceof String ? String(renderer) : undefined;
  return text === undefined ? false : detect.appleRenderer(text);
}

module.exports = { getDeviceVendor, isAppleSilicon };
