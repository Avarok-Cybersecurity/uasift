'use strict';
// withClientHints() (spec 08): refines a result, or one component, in place from the request's
// Sec-CH-UA headers (synchronous) or, where it exists, window.navigator.userAgentData (a Promise).

const env = require('./env.js');
const { majorize } = require('./majorize.js');
const { resolveInto } = require('./resolve-component.js');

const HIGH_ENTROPY = ['brands', 'fullVersionList', 'mobile', 'model', 'platform',
  'platformVersion', 'architecture', 'formFactors', 'bitness'];

const BRAND_NAMES = {
  'google chrome': 'Chrome',
  'microsoft edge': 'Edge',
  'microsoft edge webview2': 'Edge WebView2',
  'android webview': 'Chrome WebView',
  headlesschrome: 'Chrome Headless',
  huaweibrowser: 'Huawei Browser',
  'miui browser': 'MIUI Browser',
  operamobile: 'Opera Mobi',
  yabrowser: 'Yandex',
};

const FORM_FACTORS = new Map([['tablet', 'tablet'], ['eink', 'tablet'], ['mobile', 'mobile'],
  ['automotive', 'embedded'], ['watch', 'wearable'], ['xr', 'xr'], ['vr', 'xr']]);

const EMPTY_RECORD = Object.freeze({});

function clean(value) {
  if (typeof value !== 'string') return undefined;
  const out = value.replace(/\\?"/g, '').trimStart();
  return out.length > 500 ? out.slice(0, 500) : out;
}

/** A brand-list header's cleaned value when the raw value is a non-empty string; a raw `""`
 * still counts, and cleans to ''. */
function present(raw) {
  return typeof raw === 'string' && raw !== '' ? clean(raw) : undefined;
}

function brandList(value) {
  if (value === undefined) return undefined;
  return value.split(/,\s*/).map((item) => {
    const [brand, version] = item.split(';v=');
    return { brand, version };
  });
}

function fromHeaders(h) {
  const full = present(h['sec-ch-ua-full-version-list']);
  const factors = clean(h['sec-ch-ua-form-factors']);
  return {
    brands: brandList(full !== undefined ? full : present(h['sec-ch-ua'])),
    mobile: /\?1/.test(h['sec-ch-ua-mobile']),
    model: clean(h['sec-ch-ua-model']),
    platform: clean(h['sec-ch-ua-platform']),
    platformVersion: clean(h['sec-ch-ua-platform-version']),
    arch: clean(h['sec-ch-ua-arch']),
    bitness: clean(h['sec-ch-ua-bitness']),
    formFactors: factors ? factors.split(/,\s*/)
      : (h['sec-ch-ua-form-factors'] === '""' ? [''] : undefined),
  };
}

function fromNavigator(v) {
  const list = (key) => (Array.isArray(v[key]) && v[key].length > 0 ? v[key] : undefined);
  return {
    brands: list('fullVersionList') || list('brands'),
    mobile: !!v.mobile,
    model: v.model,
    platform: v.platform,
    platformVersion: v.platformVersion,
    arch: v.architecture,
    bitness: v.bitness,
    formFactors: typeof v.formFactors === 'string' && v.formFactors ? [v.formFactors] : v.formFactors,
  };
}

/** The header-derived hint record of a parse context, built once per header set. */
function recordOf(ctx) {
  const hdr = ctx.hdr;
  if (hdr.raw === undefined) return EMPTY_RECORD;
  if (hdr.ch === undefined) hdr.ch = fromHeaders(hdr.record);
  return hdr.ch;
}

/** The browser name a brand gives. An empty brand with a version gives the brand object itself
 * and one without a version gives '' (both observed in 2.0.11). */
function brandName(brand, version) {
  if (brand === '' && version !== undefined) return { brand, version };
  const mapped = typeof brand === 'string' ? BRAND_NAMES[brand.toLowerCase()] : undefined;
  return mapped === undefined ? brand : mapped;
}

function browserStep(browser, engine, rec) {
  if (!rec.brands) return;
  const uaName = browser ? browser.name : undefined;
  let applied = false;
  for (const { brand, version } of rec.brands) {
    if (/not.a.brand/i.test(brand)) continue;
    if (brand === 'Chromium' && engine) engine.version = version;
    if (!browser) continue;
    const name = brandName(brand, version);
    const apply = applied
      ? (/Chrom/.test(browser.name) && brand !== 'Chromium') ||
        (browser.name === 'Edge' && /WebView2/.test(brand))
      : uaName === undefined || /Chrom/.test(uaName) || !/Chrom/.test(name);
    if (apply) {
      browser.name = name;
      browser.version = version;
      browser.major = majorize(version);
      applied = true;
    }
  }
  if (applied && browser.name === 'Chrome' && rec.mobile) browser.name = 'Mobile Chrome';
}

function cpuStep(cpu, rec, state) {
  if (!rec.arch) return;
  const probe = `${rec.arch}${rec.bitness === '64' ? '64' : ''};`;
  const found = resolveInto(probe, 'cpu', state, { architecture: undefined }).architecture;
  if (found !== undefined) cpu.architecture = found;
}

function deviceStep(device, rec, state) {
  if (rec.mobile) device.type = 'mobile';
  if (rec.model) {
    device.model = rec.model;
    const found = resolveInto(`droid 9; ${rec.model})`, 'device', state,
      { type: undefined, model: undefined, vendor: undefined });
    if (device.vendor === undefined) device.vendor = found.vendor;
    if (device.type === undefined) device.type = found.type;
  }
  if (rec.formFactors) {
    let type;
    const items = rec.formFactors;
    for (let i = 0; i < items.length; i++) {
      const mapped = typeof items[i] === 'string' ? FORM_FACTORS.get(items[i].toLowerCase()) : undefined;
      if (mapped !== undefined) {
        type = mapped;
        break;
      }
    }
    device.type = type;
  }
}

function osStep(os, rec) {
  if (!rec.platform) return;
  os.name = rec.platform;
  os.version = rec.platform === 'Windows'
    ? (parseInt(majorize(rec.platformVersion), 10) >= 13 ? '11' : '10')
    : rec.platformVersion;
}

function apply(obj, kind, rec, state) {
  switch (kind) {
    case 'result':
      browserStep(obj.browser, obj.engine, rec);
      cpuStep(obj.cpu, rec, state);
      deviceStep(obj.device, rec, state);
      osStep(obj.os, rec);
      break;
    case 'browser': browserStep(obj, undefined, rec); break;
    case 'engine': browserStep(undefined, obj, rec); break;
    case 'cpu': cpuStep(obj, rec, state); break;
    case 'device': deviceStep(obj, rec, state); break;
    default: osStep(obj, rec);
  }
  return obj;
}

/** withClientHints() on `obj` (a result or a component of `kind`) parsed under `ctx`. */
function refine(obj, kind, ctx) {
  const uaData = env.userAgentData();
  if (uaData) {
    return uaData.getHighEntropyValues(HIGH_ENTROPY)
      .then((values) => (ctx === undefined ? obj : apply(obj, kind, fromNavigator(values), ctx.state)));
  }
  return ctx === undefined ? obj : apply(obj, kind, recordOf(ctx), ctx.state);
}

module.exports = { refine, recordOf };
