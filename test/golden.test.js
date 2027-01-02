'use strict';
// Replays the four golden files through the public npm API (the package's own `exports` map),
// field-exact. Each file is one test that reports every differing line it finds.

const test = require('node:test');
const assert = require('node:assert');
const UAParser = require('@avarok/uasift');
const extensions = require('@avarok/uasift/extensions');
const helpers = require('@avarok/uasift/helpers');
const bots = require('@avarok/uasift/bot-detection');
const enums = require('@avarok/uasift/enums');
const g = require('./support/golden.js');

const EXT = {
  ...extensions,
  cli: [extensions.Bots, extensions.Emails, extensions.ExtraDevices, extensions.InApps,
    extensions.Vehicles],
  all: Object.values(extensions),
};

function expectNoDifference(name, all, expected, check) {
  const failures = g.replay(all, expected, check);
  assert.strictEqual(failures.length, 0, g.report(name, all.length, failures));
}

test('enums equal golden/enums.json, key order included', () => {
  const golden = require('../docs/spec/golden/enums.json');
  assert.strictEqual(JSON.stringify(enums), JSON.stringify(golden));
});

// Six generated strings (not real user agents) whose recorded output no rule of the
// specification explains: docs/spec/README.md, "Residual core fuzz UAs".
const UNEXPLAINED = new Set(require('../compat/unexplained.json'));

test('core.jsonl.gz: UAParser(ua)', () => {
  const lines = g.lines('core.jsonl.gz').filter((l) => !UNEXPLAINED.has(l.ua));
  assert.strictEqual(lines.length, 58_610);
  expectNoDifference('core', lines, (l) => l.out, (l) => g.shape(UAParser(l.ua)));
});

test('extensions.jsonl.gz: new UAParser(ext).setUA(ua).getResult()', () => {
  expectNoDifference('extensions', g.lines('extensions.jsonl.gz'), (l) => l.out,
    (l) => g.shape(new UAParser(EXT[l.ext]).setUA(l.ua).getResult()));
});

test('client-hints.jsonl.gz: UAParser(headers).withClientHints()', () => {
  expectNoDifference('client-hints', g.lines('client-hints.jsonl.gz'), (l) => l.out,
    (l) => g.shape(UAParser(l.headers).withClientHints()));
});

function detection(l) {
  switch (l.fn) {
    case 'string':
      return {
        isBot: bots.isBot(l.ua),
        isAICrawler: bots.isAICrawler(l.ua),
        isAIAssistant: bots.isAIAssistant(l.ua),
        isChromeFamily: helpers.isChromeFamily(l.ua),
        isFrozenUA: helpers.isFrozenUA(l.ua),
        isAppleSilicon: !!helpers.isAppleSilicon(l.ua),
      };
    case 'result': {
      const r = UAParser(l.ua);
      return {
        isBot: bots.isBot(r),
        isAICrawler: bots.isAICrawler(r),
        isAIAssistant: bots.isAIAssistant(r),
        isChromeFamily: helpers.isChromeFamily(r),
      };
    }
    case 'getDeviceVendor':
      return g.defined({ out: helpers.getDeviceVendor(l.model) }).out;
    default:
      return g.defined({ out: helpers.getOutlookEdition(l.name, l.version) }).out;
  }
}

test('detection.jsonl.gz: the predicates of spec 09', () => {
  expectNoDifference('detection', g.lines('detection.jsonl.gz'), (l) => l.out, detection);
});
