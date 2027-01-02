// ua-parser-js (CommonJS entry): `require('@avarok/uasift')` is the UAParser function itself,
// which also carries itself as `.UAParser`.
import type * as T from './types.js';

declare const UAParser: T.UAParserStatic & { UAParser: T.UAParserStatic };

declare namespace UAParser {
  type IResult = T.IResult;
  type IBrowser = T.IBrowser;
  type ICPU = T.ICPU;
  type IDevice = T.IDevice;
  type IEngine = T.IEngine;
  type IOS = T.IOS;
  type IData<D> = T.IData<D>;
  type RegexMap = T.RegexMap;
  type UAParserProps = T.UAParserProps;
  type UAParserExt = T.UAParserExt;
  type UAParserExtensions = T.UAParserExtensions;
  type UAParserHeaders = T.UAParserHeaders;
  type UAParserInstance = T.UAParserInstance;
}

export = UAParser;
