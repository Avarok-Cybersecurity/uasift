'use strict';
// spec 09: helpers and detection functions. The environment tests install a fake `window`,
// `document` or `process.versions.electron` (the globals those functions are specified to read;
// justified fakes, removed after each test).

const test = require('node:test');
const assert = require('node:assert');
const UAParser = require('@avarok/uasift');
const helpers = require('@avarok/uasift/helpers');
const bots = require('@avarok/uasift/bot-detection');
const browsers = require('@avarok/uasift/browser-detection');
const devices = require('@avarok/uasift/device-detection');

const MAC = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) ' +
  'Chrome/120.0.0.0 Safari/537.36';

function withGlobals(globals, run) {
  const saved = {};
  for (const [k, v] of Object.entries(globals)) {
    saved[k] = Object.getOwnPropertyDescriptor(globalThis, k);
    globalThis[k] = v;
  }
  try {
    return run();
  } finally {
    for (const [k, d] of Object.entries(saved)) {
      if (d) Object.defineProperty(globalThis, k, d);
      else delete globalThis[k];
    }
  }
}

test('helpers shares function objects with the detection subpaths', () => {
  assert.strictEqual(helpers.isBot, bots.isBot);
  assert.strictEqual(helpers.isChromeFamily, browsers.isChromeFamily);
  assert.strictEqual(helpers.isElectron, browsers.isElectron);
  assert.strictEqual(helpers.isFromEU, browsers.isFromEU);
  assert.strictEqual(helpers.isStandalonePWA, browsers.isStandalonePWA);
  assert.strictEqual(helpers.getDeviceVendor, devices.getDeviceVendor);
  assert.strictEqual(helpers.isAppleSilicon, devices.isAppleSilicon);
});

test('isBot on strings, results and plain objects; TypeError on missing input', () => {
  assert.strictEqual(bots.isBot('curl/8.0'), true);
  assert.strictEqual(bots.isBot('Googlebot/2.1'), true);
  assert.strictEqual(bots.isBot(MAC), false);
  assert.strictEqual(bots.isBot({ browser: { type: 'CLI' } }), true);
  assert.strictEqual(bots.isBot(UAParser('curl/8.0')), false);
  for (const bad of [undefined, null, 5, {}]) assert.throws(() => bots.isBot(bad), TypeError);
});

test('AI crawler, AI assistant and isAIBot', () => {
  assert.strictEqual(helpers.isAIBot('GPTBot/1.0'), true);
  assert.strictEqual(helpers.isAIBot('ChatGPT-User/1.0'), false);
  assert.strictEqual(helpers.isAIBot('Googlebot/2.1'), false);
  assert.strictEqual(bots.isAICrawler('Mozilla/5.0 (compatible; ClaudeBot/1.0)'), true);
  assert.strictEqual(bots.isAIAssistant('Mozilla/5.0 (compatible; ChatGPT-User/1.0)'), true);
  assert.strictEqual(bots.isAICrawler({ browser: { name: 'GPTBot' } }), true);
  assert.strictEqual(bots.isAICrawler(UAParser('GPTBot/1.0')), false);
});

test('isChromeFamily: a string is parsed, an object must have engine.is', () => {
  assert.strictEqual(browsers.isChromeFamily(MAC), true);
  assert.strictEqual(browsers.isChromeFamily('Mozilla/5.0 (X11; Linux x86_64; rv:120.0) Gecko/20100101 Firefox/120.0'), false);
  assert.strictEqual(browsers.isChromeFamily(UAParser(MAC)), true);
  assert.throws(() => browsers.isChromeFamily({ engine: { name: 'Blink' } }), TypeError);
});

test('getDeviceVendor', () => {
  assert.strictEqual(devices.getDeviceVendor('SM-G991B'), 'Samsung');
  assert.strictEqual(devices.getDeviceVendor('watch'), undefined);
  assert.strictEqual(devices.getDeviceVendor(''), undefined);
  assert.strictEqual(devices.getDeviceVendor(5), undefined);
});

test('isFrozenUA', () => {
  assert.strictEqual(helpers.isFrozenUA(MAC), true);
  assert.strictEqual(helpers.isFrozenUA(`${MAC} extra`), true);
  assert.strictEqual(helpers.isFrozenUA(MAC.replace('Chrome/120', 'Chrome/120.1')), false);
  assert.strictEqual(helpers.isFrozenUA(MAC.toLowerCase()), false);
  assert.strictEqual(helpers.isFrozenUA(5), false);
});

test('getOutlookEdition follows spec 09 §4', () => {
  const e = helpers.getOutlookEdition;
  assert.strictEqual(e(undefined, '16'), undefined);
  assert.strictEqual(e('', '16'), '');
  assert.strictEqual(e('MacOutlook'), 'MacOutlook');
  assert.strictEqual(e('MacOutlook', '16x'), 'Outlook for Mac (Modern)');
  assert.strictEqual(e('macoutlook', '15.4'), 'Outlook for Mac (Legacy)');
  assert.strictEqual(e('Microsoft Outlook', '16.0.17126'), 'Outlook 365 / 2019+ (Modern)');
  assert.strictEqual(e('Outlook', '16.0.10827x'), 'Outlook 2016 (MSI / Volume License)');
  assert.strictEqual(e('outlook', '16.0'), 'Outlook 2016 (MSI / Volume License)');
  assert.strictEqual(e('Outlook', '15.0'), 'Outlook 2013');
  assert.strictEqual(e('Outlook', '14.0'), 'Outlook 2010');
  assert.strictEqual(e('Outlook', '12.0'), 'Outlook 2007');
  assert.strictEqual(e('Outlook', '11.0'), 'Outlook (Legacy)');
  assert.strictEqual(e('Outlook', '13.0'), 'Outlook');
  assert.strictEqual(e('Outlook', 'abc'), 'Outlook');
  assert.strictEqual(e('Thunderbird', '16'), 'Thunderbird');
});

test('isAppleSilicon: false in Node, a match array or null from WebGL in a browser', () => {
  assert.strictEqual(devices.isAppleSilicon(MAC), false);
  const gl = (renderer) => ({
    createElement: () => ({
      getContext: (kind) => (kind === 'webgl2' ? {
        getExtension: () => ({ UNMASKED_RENDERER_WEBGL: 37446 }),
        getParameter: (p) => (p === 37446 ? renderer : null),
      } : null),
    }),
  });
  const run = (renderer, input) => withGlobals({ window: {}, document: gl(renderer) },
    () => devices.isAppleSilicon(input));
  assert.deepStrictEqual([...run('Apple M2 Pro', MAC)], ['Apple M2']);
  assert.deepStrictEqual([...run('ANGLE (Apple, ANGLE Metal Renderer: Apple M3 Max, Unspecified Version)', MAC)],
    ['Apple M3']);
  assert.deepStrictEqual([...run('Apple M10', UAParser(MAC))], ['Apple M1']);
  assert.strictEqual(run('apple m3', MAC).index, 0);
  for (const no of ['Apple GPU', 'Apple M', 'AppleM1', 'Apple A15', 'Intel Iris Pro']) {
    assert.strictEqual(run(no, MAC), null, no);
  }
  assert.strictEqual(run('Apple M1', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)'), false);
  assert.deepStrictEqual([...run(new String('Apple M4'), MAC)], ['Apple M4']);
  for (const odd of [undefined, null, 5]) assert.strictEqual(run(odd, MAC), false);
  assert.strictEqual(withGlobals({ document: gl('Apple M1') }, () => devices.isAppleSilicon(MAC)), false);
  const throwing = { createElement: () => ({ getContext: () => { throw new Error('lost'); } }) };
  assert.strictEqual(withGlobals({ window: {}, document: throwing }, () => devices.isAppleSilicon(MAC)), false);
});

test('environment functions are false in Node and read the browser globals they name', () => {
  assert.strictEqual(browsers.isElectron(), false);
  assert.strictEqual(browsers.isFromEU(), false);
  assert.strictEqual(browsers.isStandalonePWA(), false);
  const pwa = (window, document) => withGlobals({ window, document }, () => browsers.isStandalonePWA());
  const media = (matches) => () => ({ matches });
  assert.strictEqual(pwa({ matchMedia: media(true), navigator: {} }), true);
  assert.strictEqual(pwa({ matchMedia: media(1), navigator: {} }), 1);
  assert.strictEqual(pwa({ matchMedia: media(false), navigator: { standalone: 1 } }), 1);
  assert.strictEqual(pwa({ matchMedia: media(false), navigator: {} }, { referrer: 'android-app://com.x' }), true);
  assert.strictEqual(pwa({ matchMedia: media(false) }, { referrer: 'https://x' }), false);
  assert.throws(() => pwa({ navigator: { standalone: true } }), TypeError);
  assert.throws(() => pwa({ matchMedia: media(false), navigator: {} }, {}), TypeError);
  assert.strictEqual(withGlobals({ window: {} }, () => browsers.isFromEU()), undefined);
  const saved = process.versions;
  const electron = (value) => {
    Object.defineProperty(process, 'versions', { value: { ...saved, electron: value }, configurable: true });
    try {
      return browsers.isElectron();
    } finally {
      Object.defineProperty(process, 'versions', { value: saved, configurable: true });
    }
  };
  assert.strictEqual(electron('30.0.0'), true);
  assert.strictEqual(electron(''), true);
});

test('isFromEU: the 38 EU time zones, read when a window exists (real TZ in a child process)', () => {
  const { spawnSync } = require('node:child_process');
  const probe = (tz) => spawnSync(process.execPath, ['-e',
    "globalThis.window = { Intl }; process.stdout.write(String(require('@avarok/uasift/browser-detection').isFromEU()))"],
  { env: { ...process.env, TZ: tz }, cwd: __dirname, encoding: 'utf8' }).stdout;
  for (const tz of ['Europe/Berlin', 'Atlantic/Canary', 'Indian/Reunion', 'CET']) assert.strictEqual(probe(tz), 'true', tz);
  for (const tz of ['Europe/London', 'Europe/Zurich', 'Arctic/Longyearbyen', 'America/New_York']) {
    assert.strictEqual(probe(tz), 'false', tz);
  }
});
