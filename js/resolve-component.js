'use strict';
// One component of any string, with an extension state: the regex-map interpreter with the
// built-in rules behind it, then the browser post-step when a caller's group decided.

const engine = require('./engine.js');
const { resolve } = require('./regexmap.js');
const { majorize } = require('./majorize.js');

/** What the interpreter calls to run built-in rules (source -1 the parser's own, else a built-in
 * extension id): the values they set are copied onto `target`. */
const builtinRules = {
  match(str, comp, source, target) {
    const found = source < 0 ? engine.builtin(str, comp) : engine.extension(str, comp, source);
    if (found === undefined) return false;
    for (let k = 0; k < engine.KEY_NAMES.length; k++) {
      if (found[k] !== undefined) target[engine.KEY_NAMES[k]] = found[k];
    }
    if (comp === 'browser') target.major = majorize(target.version);
    return true;
  },
};

/** Resolves component `comp` of `str` (a UA, or a client-hints synthetic string, which the
 * interface does not cut) into `target`, with the extensions of `state`. */
function resolveInto(str, comp, state, target) {
  if (resolve(str, comp, state.seq[comp], target, builtinRules) && comp === 'browser') {
    target.major = majorize(target.version);
  }
  return target;
}

module.exports = { resolveInto };
