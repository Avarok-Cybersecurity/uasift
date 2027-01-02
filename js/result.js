'use strict';
// The result objects (spec 01 §4). Each component is an `IData` whose own enumerable keys are
// its interface keys, always present, in order; the methods sit on one prototype level and are
// enumerable, in the order `for...in` shows them. The parse context (UA, headers, extensions)
// rides in a private field, so no extra key is observable.

const methods = require('./result-methods.js');

let readBrowser;
let readCpu;
let readDevice;
let readEngine;
let readOs;
let readResult;

const BrowserData = class IData {
  #ctx;
  constructor(ctx, name, version, major, type) {
    this.#ctx = ctx;
    this.name = name;
    this.version = version;
    this.major = major;
    this.type = type;
  }
  static { readBrowser = (o) => (#ctx in o ? o.#ctx : undefined); }
};

const CpuData = class IData {
  #ctx;
  constructor(ctx, architecture) {
    this.#ctx = ctx;
    this.architecture = architecture;
  }
  static { readCpu = (o) => (#ctx in o ? o.#ctx : undefined); }
};

const DeviceData = class IData {
  #ctx;
  constructor(ctx, type, model, vendor) {
    this.#ctx = ctx;
    this.type = type;
    this.model = model;
    this.vendor = vendor;
  }
  static { readDevice = (o) => (#ctx in o ? o.#ctx : undefined); }
};

const EngineData = class IData {
  #ctx;
  constructor(ctx, name, version) {
    this.#ctx = ctx;
    this.name = name;
    this.version = version;
  }
  static { readEngine = (o) => (#ctx in o ? o.#ctx : undefined); }
};

const OsData = class IData {
  #ctx;
  constructor(ctx, name, version) {
    this.#ctx = ctx;
    this.name = name;
    this.version = version;
  }
  static { readOs = (o) => (#ctx in o ? o.#ctx : undefined); }
};

const ResultData = class IData {
  #ctx;
  constructor(ctx, ua, browser, cpu, device, engine, os) {
    this.#ctx = ctx;
    this.ua = ua;
    this.browser = browser;
    this.cpu = cpu;
    this.device = device;
    this.engine = engine;
    this.os = os;
  }
  static { readResult = (o) => (#ctx in o ? o.#ctx : undefined); }
};

methods.install(ResultData.prototype, 'result', readResult);
methods.install(BrowserData.prototype, 'browser', readBrowser);
methods.install(CpuData.prototype, 'cpu', readCpu);
methods.install(DeviceData.prototype, 'device', readDevice);
methods.install(EngineData.prototype, 'engine', readEngine);
methods.install(OsData.prototype, 'os', readOs);

const CLASSES = {
  browser: BrowserData,
  cpu: CpuData,
  device: DeviceData,
  engine: EngineData,
  os: OsData,
};

/** A component object with every key undefined, ready for a regex map to fill. */
function emptyComponent(comp, ctx) {
  return new CLASSES[comp](ctx);
}

module.exports = {
  BrowserData,
  CpuData,
  DeviceData,
  EngineData,
  OsData,
  ResultData,
  emptyComponent,
};
