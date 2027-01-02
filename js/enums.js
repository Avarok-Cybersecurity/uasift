'use strict';
// ua-parser-js/enums (spec 01 §9). The data is generated from the recorded 2.0.11 export by
// scripts/gen-types.mjs; every object is frozen and the six aliases are the same objects.

const data = require('./enums.json');

function deepFreeze(obj) {
  for (const value of Object.values(obj)) {
    if (typeof value === 'object' && value !== null) deepFreeze(value);
  }
  return Object.freeze(obj);
}

deepFreeze(data);

module.exports = {
  Browser: data.BrowserName,
  CPU: data.CPUArch,
  Device: data.DeviceType,
  Vendor: data.DeviceVendor,
  Engine: data.EngineName,
  OS: data.OSName,
  BrowserName: data.BrowserName,
  BrowserType: data.BrowserType,
  CPUArch: data.CPUArch,
  DeviceType: data.DeviceType,
  DeviceVendor: data.DeviceVendor,
  EngineName: data.EngineName,
  OSName: data.OSName,
  Extension: data.Extension,
};
