'use strict';
// spec 01 §3: how much of a user-agent value is parsed.

const UA_MAX_LENGTH = 500;

/** A string loses its leading white space and is cut to 500 UTF-16 units; any other value is
 * kept as it is. */
function normalise(ua) {
  if (typeof ua !== 'string') return ua;
  const trimmed = ua.trimStart();
  return trimmed.length > UA_MAX_LENGTH ? trimmed.slice(0, UA_MAX_LENGTH) : trimmed;
}

module.exports = { normalise };
