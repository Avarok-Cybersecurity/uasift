'use strict';
// The five result components and the own keys each component object always carries, in the
// interface's order (spec 01 §4). The boundary layout, the result classes and toString/is all
// read these lists.

const COMPONENTS = Object.freeze(['browser', 'cpu', 'device', 'engine', 'os']);

const KEYS = Object.freeze({
  browser: Object.freeze(['name', 'version', 'major', 'type']),
  cpu: Object.freeze(['architecture']),
  device: Object.freeze(['type', 'model', 'vendor']),
  engine: Object.freeze(['name', 'version']),
  os: Object.freeze(['name', 'version']),
});

module.exports = { COMPONENTS, KEYS };
