'use strict';
// Builds result objects from a parse context `{ua, headers, state}`: directly when only built-in
// extensions are in play, else each component through the regex-map interpreter.

const engine = require('./engine.js');
const { resolveInto } = require('./resolve-component.js');
const { majorize } = require('./majorize.js');
const R = require('./result.js');

const NAME = 0;
const VERSION = 1;
const TYPE = 3;
const VENDOR = 4;
const MODEL = 5;
const ARCHITECTURE = 6;

/** The values of one component: the first extension that knows the string, else the built-ins. */
function decide(ua, comp, ids) {
  for (let i = 0; i < ids.length; i++) {
    const found = engine.extension(ua, comp, ids[i]);
    if (found !== undefined) return found;
  }
  return engine.builtin(ua, comp) || engine.NO_VALUES;
}

function parsable(ua) {
  return typeof ua === 'string' && ua !== '';
}

function component(ctx, comp) {
  const { ua, state } = ctx;
  if (!parsable(ua)) return R.emptyComponent(comp, ctx);
  if (state.builtins === null) return resolveInto(ua, comp, state, R.emptyComponent(comp, ctx));
  const v = decide(ua, comp, state.builtins);
  switch (comp) {
    case 'browser':
      return new R.BrowserData(ctx, v[NAME], v[VERSION], majorize(v[VERSION]), v[TYPE]);
    case 'cpu':
      return new R.CpuData(ctx, v[ARCHITECTURE]);
    case 'device':
      return new R.DeviceData(ctx, v[TYPE], v[MODEL], v[VENDOR]);
    case 'engine':
      return new R.EngineData(ctx, v[NAME], v[VERSION]);
    default:
      return new R.OsData(ctx, v[NAME], v[VERSION]);
  }
}

function result(ctx) {
  return new R.ResultData(ctx, ctx.ua, component(ctx, 'browser'), component(ctx, 'cpu'),
    component(ctx, 'device'), component(ctx, 'engine'), component(ctx, 'os'));
}

module.exports = { result, component };
