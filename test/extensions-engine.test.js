'use strict';
// spec 02 §2-§4 and 01 §6: the regex-map interpreter, merge order and the exact errors, with
// every probe the specification gives plus black-box observations of 2.0.11 (docs/COMPAT.md).

const test = require('node:test');
const assert = require('node:assert');
const UAParser = require('@avarok/uasift');
const ext = require('@avarok/uasift/extensions');

const CHROME_ZZ = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0 Safari/537.36 zz';
const json = (v) => JSON.stringify(v);
const browser = (ua, e) => json(UAParser(ua, e).browser);
const err = (msg) => ({ name: 'TypeError', message: msg });

test('first regex of a group to match decides, in list order', () => {
  assert.strictEqual(UAParser(CHROME_ZZ, { browser: [[/(chrome)/i, /(zz)/i], ['name']] }).browser.name, 'Chrome');
  assert.strictEqual(UAParser(CHROME_ZZ, { browser: [[/(zz)/i, /(chrome)/i], ['name']] }).browser.name, 'zz');
});

test('a matching extension group stops the component: the built-in rules do not fill the rest', () => {
  assert.strictEqual(browser(CHROME_ZZ, { browser: [[/zz/i], ['name']] }), '{}');
  assert.strictEqual(UAParser(CHROME_ZZ, { os: [[/(zz)/], ['name']] }).browser.name, 'Chrome');
  assert.strictEqual(UAParser('zz', { browser: [[/(ZZ)/], ['name']] }).browser.name, undefined);
});

test('precedence: later array elements and later useExtension calls first', () => {
  const A = { browser: [[/(zz)/i], ['name', ['version', 'A']]] };
  const B = { browser: [[/(zz)/i], ['name', ['version', 'B']]] };
  assert.strictEqual(UAParser('zz', [A, B]).browser.version, 'B');
  assert.strictEqual(new UAParser('zz', A).useExtension(B).getBrowser().version, 'B');
  assert.strictEqual(new UAParser('zz').useExtension(A).useExtension(B).getBrowser().version, 'B');
  assert.strictEqual(new UAParser('zz').useExtension([A, B]).getBrowser().version, 'B');
  const C = { browser: [[/(Win)/], [['type', 't']]] };
  assert.strictEqual(browser(CHROME_ZZ, [A, B, C]), '{"type":"t"}');
});

test('prop entry forms (spec 02 §4)', () => {
  const u = 'zz-1';
  assert.strictEqual(browser(u, { browser: [[/(zz-1)/i], [['name', /-/, '_']]] }), '{"name":"zz_1"}');
  assert.strictEqual(browser(u, { browser: [[/(zz-1)/i], [['name', /zz/, 'ZZ', (s) => s.toUpperCase()]]] }),
    '{"name":"ZZ-1"}');
  assert.strictEqual(browser(u, { browser: [[/(zz)-(1)/], [['name', (s, a) => s + a, 'X'], 'version']] }),
    '{"name":"zzX","version":"1","major":"1"}');
  assert.strictEqual(browser('zz-', { browser: [[/(zz)-(1)?/], ['name', ['version', (s) => `got:${s}`]]] }),
    '{"name":"zz","version":"got:undefined","major":""}');
  assert.strictEqual(browser('zz-', { browser: [[/(zz)-(1)?/], ['name', ['version', (s, a) => s + a, 'X']]] }),
    '{"name":"zz"}');
  assert.strictEqual(browser(u, { browser: [[/(zz-1)/], [['name', /-/, '_', (s) => `${s}!`, 'extra']]] }),
    '{"name":"zz_1!"}');
  assert.strictEqual(browser(u, { browser: [[/(zz-1)/], [['foo']]] }), '{}');
  assert.strictEqual(browser('zz', { browser: [[/(zz)/], [[]]] }), '{"":"zz"}');
  assert.strictEqual(browser('ab', { browser: [[/(a)(b)/], 'ab'] }), '{"a":"a","b":"b"}');
  assert.strictEqual(browser('zz', { browser: [[/(zz)/], ['name', ['type', '']]] }), '{"name":"zz","type":""}');
  assert.strictEqual(browser('zz', { browser: [[/(zz)/], [[1, 'v']]] }), '{"1":"v"}');
  assert.strictEqual(browser('zz', { browser: [[{ exec: () => ['x', 'dk'] }], ['name']] }), '{"name":"dk"}');
});

test('a fixed value takes a capture position, and `this` is the component being filled', () => {
  assert.strictEqual(browser('flrp/2.5', { browser: [[/(flrp)\/([\w.-]+)/i], [['name', 'Flip Player'], 'version']] }),
    '{"name":"Flip Player","version":"2.5","major":"2"}');
  const seen = UAParser('zz', { browser: [[/(zz)/], [['name', function self() {
    return `${this.constructor.name}:${Object.keys(this)}`;
  }]]] }).browser.name;
  assert.strictEqual(seen, 'IData:name,version,major,type');
});

test('an extension may add keys a component does not have, present even when undefined', () => {
  assert.deepStrictEqual(Object.keys(UAParser('zz', { browser: [[/(zz)(x)?/], ['name', 'foo']] }).browser),
    ['name', 'version', 'major', 'type', 'foo']);
  assert.deepStrictEqual(Object.keys(UAParser('zz', { device: [[/(zz)/], [['vendor', 'V'], 'model']] }).device),
    ['type', 'model', 'vendor']);
});

test('major is always recomputed from version (spec 02 §4.1)', () => {
  const v = (version) => UAParser('zz', { browser: [[/(zz)/], ['name', ['version', version]]] }).browser.major;
  assert.strictEqual(v('120.0.6099.71'), '120');
  assert.strictEqual(v('10_3'), '103');
  assert.strictEqual(v('.5'), '');
  assert.strictEqual(v('abc'), '');
  assert.strictEqual(v('v1_2'), '12');
  assert.strictEqual(v('r123'), '123');
  assert.strictEqual(v(5), undefined);
  assert.strictEqual(browser('zz', { browser: [[/(zz)/], ['name', ['version', '9.1'], ['major', '7']]] }),
    '{"name":"zz","version":"9.1","major":"9"}');
});

test('ignored shapes: non-arrays, odd lengths, unknown keys, empty strings, non-extensions', () => {
  assert.strictEqual(UAParser(CHROME_ZZ, { browser: 5 }).browser.name, 'Chrome');
  assert.strictEqual(UAParser(CHROME_ZZ, { browser: [[/(zz)/i], ['name'], [/x/]] }).browser.name, 'Chrome');
  assert.strictEqual(UAParser(CHROME_ZZ, { browser: '' }).browser.name, 'Chrome');
  assert.strictEqual(UAParser(CHROME_ZZ, { browser: null }).browser.name, 'Chrome');
  assert.strictEqual(UAParser(CHROME_ZZ, { browser: 'abc' }).browser.name, 'Chrome');
  assert.strictEqual(UAParser('zz', [{ browser: [[/(zz)/]] }, { browser: [[/(ab)/]] }]).browser.name, undefined);
  assert.strictEqual(browser('abzz', [{ browser: [[/(zz)/]] }, { browser: [[/(ab)/]] }]), '{"/(zz)/":"ab"}');
  assert.strictEqual(UAParser('zz', [ZZ(), 'ab']).browser.name, 'zz');
  const p = new UAParser('zz');
  assert.strictEqual(p.useExtension(undefined), p);
  assert.strictEqual(p.useExtension('x'), p);
  assert.strictEqual(p.useExtension({ foo: 1, browser: ZZ().browser }).getBrowser().name, undefined);
  assert.strictEqual(new UAParser('zz', { browser: [[null], ['name']] }).getBrowser().name, undefined);
  assert.strictEqual(new UAParser('zz', { browser: [5, ['name']] }).getBrowser().name, undefined);
  assert.strictEqual(new UAParser('zz', { browser: [[/(zz)/], 5] }).getBrowser().name, undefined);
});

function ZZ() {
  return { browser: [[/(zz)/i], ['name']] };
}

test('merging copies at construction: later edits to the map are not seen', () => {
  const E = { browser: [] };
  const p = new UAParser('zz', E);
  E.browser.push([/(zz)/], ['name']);
  assert.strictEqual(p.getBrowser().name, undefined);
});

test('errors with the exact messages (01 §6), merges at construction, regexes at parse time', () => {
  const E = ZZ();
  assert.throws(() => new UAParser('zz', [E, { browser: 5 }]), err('extensions[i][j].concat is not a function'));
  assert.throws(() => new UAParser('zz', [{ browser: 5 }, E]), err('extensions[i][j].concat is not a function'));
  assert.throws(() => new UAParser('zz', [E, [E]]), err('extensions[i][j].concat is not a function'));
  assert.throws(() => new UAParser('zz', [E, { os: 5 }]), err('extensions[i][j].concat is not a function'));
  assert.throws(() => new UAParser('zz', [E, { foo: 5 }]), err('extensions[i][j].concat is not a function'));
  assert.throws(() => UAParser('zz', [E, { browser: null }]), err("Cannot read properties of null (reading 'concat')"));
  assert.throws(() => UAParser('zz', [E, { browser: undefined }]),
    err("Cannot read properties of undefined (reading 'concat')"));
  assert.throws(() => new UAParser('zz').useExtension([{ browser: 5 }]), err('extensions[i][j].concat is not a function'));
  const bad = new UAParser('zz', { browser: [['notregex'], ['name']] });
  assert.throws(() => bad.getBrowser(), err('regex[(j++)].exec is not a function'));
  assert.throws(() => bad.getResult(), err('regex[(j++)].exec is not a function'));
  assert.strictEqual(bad.getOS().name, undefined);
  assert.throws(() => UAParser('zz', { browser: [[5], ['name']] }), err('regex[(j++)].exec is not a function'));
  assert.throws(() => UAParser('zz', { browser: 'ab' }), err('regex[(j++)].exec is not a function'));
  assert.throws(() => UAParser('zz', [E, { browser: 'ab' }]), err('regex[(j++)].exec is not a function'));
  assert.throws(() => UAParser('zz', { browser: [[/(zz)/], null] }), err("Cannot read properties of null (reading 'length')"));
  assert.throws(() => UAParser('zz', { browser: [null, ['name']] }), err("Cannot read properties of null (reading 'length')"));
  assert.throws(() => UAParser('zz', { browser: [[/(zz)/], [['name', /z/, 'y', 5]]] }), err('q[3].call is not a function'));
  assert.throws(() => UAParser('zz', { browser: [[/(zz)/], [['name', /z/, 'y', 'a', 'b', 'c']]] }),
    err('q[3].apply is not a function'));
});

test('built-in objects: frozen, the documented keys, and composable as regex maps', () => {
  const keys = {
    Bots: ['browser', 'os'], CLIs: ['browser'], Crawlers: ['browser'], ExtraDevices: ['device'],
    Emails: ['browser'], Fetchers: ['browser', 'os'], InApps: ['browser'], Libraries: ['browser'],
    MediaPlayers: ['browser'], Vehicles: ['device'],
  };
  assert.deepStrictEqual(Object.keys(ext), Object.keys(keys));
  for (const [name, k] of Object.entries(keys)) {
    assert.ok(Object.isFrozen(ext[name]), name);
    assert.deepStrictEqual(Object.keys(ext[name]), k, name);
  }
  assert.strictEqual(UAParser('curl/8.0', { browser: ext.CLIs.browser }).browser.type, 'cli');
  assert.strictEqual(UAParser('curl/8.0', { browser: [...ZZ().browser, ...ext.CLIs.browser] }).browser.type, 'cli');
  assert.strictEqual(UAParser('curl/8.0 zz', [ext.CLIs, ZZ()]).browser.name, 'zz');
  assert.strictEqual(UAParser('curl/8.0 zz', [ZZ(), ext.CLIs]).browser.name, 'curl');
});
