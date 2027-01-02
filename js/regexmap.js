'use strict';
// The regex-map interpreter for extensions a caller writes (spec 02 §1-§4), and the merge rules
// that order extensions (02 §3.2). Built-in extension objects carry a marker group whose regex
// list the engine recognises (extensions-table.js), so they run there; everything else runs here
// with the exact JS semantics of the interface, error messages included (01 §6).

const { COMPONENTS } = require('./components.js');
const { markerOf, builtinIdOf } = require('./extensions-table.js');

const EXT_KEY = /^(browser|cpu|device|engine|os)$/;

/** spec 01 §3: a non-null object whose first enumerable key names a component, or an array whose
 * first element is one. */
function isExtObject(value) {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return false;
  for (const key in value) return EXT_KEY.test(key);
  return false;
}

function isExt(value) {
  return Array.isArray(value) ? isExtObject(value[0]) : isExtObject(value);
}

/**
 * One step of merging an array of extensions (01 §6): `value.concat(previous)`, with the
 * interface's TypeErrors for a value that has no callable `concat`.
 * @param {unknown} value one element's value under one key
 * @param {unknown} previous what the earlier elements merged under that key
 * @returns {unknown}
 */
function concatInto(value, previous) {
  if (value === null || value === undefined) {
    throw new TypeError(`Cannot read properties of ${value} (reading 'concat')`);
  }
  const concat = /** @type {{concat?: unknown}} */ (Object(value)).concat;
  if (typeof concat !== 'function') throw new TypeError('extensions[i][j].concat is not a function');
  return concat.call(value, previous);
}

/**
 * Merges an array of extensions into one extension object (02 §3.2): under every enumerable key
 * of every element, a later element's groups come before an earlier one's. Throws at once on a
 * value that cannot be concatenated, whatever its key.
 * @param {ArrayLike<unknown>} list
 * @returns {Record<string, unknown>}
 */
function mergeArray(list) {
  /** @type {Record<string, unknown>} */
  const merged = {};
  for (let i = 0; i < list.length; i++) {
    const element = /** @type {Record<string, unknown>} */ (list[i]);
    for (const key in element) {
      const previous = Object.prototype.hasOwnProperty.call(merged, key) ? merged[key] : [];
      merged[key] = concatInto(element[key], previous);
    }
  }
  return merged;
}

/**
 * The built-in ids `ext` adds, highest precedence first, when it is one built-in extension object
 * or an array of nothing else; null when anything else is in it.
 * @param {unknown} ext
 * @returns {number[] | null}
 */
function builtinIds(ext) {
  const items = Array.isArray(ext) ? ext : [ext];
  const ids = [];
  for (let i = items.length - 1; i >= 0; i--) {
    const id = builtinIdOf(items[i]);
    if (id === undefined) return null;
    ids.push(id);
  }
  return ids;
}

/** A component value that takes part (02 §2): truthy and of even length; anything else is ignored. */
function isRegexMap(value) {
  return Boolean(value) && /** @type {{length?: unknown}} */ (value).length % 2 === 0;
}

/**
 * The state after adding `ext` on top of `state` (01 §5, 02 §3.2): its groups go before every
 * group already there, per component. A value that is not an extension leaves `state` as it is.
 * @param {{seq: Record<string, unknown[]>, builtins: number[] | null}} state
 * @param {unknown} ext
 * @returns {{seq: Record<string, unknown[]>, builtins: number[] | null}}
 */
function extend(state, ext) {
  if (!isExt(ext)) return state;
  const map = /** @type {Record<string, unknown>} */ (Array.isArray(ext) ? mergeArray(ext) : ext);
  /** @type {Record<string, unknown[]>} */
  const seq = {};
  for (const comp of COMPONENTS) {
    const value = map[comp];
    seq[comp] = isRegexMap(value)
      ? /** @type {unknown[]} */ (concatInto(value, state.seq[comp]))
      : state.seq[comp];
  }
  const ids = state.builtins === null ? null : builtinIds(ext);
  return Object.freeze({
    seq: Object.freeze(seq),
    builtins: ids === null ? null : Object.freeze(ids.concat(state.builtins)),
  });
}

/** The empty state: no extension, so every component goes straight to the engine. */
const NO_EXTENSIONS = Object.freeze({
  seq: Object.freeze({ browser: [], cpu: [], device: [], engine: [], os: [] }),
  builtins: Object.freeze([]),
});

function callWith(fn, slot, self, args) {
  if (slot === 'call') {
    if (fn === null || fn === undefined || typeof fn.call !== 'function') {
      throw new TypeError('q[3].call is not a function');
    }
    return fn.call(self, args[0]);
  }
  if (fn === null || fn === undefined || typeof fn.apply !== 'function') {
    throw new TypeError('q[3].apply is not a function');
  }
  return fn.apply(self, args);
}

/** Applies one group's prop list to a match (02 §4). */
function applyProps(target, props, match) {
  let k = 0;
  for (let p = 0; p < props.length; p++) {
    const cap = match[++k];
    const q = props[p];
    if (typeof q === 'object' && q.length > 0) {
      if (q.length === 2) {
        target[q[0]] = typeof q[1] === 'function' ? q[1].call(target, cap) : q[1];
      } else if (q.length === 3) {
        if (typeof q[1] === 'function' && !(q[1].exec && q[1].test)) {
          target[q[0]] = cap ? q[1].call(target, cap, q[2]) : undefined;
        } else {
          target[q[0]] = cap ? cap.replace(q[1], q[2]) : undefined;
        }
      } else if (q.length === 4) {
        target[q[0]] = cap ? callWith(q[3], 'call', target, [cap.replace(q[1], q[2])]) : undefined;
      } else if (q.length > 4) {
        target[q[0]] = cap
          ? callWith(q[3], 'apply', target, [cap.replace(q[1], q[2])].concat(q.slice(4)))
          : undefined;
      }
    } else {
      target[q] = cap ? cap : undefined;
    }
  }
}

/**
 * Resolves one component of `str` into `target`: the caller's groups and built-in markers in
 * precedence order, then the engine's own rules (`engine.match(str, comp, source, target)` with
 * source -1). Returns true when a caller-supplied group decided (the post-steps are then the
 * caller's business), false when the engine did.
 */
function resolve(str, comp, seq, target, engine) {
  if (typeof str !== 'string' || str === '') return false;
  for (let i = 0; i < seq.length; i += 2) {
    const regex = seq[i];
    const marker = markerOf(regex);
    if (marker !== undefined) {
      if (engine.match(str, marker.comp, marker.ext, target)) return marker.comp !== comp;
      continue;
    }
    let j = 0;
    while (j < regex.length) {
      const re = regex[j];
      if (!re) break;
      j++;
      if (typeof re.exec !== 'function') throw new TypeError('regex[(j++)].exec is not a function');
      const m = re.exec(str);
      if (m) {
        applyProps(target, seq[i + 1], m);
        return true;
      }
    }
  }
  engine.match(str, comp, -1, target);
  return false;
}

module.exports = { isExt, extend, resolve, NO_EXTENSIONS };
