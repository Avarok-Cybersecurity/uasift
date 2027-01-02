'use strict';
// The ten built-in extension objects (spec 02 §5), in export order, with the component keys each
// carries. Each component map is a real two-entry regex map whose regex list is a marker the
// interpreter in regexmap.js hands to engine.js, so the objects compose like any regex map
// (concatenation, `{browser: Bots.browser}`), while their rules run there.

const TABLE = [
  ['Bots', ['browser', 'os']],
  ['CLIs', ['browser']],
  ['Crawlers', ['browser']],
  ['ExtraDevices', ['device']],
  ['Emails', ['browser']],
  ['Fetchers', ['browser', 'os']],
  ['InApps', ['browser']],
  ['Libraries', ['browser']],
  ['MediaPlayers', ['browser']],
  ['Vehicles', ['device']],
];

const markers = new WeakMap();
const ids = new WeakMap();
const objects = {};

TABLE.forEach(([name, comps], ext) => {
  const object = {};
  for (const comp of comps) {
    const regexList = Object.freeze([]);
    markers.set(regexList, Object.freeze({ ext, comp }));
    object[comp] = Object.freeze([regexList, Object.freeze([])]);
  }
  ids.set(object, ext);
  objects[name] = Object.freeze(object);
});

/** The `{ext, comp}` a marker regex list stands for, or undefined for any other value. */
function markerOf(value) {
  return typeof value === 'object' && value !== null ? markers.get(value) : undefined;
}

/** The built-in id (export order) of one of the ten objects, or undefined. */
function builtinIdOf(value) {
  return typeof value === 'object' && value !== null ? ids.get(value) : undefined;
}

module.exports = { EXTENSIONS: Object.freeze(objects), markerOf, builtinIdOf };
