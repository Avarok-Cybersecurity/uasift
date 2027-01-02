'use strict';
// spec 01 §1, §2, §4, §5: module shapes, statics and the structure of results and instances.

const test = require('node:test');
const assert = require('node:assert');
const UAParser = require('@avarok/uasift');

const CHROME = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) ' +
  'Chrome/120.0.0.0 Safari/537.36';

function forIn(obj) {
  const keys = [];
  for (const key in obj) keys.push(key);
  return keys;
}

test('the CommonJS export is the UAParser function with its statics in order', () => {
  assert.strictEqual(typeof UAParser, 'function');
  assert.strictEqual(UAParser.name, 'UAParser');
  assert.strictEqual(UAParser.length, 3);
  assert.deepStrictEqual(Object.getOwnPropertyNames(UAParser),
    ['length', 'name', 'prototype', 'VERSION', 'BROWSER', 'CPU', 'DEVICE', 'OS', 'ENGINE', 'UAParser']);
  assert.strictEqual(UAParser.UAParser, UAParser);
});

test('statics hold the exact values, ENGINE and OS are one object, DEVICE has no XR', () => {
  assert.strictEqual(UAParser.VERSION, '2.0.11');
  assert.deepStrictEqual(UAParser.BROWSER, { NAME: 'name', VERSION: 'version', MAJOR: 'major', TYPE: 'type' });
  assert.deepStrictEqual(UAParser.CPU, { ARCHITECTURE: 'architecture' });
  assert.deepStrictEqual(Object.keys(UAParser.DEVICE),
    ['MODEL', 'VENDOR', 'TYPE', 'CONSOLE', 'MOBILE', 'SMARTTV', 'TABLET', 'WEARABLE', 'EMBEDDED']);
  assert.strictEqual(UAParser.DEVICE.EMBEDDED, 'embedded');
  assert.deepStrictEqual(UAParser.ENGINE, { NAME: 'name', VERSION: 'version' });
  assert.strictEqual(UAParser.ENGINE, UAParser.OS);
  assert.strictEqual(Object.isFrozen(UAParser.BROWSER), false);
});

test('a result has six own keys in order and components carry every key, even undefined', () => {
  const r = UAParser(CHROME);
  assert.deepStrictEqual(Object.keys(r), ['ua', 'browser', 'cpu', 'device', 'engine', 'os']);
  assert.deepStrictEqual(Object.keys(r.browser), ['name', 'version', 'major', 'type']);
  assert.deepStrictEqual(Object.keys(r.cpu), ['architecture']);
  assert.deepStrictEqual(Object.keys(r.device), ['type', 'model', 'vendor']);
  assert.deepStrictEqual(Object.keys(r.engine), ['name', 'version']);
  assert.deepStrictEqual(Object.keys(r.os), ['name', 'version']);
  assert.ok('type' in r.browser);
  assert.strictEqual(JSON.stringify(r.device), '{}');
  assert.deepStrictEqual(Reflect.ownKeys(r.browser), ['name', 'version', 'major', 'type']);
});

test('for...in lists the enumerable prototype methods after the data keys', () => {
  const r = UAParser(CHROME);
  assert.deepStrictEqual(forIn(r), ['ua', 'browser', 'cpu', 'device', 'engine', 'os', 'getItem',
    'withClientHints', 'withFeatureCheck', 'then']);
  assert.deepStrictEqual(forIn(r.browser), ['name', 'version', 'major', 'type', 'getItem',
    'withClientHints', 'withFeatureCheck', 'is', 'toString', 'then']);
  assert.deepStrictEqual(forIn(r.device).slice(0, 3), ['type', 'model', 'vendor']);
});

test('the constructor is IData, one prototype level above Object.prototype', () => {
  const r = UAParser(CHROME);
  assert.strictEqual(r.constructor.name, 'IData');
  assert.strictEqual(r.browser.constructor.name, 'IData');
  assert.strictEqual(Object.getPrototypeOf(Object.getPrototypeOf(r)), Object.prototype);
  assert.strictEqual(Object.getPrototypeOf(Object.getPrototypeOf(r.os)), Object.prototype);
  assert.deepStrictEqual(Object.getOwnPropertyNames(Object.getPrototypeOf(r)),
    ['constructor', 'getItem', 'withClientHints', 'withFeatureCheck', 'then']);
  assert.strictEqual(r.is, undefined);
  assert.strictEqual(String(r), '[object Object]');
});

test('data properties are plain writable, enumerable, configurable', () => {
  const d = Object.getOwnPropertyDescriptor(UAParser(CHROME).browser, 'name');
  assert.deepStrictEqual(d, { value: 'Chrome', writable: true, enumerable: true, configurable: true });
});

test('an instance owns nine methods in order, its own copies, and serialises to {}', () => {
  const a = new UAParser(CHROME);
  const b = new UAParser(CHROME);
  assert.deepStrictEqual(Object.keys(a), ['getBrowser', 'getCPU', 'getDevice', 'getEngine', 'getOS',
    'getResult', 'getUA', 'setUA', 'useExtension']);
  assert.notStrictEqual(a.getBrowser, b.getBrowser);
  assert.deepStrictEqual(Object.getOwnPropertyNames(UAParser.prototype), ['constructor']);
  assert.ok(a instanceof UAParser);
  assert.strictEqual(JSON.stringify(a), '{}');
  assert.strictEqual(String(a), '[object Object]');
});

test('getResult and getters return fresh objects; results are snapshots', () => {
  const p = new UAParser(CHROME);
  const first = p.getResult();
  assert.notStrictEqual(first, p.getResult());
  assert.notStrictEqual(p.getBrowser(), p.getBrowser());
  assert.strictEqual(p.setUA('curl/8.0'), p);
  assert.strictEqual(first.ua, CHROME);
  assert.strictEqual(p.getResult().ua, 'curl/8.0');
  assert.strictEqual(p.setUA(5), p);
  assert.strictEqual(p.getUA(), 'curl/8.0');
});

test('getItem returns a record with the documented top-level keys', () => {
  const r = UAParser(CHROME);
  const item = r.getItem();
  assert.deepStrictEqual(Object.keys(item), ['itemType', 'ua', 'uaCH', 'rgxMap', 'data']);
  assert.strictEqual(item.data, r);
  assert.strictEqual(item.itemType, 'result');
  assert.strictEqual(r.browser.getItem().itemType, 'browser');
  assert.strictEqual(r.browser.getItem().data, r.browser);
});

test('the ESM entry exports UAParser without the self-reference, and no default', async () => {
  const esm = await import('@avarok/uasift');
  assert.deepStrictEqual(Object.keys(esm), ['UAParser']);
  assert.deepStrictEqual(Object.getOwnPropertyNames(esm.UAParser),
    ['length', 'name', 'prototype', 'VERSION', 'BROWSER', 'CPU', 'DEVICE', 'OS', 'ENGINE']);
  assert.strictEqual(esm.UAParser(CHROME).browser.name, 'Chrome');
  assert.ok(new esm.UAParser(CHROME) instanceof esm.UAParser);
});

test('every subpath has the same names under require and import', async () => {
  const expected = {
    enums: ['Browser', 'CPU', 'Device', 'Vendor', 'Engine', 'OS', 'BrowserName', 'BrowserType',
      'CPUArch', 'DeviceType', 'DeviceVendor', 'EngineName', 'OSName', 'Extension'],
    extensions: ['Bots', 'CLIs', 'Crawlers', 'ExtraDevices', 'Emails', 'Fetchers', 'InApps',
      'Libraries', 'MediaPlayers', 'Vehicles'],
    helpers: ['getDeviceVendor', 'isAppleSilicon', 'isAIBot', 'isBot', 'isChromeFamily', 'isElectron',
      'isFromEU', 'isFrozenUA', 'isStandalonePWA', 'getOutlookEdition'],
    'bot-detection': ['isAIAssistant', 'isAICrawler', 'isBot'],
    'browser-detection': ['isChromeFamily', 'isElectron', 'isFromEU', 'isStandalonePWA'],
    'device-detection': ['getDeviceVendor', 'isAppleSilicon'],
  };
  for (const [sub, names] of Object.entries(expected)) {
    const cjs = require(`@avarok/uasift/${sub}`);
    assert.deepStrictEqual(Object.keys(cjs), names, sub);
    const esm = await import(`@avarok/uasift/${sub}`);
    assert.deepStrictEqual(Object.keys(esm).sort(), [...names].sort(), sub);
    for (const name of names) assert.strictEqual(esm[name], cjs[name], `${sub}.${name}`);
  }
});
