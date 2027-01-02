'use strict';
// spec 01 §3, §4.1-§4.3, §7, §8: calling forms, UA normalisation, headers, is/toString/then.

const test = require('node:test');
const assert = require('node:assert');
const UAParser = require('@avarok/uasift');
const { Bots } = require('@avarok/uasift/extensions');

const CHROME = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) ' +
  'Chrome/120.0.0.0 Safari/537.36';
const ZZ = { browser: [[/(zz)/i], ['name']] };

test('a function call returns what new ... getResult() returns', () => {
  assert.deepStrictEqual(JSON.stringify(UAParser(CHROME)), JSON.stringify(new UAParser(CHROME).getResult()));
});

test('a string then a non-extension object: the object is ignored, headers included', () => {
  const r = UAParser('curl/1', { 'user-agent': 'x', 'sec-ch-ua-platform': '"Linux"' });
  assert.strictEqual(r.ua, 'curl/1');
  assert.strictEqual(r.withClientHints().os.name, undefined);
});

test('a string, an extension and headers: all three are used', () => {
  const r = UAParser('x zz', ZZ, { 'sec-ch-ua-platform': '"Linux"' });
  assert.strictEqual(r.browser.name, 'zz');
  assert.strictEqual(r.withClientHints().os.name, 'Linux');
});

test('an extension first: UA from headers, headers from a2 when it is an object, else a3', () => {
  assert.strictEqual(UAParser(ZZ, { 'user-agent': 'a zz' }).browser.name, 'zz');
  assert.strictEqual(UAParser(ZZ, null, { 'user-agent': 'a zz' }).ua, '');
  assert.strictEqual(UAParser(ZZ, 5, { 'user-agent': 'b zz' }).ua, 'b zz');
  assert.strictEqual(UAParser([ZZ], { 'user-agent': 'c zz' }).browser.name, 'zz');
});

test('another object first is the headers; a2 and a3 are ignored', () => {
  assert.strictEqual(UAParser({ 'user-agent': 'curl/8' }).ua, 'curl/8');
  assert.strictEqual(UAParser({ 'user-agent': 'a zz' }, ZZ, {}).browser.name, undefined);
  assert.strictEqual(UAParser(new Headers({ 'User-Agent': 'curl/8' })).ua, 'curl/8');
  assert.strictEqual(UAParser(null).ua, '');
  assert.strictEqual(UAParser([]).ua, '');
});

test('undefined, a number, a boolean or a function first: extensions from a2, headers from a3', () => {
  assert.strictEqual(UAParser(undefined, { 'user-agent': 'x' }).ua, '');
  assert.strictEqual(UAParser(undefined, undefined, { 'user-agent': 'y' }).ua, 'y');
  assert.strictEqual(UAParser(5, ZZ, { 'user-agent': 'q zz' }).browser.name, 'zz');
  assert.strictEqual(UAParser(true).ua, '');
  assert.strictEqual(UAParser(() => 1).ua, '');
});

test('what counts as an extension: first key, arrays by their first element', () => {
  assert.strictEqual(UAParser('zz', {}).browser.name, undefined);
  assert.strictEqual(UAParser('zz', []).browser.name, undefined);
  assert.strictEqual(UAParser('zz', [null, ZZ]).browser.name, undefined);
  assert.strictEqual(UAParser('zz', { 'user-agent': 1, browser: ZZ.browser }).browser.name, undefined);
  assert.strictEqual(UAParser('zz', [ZZ]).browser.name, 'zz');
});

test('the UA loses leading whitespace, keeps trailing, and is cut to 500 code units', () => {
  assert.strictEqual(new UAParser('  x').getUA(), 'x');
  assert.strictEqual(new UAParser('\u00a0\u2028\tx  ').getUA(), 'x  ');
  assert.strictEqual(UAParser(`  ${'a'.repeat(600)}`).ua, 'a'.repeat(500));
  assert.deepStrictEqual(JSON.stringify(UAParser(`${'a'.repeat(499)} Chrome/1`).browser), '{}');
  assert.strictEqual(UAParser('').ua, '');
  assert.strictEqual(UAParser().ua, '');
});

test('headers: case-insensitive, the last spelling wins, arrays joined, empties absent', () => {
  assert.strictEqual(UAParser({ 'user-agent': 'a', 'User-Agent': 'b' }).ua, 'b');
  assert.strictEqual(UAParser({ 'user-agent': ['  a', 'b'] }).ua, 'a, b');
  assert.strictEqual(UAParser({ 'user-agent': [] }).ua, '');
  assert.strictEqual(UAParser({ 'user-agent': null }).ua, '');
  assert.strictEqual(UAParser(new Map([['user-agent', 'm']])).ua, '');
});

test('a non-string header value is the ua as given and nothing matches it', () => {
  const r = UAParser({ 'user-agent': 5 }, undefined);
  assert.strictEqual(r.ua, 5);
  assert.strictEqual(JSON.stringify(r), '{"ua":5,"browser":{},"cpu":{},"device":{},"engine":{},"os":{}}');
  assert.strictEqual(UAParser(ZZ, { 'user-agent': 5 }).browser.name, undefined);
});

test('toString joins the defined display fields or says "undefined"', () => {
  const r = UAParser(CHROME);
  assert.strictEqual(r.browser.toString(), 'Chrome 120.0.0.0');
  assert.strictEqual(r.os.toString(), 'Windows 10');
  assert.strictEqual(r.engine.toString(), 'Blink 120.0.0.0');
  assert.strictEqual(r.cpu.toString(), 'amd64');
  assert.strictEqual(r.device.toString(), 'undefined');
});

test('is() follows the table of spec 01 §4.2', () => {
  const b = UAParser(CHROME).browser;
  for (const yes of ['chrome', 'Chrome', 'chrome browser', 'chromebrowser', 'CHROMEBROWSER']) {
    assert.strictEqual(b.is(yes), true, yes);
  }
  for (const no of ['Chrome  Browser', 'chrome-browser', 'chrome browser ', 'browser', '120']) {
    assert.strictEqual(b.is(no), false, no);
  }
  assert.strictEqual(b.is(undefined), true);
  assert.strictEqual(b.is(null), true);
  for (const odd of [5, {}, []]) assert.strictEqual(b.is(odd), false);
  const os = UAParser(CHROME).os;
  for (const yes of ['windows os', 'windowsos', 'windows OS']) assert.strictEqual(os.is(yes), true, yes);
  for (const no of ['windows  os', 'windows\tos', 'windows browser', '10', 'Windows 10']) {
    assert.strictEqual(os.is(no), false, no);
  }
  assert.strictEqual(UAParser(CHROME).engine.is('blink engine'), false);
  assert.strictEqual(UAParser(CHROME).cpu.is('AMD64'), true);
  assert.strictEqual(UAParser('').device.is(), true);
});

test('then() hands a shallow copy to cb synchronously and returns it', () => {
  const r = UAParser(CHROME);
  let seen;
  const out = r.then((copy) => { seen = copy; return 'ignored'; });
  assert.strictEqual(out, seen);
  assert.notStrictEqual(out, r);
  assert.strictEqual(out.browser, r.browser);
  assert.deepStrictEqual(Object.keys(Object.getPrototypeOf(out)),
    ['is', 'toString', 'withClientHints', 'withFeatureCheck']);
  assert.strictEqual(out.is, undefined);
  assert.strictEqual(out.withClientHints(), r);
  assert.throws(() => r.then(), { name: 'TypeError', message: 'cb is not a function' });
  assert.throws(() => r.then(5), { name: 'TypeError', message: 'cb is not a function' });
  let bc;
  r.browser.then((c) => { bc = c; });
  assert.strictEqual(bc.is, r.browser.is);
  assert.strictEqual(String(bc), 'Chrome 120.0.0.0');
});

test('await on a result resolves to a plain copy, not the result', async () => {
  const r = UAParser(CHROME);
  const awaited = await r;
  assert.notStrictEqual(awaited, r);
  assert.strictEqual(awaited.browser, r.browser);
  assert.strictEqual('then' in awaited, false);
});

test('built-in extensions run through the function and the instance forms', () => {
  assert.strictEqual(UAParser('Googlebot/2.1', Bots).browser.type, 'crawler');
  assert.strictEqual(new UAParser('curl/8.0').useExtension(Bots).getBrowser().type, 'cli');
});
