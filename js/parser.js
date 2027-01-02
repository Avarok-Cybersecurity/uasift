'use strict';
// The UAParser function and class (spec 01 §2, §3, §5, §8): argument discrimination, UA
// resolution and normalisation, the instance methods and the statics.

const env = require('./env.js');
const { readHeaders } = require('./headers.js');
const { isExt, extend, NO_EXTENSIONS } = require('./regexmap.js');
const { normalise } = require('./normalise.js');
const parse = require('./parse.js');

const NO_HEADERS = Object.freeze({ raw: undefined, record: Object.freeze({}) });

function headerSet(headers) {
  if (headers === undefined) return NO_HEADERS;
  return { raw: headers, record: readHeaders(headers) };
}

function resolveUA(ua, hdr) {
  if (typeof ua === 'string') return normalise(ua);
  const fromHeader = hdr.record['user-agent'];
  if (fromHeader !== undefined) return normalise(fromHeader);
  const nav = env.windowNavigator();
  if (nav) return normalise(nav.userAgent === undefined ? '' : nav.userAgent);
  return '';
}

/** Splits `(a1, a2, a3)` into UA, extensions and headers by the table in spec 01 §3. */
function context(a1, a2, a3) {
  let ua;
  let exts;
  let headers;
  if (typeof a1 === 'string') {
    ua = a1;
    if (isExt(a2)) {
      exts = a2;
      headers = a3;
    }
  } else if (typeof a1 === 'object' && isExt(a1)) {
    exts = a1;
    headers = typeof a2 === 'object' ? a2 : a3;
  } else if (typeof a1 === 'object') {
    headers = a1;
  } else {
    if (isExt(a2)) exts = a2;
    headers = a3;
  }
  const state = exts === undefined ? NO_EXTENSIONS : extend(NO_EXTENSIONS, exts);
  const hdr = headerSet(headers);
  return { ua: resolveUA(ua, hdr), hdr, state };
}

function defineStatics(UAParser) {
  UAParser.VERSION = '2.0.11';
  UAParser.BROWSER = { NAME: 'name', VERSION: 'version', MAJOR: 'major', TYPE: 'type' };
  UAParser.CPU = { ARCHITECTURE: 'architecture' };
  UAParser.DEVICE = {
    MODEL: 'model',
    VENDOR: 'vendor',
    TYPE: 'type',
    CONSOLE: 'console',
    MOBILE: 'mobile',
    SMARTTV: 'smarttv',
    TABLET: 'tablet',
    WEARABLE: 'wearable',
    EMBEDDED: 'embedded',
  };
  UAParser.OS = { NAME: 'name', VERSION: 'version' };
  UAParser.ENGINE = UAParser.OS;
}

/** A UAParser function. The CommonJS entry carries the `UAParser` self-reference, the ESM entry
 * does not (spec 01 §1), so each entry builds its own. */
function makeUAParser(selfReference) {
  function UAParser(ua, extensions, headers) {
    let ctx = context(ua, extensions, headers);
    if (!new.target) return parse.result(ctx);
    this.getBrowser = function getBrowser() { return parse.component(ctx, 'browser'); };
    this.getCPU = function getCPU() { return parse.component(ctx, 'cpu'); };
    this.getDevice = function getDevice() { return parse.component(ctx, 'device'); };
    this.getEngine = function getEngine() { return parse.component(ctx, 'engine'); };
    this.getOS = function getOS() { return parse.component(ctx, 'os'); };
    this.getResult = function getResult() { return parse.result(ctx); };
    this.getUA = function getUA() { return ctx.ua; };
    this.setUA = function setUA(next) {
      if (typeof next === 'string') ctx = { ua: normalise(next), hdr: ctx.hdr, state: ctx.state };
      return this;
    };
    this.useExtension = function useExtension(ext) {
      const state = extend(ctx.state, ext);
      if (state !== ctx.state) ctx = { ua: ctx.ua, hdr: ctx.hdr, state };
      return this;
    };
  }
  defineStatics(UAParser);
  if (selfReference) UAParser.UAParser = UAParser;
  return UAParser;
}

module.exports = { makeUAParser };
