'use strict';
// ua-parser-js/extensions: the ten built-in extension objects, in export order (spec 02 §5).

const { EXTENSIONS } = require('./extensions-table.js');

module.exports = {
  Bots: EXTENSIONS.Bots,
  CLIs: EXTENSIONS.CLIs,
  Crawlers: EXTENSIONS.Crawlers,
  ExtraDevices: EXTENSIONS.ExtraDevices,
  Emails: EXTENSIONS.Emails,
  Fetchers: EXTENSIONS.Fetchers,
  InApps: EXTENSIONS.InApps,
  Libraries: EXTENSIONS.Libraries,
  MediaPlayers: EXTENSIONS.MediaPlayers,
  Vehicles: EXTENSIONS.Vehicles,
};
