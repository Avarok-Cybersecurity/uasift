'use strict';
// ua-parser-js (CommonJS): the UAParser function, with its `UAParser` self-reference.

const { makeUAParser } = require('./parser.js');

module.exports = makeUAParser(true);
