'use strict';
// ua-parser-js/bot-detection (spec 09 §2). The string forms are in detect.js; a
// result object is read as it is, so a plain object works too.

const detect = require('./detect.js');

function field(resultOrUA, key, test) {
  const value = resultOrUA.browser[key];
  return typeof value === 'string' && test(value);
}

function isBot(resultOrUA) {
  return typeof resultOrUA === 'string'
    ? detect.isBot(resultOrUA)
    : field(resultOrUA, 'type', detect.isBotType);
}

function isAICrawler(resultOrUA) {
  return typeof resultOrUA === 'string'
    ? detect.isAICrawler(resultOrUA)
    : field(resultOrUA, 'name', detect.isAICrawlerName);
}

function isAIAssistant(resultOrUA) {
  return typeof resultOrUA === 'string'
    ? detect.isAIAssistant(resultOrUA)
    : field(resultOrUA, 'name', detect.isAIAssistantName);
}

module.exports = { isAIAssistant, isAICrawler, isBot };
