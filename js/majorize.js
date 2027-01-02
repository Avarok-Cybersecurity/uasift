'use strict';
// spec 02 §4.1: `major` from `version`: its digits before the first dot.

function majorize(version) {
  if (typeof version !== 'string') return undefined;
  const dot = version.indexOf('.');
  const head = dot < 0 ? version : version.slice(0, dot);
  return /\D/.test(head) ? head.replace(/\D/g, '') : head;
}

module.exports = { majorize };
