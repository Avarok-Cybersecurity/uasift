'use strict';
// withFeatureCheck() (spec 09 §6): refinements from the page's navigator, applied only when
// window.navigator.userAgent is exactly the UA the result was parsed from.

const env = require('./env.js');

function browserCheck(browser, nav) {
  if (nav.brave && typeof nav.brave.isBrave === 'function') browser.name = 'Brave';
}

function deviceCheck(device, nav) {
  if (device.model === 'Macintosh' && typeof nav.standalone !== 'undefined' &&
    nav.maxTouchPoints > 2) {
    device.model = 'iPad';
    device.type = 'tablet';
  }
  const uaData = env.userAgentData();
  if (device.type === undefined && uaData && uaData.mobile) device.type = 'mobile';
}

function osCheck(os) {
  const uaData = env.userAgentData();
  if (os.name === undefined && uaData && typeof uaData.platform === 'string' && uaData.platform) {
    os.name = uaData.platform;
  }
}

/** withFeatureCheck() on `obj` (a result or a component of `kind`) parsed under `ctx`. */
function apply(obj, kind, ctx) {
  const nav = env.windowNavigator();
  if (!nav || nav.userAgent === undefined || ctx === undefined || nav.userAgent !== ctx.ua) {
    return obj;
  }
  switch (kind) {
    case 'result':
      browserCheck(obj.browser, nav);
      deviceCheck(obj.device, nav);
      osCheck(obj.os);
      break;
    case 'browser': browserCheck(obj, nav); break;
    case 'device': deviceCheck(obj, nav); break;
    case 'os': osCheck(obj); break;
    default: break;
  }
  return obj;
}

module.exports = { apply };
