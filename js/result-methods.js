'use strict';
// The prototype methods of the result objects (spec 01 §4.1-§4.5), installed once per class as
// enumerable properties in the order 2.0.11's `for...in` lists them.

const clientHints = require('./client-hints.js');
const featureCheck = require('./feature-check.js');

const IS_FIELDS = {
  browser: ['name', 'type'],
  cpu: ['architecture'],
  device: ['type', 'model', 'vendor'],
  engine: ['name'],
  os: ['name'],
};

const IS_SUFFIX = { browser: / ?browser$/, os: / ?os$/ };

const TO_STRING_FIELDS = {
  browser: ['name', 'version'],
  cpu: ['architecture'],
  device: ['vendor', 'model'],
  engine: ['name', 'version'],
  os: ['name', 'version'],
};

function makeIs(kind) {
  const fields = IS_FIELDS[kind];
  const suffix = IS_SUFFIX[kind];
  const norm = suffix
    ? (s) => s.toLowerCase().replace(suffix, '')
    : (s) => s.toLowerCase();
  return function is(value) {
    if (value === undefined || value === null) {
      for (const f of fields) if (this[f] === undefined) return true;
      return false;
    }
    if (typeof value !== 'string') return false;
    const want = norm(value);
    for (const f of fields) {
      const have = this[f];
      if (typeof have === 'string' && norm(have) === want) return true;
    }
    return false;
  };
}

function makeToString(kind) {
  const fields = TO_STRING_FIELDS[kind];
  return function toString() {
    let out = '';
    for (const f of fields) {
      const v = this[f];
      if (v !== undefined) out = out ? `${out} ${v}` : `${v}`;
    }
    return out || 'undefined';
  };
}

function makeThen(proto) {
  return function then(cb) {
    if (typeof cb !== 'function') throw new TypeError('cb is not a function');
    const source = this;
    const copyProto = {
      is: proto.is,
      toString: proto.toString,
      withClientHints() { return source.withClientHints(); },
      withFeatureCheck() { return source.withFeatureCheck(); },
    };
    const copy = Object.create(copyProto);
    for (const key of Object.keys(source)) copy[key] = source[key];
    cb(copy);
    return copy;
  };
}

/** Installs the methods of one result class. `read(o)` returns the parse context of `o`. */
function install(proto, kind, read) {
  proto.getItem = function getItem() {
    const ctx = read(this);
    return {
      itemType: kind,
      ua: ctx === undefined ? undefined : ctx.ua,
      uaCH: ctx === undefined ? undefined : clientHints.recordOf(ctx),
      rgxMap: ctx === undefined ? undefined : (kind === 'result' ? ctx.state.seq : ctx.state.seq[kind]),
      data: this,
    };
  };
  proto.withClientHints = function withClientHints() {
    return clientHints.refine(this, kind, read(this));
  };
  proto.withFeatureCheck = function withFeatureCheck() {
    return featureCheck.apply(this, kind, read(this));
  };
  if (kind !== 'result') {
    proto.is = makeIs(kind);
    proto.toString = makeToString(kind);
  }
  proto.then = makeThen(proto);
}

module.exports = { install };
