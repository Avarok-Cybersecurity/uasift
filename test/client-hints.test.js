'use strict';
// spec 08: withClientHints() from headers (sync) and from navigator.userAgentData (a Promise),
// and withFeatureCheck() (09 §6). The browser-path tests run in a child process with a fake
// `window.navigator` installed before the package loads: the only way to reach the code that
// reads browser globals from Node (justified fake: navigator is the environment, not our code).

const test = require('node:test');
const assert = require('node:assert');
const UAParser = require('@avarok/uasift');
const { inPage } = require('./support/page.js');

const WIN = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) ' +
  'Chrome/120.0.0.0 Safari/537.36';
const ANDROID = 'Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) ' +
  'Chrome/120.0.0.0 Mobile Safari/537.36';
const FIREFOX = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:120.0) Gecko/20100101 Firefox/120.0';
const json = (v) => JSON.stringify(v);

test('brand list: Edge over Chromium, engine version from the Chromium brand', () => {
  const r = UAParser({ 'user-agent': WIN,
    'sec-ch-ua': '"Not_A Brand";v="8", "Chromium";v="120", "Microsoft Edge";v="120"' }).withClientHints();
  assert.strictEqual(json(r.browser), '{"name":"Edge","version":"120","major":"120"}');
  assert.strictEqual(json(r.engine), '{"name":"Blink","version":"120"}');
});

test('the full version list wins over sec-ch-ua', () => {
  const r = UAParser({ 'user-agent': WIN, 'sec-ch-ua': '"Chromium";v="120"',
    'sec-ch-ua-full-version-list': '"Chromium";v="120.0.6099.71", "Google Chrome";v="120.0.6099.71"' })
    .withClientHints();
  assert.strictEqual(r.browser.toString(), 'Chrome 120.0.6099.71');
  assert.strictEqual(r.engine.version, '120.0.6099.71');
});

test('mobile hint turns Chrome into Mobile Chrome and sets the device type', () => {
  const r = UAParser({ 'user-agent': ANDROID, 'sec-ch-ua': '"Chromium";v="120", "Google Chrome";v="120"',
    'sec-ch-ua-mobile': '?1' }).withClientHints();
  assert.strictEqual(r.browser.toString(), 'Mobile Chrome 120');
  assert.strictEqual(r.device.type, 'mobile');
});

test('a non-generic UA browser is kept; Edge WebView2 follows Edge; no UA starts empty', () => {
  const ff = UAParser({ 'user-agent': FIREFOX, 'sec-ch-ua': 'Chromium;v=120, Google Chrome;v=120' })
    .withClientHints();
  assert.strictEqual(ff.browser.toString(), 'Firefox 120.0');
  assert.strictEqual(ff.engine.toString(), 'Gecko 120');
  const edge = UAParser({ 'user-agent': `${WIN} Edg/120.0.0.0`,
    'sec-ch-ua': '"Microsoft Edge";v="120", "Microsoft Edge WebView2";v="120"' }).withClientHints();
  assert.strictEqual(edge.browser.toString(), 'Edge WebView2 120');
  const none = UAParser({ 'sec-ch-ua': '"Brave";v="120", "Chromium";v="120"' }).withClientHints();
  assert.strictEqual(json(none.browser), '{"name":"Brave","version":"120","major":"120"}');
  assert.strictEqual(json(none.engine), '{"version":"120"}');
});

test('empty brands: an object name with a version, "" without; a raw "" list still counts', () => {
  const name = (h) => UAParser({ 'user-agent': WIN, ...h }).withClientHints().browser.name;
  assert.deepStrictEqual(name({ 'sec-ch-ua': '"";v="1"' }), { brand: '', version: '1' });
  assert.strictEqual(name({ 'sec-ch-ua': '""' }), '');
  assert.strictEqual(name({ 'sec-ch-ua-full-version-list': '""', 'sec-ch-ua': '"Foo";v="2"' }), '');
  assert.strictEqual(name({ 'sec-ch-ua-full-version-list': '', 'sec-ch-ua': '"Foo";v="2"' }), 'Foo');
  assert.strictEqual(name({ 'sec-ch-ua': '' }), 'Chrome');
});

test('cpu from arch and bitness, model and vendor, form factors, platform', () => {
  const r = UAParser({ 'user-agent': ANDROID, 'sec-ch-ua-arch': '"arm"', 'sec-ch-ua-bitness': '"64"',
    'sec-ch-ua-model': '"SM-S918B"', 'sec-ch-ua-platform': '"Android"',
    'sec-ch-ua-platform-version': '"14.0.0"' }).withClientHints();
  assert.strictEqual(r.cpu.architecture, 'arm64');
  assert.strictEqual(r.device.model, 'SM-S918B');
  assert.strictEqual(r.device.vendor, 'Samsung');
  assert.strictEqual(r.os.toString(), 'Android 14.0.0');
  const desk = UAParser({ 'user-agent': ANDROID, 'sec-ch-ua-form-factors': '"Desktop"' }).withClientHints();
  assert.strictEqual(desk.device.type, undefined);
  const type = (v) => UAParser({ 'user-agent': ANDROID, 'sec-ch-ua-form-factors': v }).withClientHints().device.type;
  assert.strictEqual(type('"Foo", "VR"'), 'xr');
  assert.strictEqual(type('"Foo" ,"eInk"'), 'tablet');
  assert.strictEqual(type('" tablet "'), undefined, 'items are not trimmed at the end');
  assert.strictEqual(type('""'), undefined);
});

test('Windows platform versions map to 10 and 11', () => {
  const os = (pv) => UAParser({ 'user-agent': WIN, 'sec-ch-ua-platform': '"Windows"',
    ...(pv === undefined ? {} : { 'sec-ch-ua-platform-version': pv }) }).withClientHints().os;
  assert.strictEqual(os('"15.0.0"').version, '11');
  assert.strictEqual(os('"0.1.0"').version, '10');
  assert.strictEqual(os(undefined).version, '10');
});

test('mutates in place and returns the same object; components refine only themselves', () => {
  const r = UAParser({ 'user-agent': WIN, 'sec-ch-ua-platform': '"Linux"' });
  const os = r.os;
  assert.strictEqual(r.withClientHints(), r);
  assert.strictEqual(r.os, os);
  assert.strictEqual(os.name, 'Linux');
  const b = new UAParser({ 'user-agent': WIN, 'sec-ch-ua': '"Microsoft Edge";v="121"' }).getBrowser();
  assert.strictEqual(b.withClientHints(), b);
  assert.strictEqual(b.toString(), 'Edge 121');
  const plain = UAParser(WIN);
  assert.strictEqual(json(plain.withClientHints()), json(UAParser(WIN)));
});

test('navigator.userAgentData: a Promise from getHighEntropyValues with the nine fields', () => {
  const prelude = `globalThis.asked = []; globalThis.window = { navigator: { userAgent: ${json(ANDROID)},
    userAgentData: { getHighEntropyValues(fields) { asked.push(fields); return Promise.resolve({
      brands: [{ brand: 'Chromium', version: '120' }],
      fullVersionList: [{ brand: 'Chromium', version: '120.0.6099.71' },
        { brand: 'Google Chrome', version: '120.0.6099.71' }],
      mobile: true, model: 'Pixel 7', platform: 'Android', platformVersion: '14.0.0',
      architecture: 'arm', bitness: '64' }); } } } }`;
  const out = inPage(prelude, `const p = new UAParser(${json(FIREFOX)}).getResult().withClientHints();
    return p.then((r) => ({ promise: p instanceof Promise, asked, r,
      browser: r.browser.toString(), engine: r.engine.toString(), os: r.os.toString() }));`);
  assert.strictEqual(out.promise, true);
  assert.deepStrictEqual(out.asked, [['brands', 'fullVersionList', 'mobile', 'model', 'platform',
    'platformVersion', 'architecture', 'formFactors', 'bitness']]);
  assert.strictEqual(out.browser, 'Firefox 120.0');
  assert.strictEqual(out.engine, 'Gecko 120.0.6099.71');
  assert.strictEqual(out.os, 'Android 14.0.0');
  assert.strictEqual(out.r.cpu.architecture, 'arm64');
  assert.deepStrictEqual(out.r.device, { type: 'mobile', model: 'Pixel 7', vendor: 'Google' });
});

test('navigator formFactors: a string is one item, array-likes by index, strings only', () => {
  const types = inPage(`globalThis.window = { navigator: { userAgent: 'x', userAgentData: {
    getHighEntropyValues: () => Promise.resolve({ mobile: true, formFactors: globalThis.ff }) } } }`,
  `const cases = [[], undefined, 'Tablet', 'Desktop, Tablet', '', true, 5, [5, 'VR'], { length: 1, 0: 'VR' },
    [' tablet'], [['VR']], ['TABLET']];
    return cases.reduce((p, ff) => p.then((acc) => { globalThis.ff = ff;
      return UAParser(${json(ANDROID)}).withClientHints().then((r) => [...acc, r.device.type ?? null]); }),
    Promise.resolve([]));`);
  assert.deepStrictEqual(types, [null, 'mobile', 'tablet', null, 'mobile', null, null, 'xr', 'xr', null, null, 'tablet']);
});

test('the UA falls back to the navigator present when the package loaded', () => {
  assert.strictEqual(UAParser().ua, '');
  assert.strictEqual(inPage("globalThis.window = { navigator: { userAgent: '  curl/8' } }", 'return UAParser().ua;'),
    'curl/8');
  assert.strictEqual(inPage("globalThis.window = { navigator: { userAgent: 'nav' } }",
    "return UAParser({ 'user-agent': 'hdr' }).ua;"), 'hdr');
  assert.deepStrictEqual(inPage("globalThis.window = { navigator: { userAgent: 'first' } }",
    "const a = UAParser().ua; window.navigator.userAgent = 'live'; const b = UAParser().ua;" +
    " globalThis.window = { navigator: { userAgent: 'replaced' } }; return [a, b, UAParser().ua];"),
  ['first', 'live', 'live']);
  assert.strictEqual(inPage('globalThis.window = {}',
    "window.navigator = { userAgent: 'late' }; return UAParser().ua;"), '');
});

test('withFeatureCheck applies only when navigator.userAgent equals the result UA', () => {
  const mac = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15';
  const out = inPage(`globalThis.window = { navigator: { userAgent: ${json(mac)},
    brave: { isBrave() { return true; } }, standalone: false, maxTouchPoints: 5,
    userAgentData: { mobile: false, platform: 'macOS' } } }`,
  `const r = UAParser(); const same = r.withFeatureCheck() === r;
    return { same, r, other: UAParser(${json(WIN)}).withFeatureCheck().browser };`);
  assert.strictEqual(out.same, true);
  assert.strictEqual(out.r.browser.name, 'Brave');
  assert.deepStrictEqual(out.r.device, { type: 'tablet', model: 'iPad', vendor: 'Apple' });
  assert.strictEqual(out.other.name, 'Chrome');
  const fuchsia = inPage("globalThis.window = { navigator: { userAgent: 'zz', userAgentData: { mobile: true, platform: 'Fuchsia' } } }",
    "window.navigator.userAgentData = { mobile: false, platform: 'Other' }; return UAParser().withFeatureCheck();");
  assert.strictEqual(fuchsia.os.name, 'Fuchsia');
  assert.strictEqual(fuchsia.device.type, 'mobile');
});
