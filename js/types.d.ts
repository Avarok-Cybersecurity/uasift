// Shared declarations of the ua-parser-js 2.0.11 interface as uasift implements it, written from
// docs/spec/01-api.md, 02-extensions.md, 08-client-hints.md and 09-helpers-and-detection.md.

/** One prop entry of a regex map (spec 02 §4). */
export type UAParserProps =
  | string
  | [string, unknown]
  | [string, (this: Record<string, unknown>, match: string | undefined) => unknown]
  | [string, (this: Record<string, unknown>, match: string, arg: unknown) => unknown, unknown]
  | [string, RegExp | string, string]
  | [string, RegExp | string, string, (this: Record<string, unknown>, replaced: string) => unknown];

/** A flat list alternating regex lists and prop lists (spec 02 §1). */
export type RegexMap = Array<RegExp[] | UAParserProps[]>;

export interface UAParserExt {
  browser?: RegexMap;
  cpu?: RegexMap;
  device?: RegexMap;
  engine?: RegexMap;
  os?: RegexMap;
}

export type UAParserExtensions = UAParserExt | UAParserExt[];

/** A plain headers record or a WHATWG `Headers` instance (spec 01 §7). */
export type UAParserHeaders = Record<string, string | string[] | undefined> | Headers;

export interface IData<T> {
  /** spec 01 §4.2. */
  is(value?: string | null): boolean;
  /** spec 01 §4.1. */
  toString(): string;
  /** Synchronous without `navigator.userAgentData`; a Promise where it exists (spec 08). */
  withClientHints(): PromiseLike<T> | T;
  withFeatureCheck(): T;
  /** A synchronous shallow copy handed to `cb`, and returned (spec 01 §4.3). */
  then(cb: (data: T) => void): T;
  getItem(): UAItem;
}

export interface UAItem {
  itemType: string;
  ua: unknown;
  uaCH: unknown;
  rgxMap: unknown;
  data: unknown;
}

export interface IBrowser extends IData<IBrowser> {
  name?: string;
  version?: string;
  major?: string;
  type?: string;
}

export interface ICPU extends IData<ICPU> {
  architecture?: string;
}

export interface IDevice extends IData<IDevice> {
  type?: string;
  model?: string;
  vendor?: string;
}

export interface IEngine extends IData<IEngine> {
  name?: string;
  version?: string;
}

export interface IOS extends IData<IOS> {
  name?: string;
  version?: string;
}

export interface IResult {
  ua: string;
  browser: IBrowser;
  cpu: ICPU;
  device: IDevice;
  engine: IEngine;
  os: IOS;
  withClientHints(): PromiseLike<IResult> | IResult;
  withFeatureCheck(): IResult;
  then(cb: (data: IResult) => void): IResult;
  getItem(): UAItem;
}

export interface UAParserInstance {
  getBrowser(): IBrowser;
  getCPU(): ICPU;
  getDevice(): IDevice;
  getEngine(): IEngine;
  getOS(): IOS;
  getResult(): IResult;
  getUA(): string;
  setUA(ua: string): UAParserInstance;
  useExtension(extensions: UAParserExtensions): UAParserInstance;
}

export interface UAParserStatic {
  (uastring?: string, extensions?: UAParserExtensions, headers?: UAParserHeaders): IResult;
  (extensions?: UAParserExtensions, headers?: UAParserHeaders): IResult;
  (headers?: UAParserHeaders): IResult;
  new (uastring?: string, extensions?: UAParserExtensions, headers?: UAParserHeaders): UAParserInstance;
  new (extensions?: UAParserExtensions, headers?: UAParserHeaders): UAParserInstance;
  new (headers?: UAParserHeaders): UAParserInstance;
  readonly prototype: UAParserInstance;
  VERSION: string;
  BROWSER: { NAME: 'name'; VERSION: 'version'; MAJOR: 'major'; TYPE: 'type' };
  CPU: { ARCHITECTURE: 'architecture' };
  DEVICE: {
    MODEL: 'model'; VENDOR: 'vendor'; TYPE: 'type'; CONSOLE: 'console'; MOBILE: 'mobile';
    SMARTTV: 'smarttv'; TABLET: 'tablet'; WEARABLE: 'wearable'; EMBEDDED: 'embedded';
  };
  ENGINE: { NAME: 'name'; VERSION: 'version' };
  OS: { NAME: 'name'; VERSION: 'version' };
}

/** A UA string or a result object (spec 09 §1). */
export type ResultOrUA = string | IResult;
