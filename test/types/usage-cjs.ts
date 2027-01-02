// Exercises every CommonJS declaration under `tsc --strict` (npm run check:types).
import UAParser = require('@avarok/uasift');
import enums = require('@avarok/uasift/enums');
import extensions = require('@avarok/uasift/extensions');
import helpers = require('@avarok/uasift/helpers');
import bots = require('@avarok/uasift/bot-detection');
import browsers = require('@avarok/uasift/browser-detection');
import devices = require('@avarok/uasift/device-detection');

const ua = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0 Safari/537.36';
const headers: UAParser.UAParserHeaders = { 'user-agent': ua, 'sec-ch-ua-mobile': '?0' };
const own: UAParser.UAParserExt = {
  browser: [[/(zz)\/([\w.]+)/i], ['name', 'version', ['type', 'custom']]],
  device: [[/(qq)/i], [['vendor', (s: string | undefined) => s?.toUpperCase()]]],
};

const r1: UAParser.IResult = UAParser(ua);
const r2: UAParser.IResult = UAParser(ua, [extensions.Bots, own], headers);
const r3: UAParser.IResult = UAParser(headers);
const r4: UAParser.IResult = UAParser(extensions.CLIs, headers);
const p: UAParser.UAParserInstance = new UAParser(ua, extensions.Crawlers);
const q = new UAParser.UAParser(headers).setUA(ua).useExtension([extensions.Emails]);

const b: UAParser.IBrowser = p.getBrowser();
const c: UAParser.ICPU = p.getCPU();
const d: UAParser.IDevice = p.getDevice();
const e: UAParser.IEngine = p.getEngine();
const o: UAParser.IOS = p.getOS();
const s: string = q.getUA();
const name: string | undefined = b.name;
const isChrome: boolean = b.is('chrome') && c.is(undefined) && d.is(null) && e.is('blink');
const text: string = o.toString();
const copy: UAParser.IBrowser = b.then((x) => x.name);
const refined = r1.withClientHints();
const checked: UAParser.IResult = r1.withFeatureCheck();
const item = r1.getItem().itemType;

const version: string = UAParser.VERSION;
const keys: string[] = [UAParser.BROWSER.NAME, UAParser.CPU.ARCHITECTURE, UAParser.DEVICE.MOBILE,
  UAParser.ENGINE.VERSION, UAParser.OS.NAME];

const chrome: 'Chrome' = enums.BrowserName.CHROME;
const same: typeof enums.BrowserName = enums.Browser;
const arm: 'arm64' = enums.CPUArch.ARM_64;
const curl: 'curl' = enums.Extension.BrowserName.CLI.CURL;
const tesla: 'Tesla' = enums.Extension.DeviceVendor.Vehicle.TESLA;
const all = [enums.CPU, enums.Device, enums.Vendor, enums.Engine, enums.OS, enums.BrowserType,
  enums.DeviceType, enums.DeviceVendor, enums.EngineName, enums.OSName];

const exts: Readonly<UAParser.UAParserExt>[] = [extensions.Bots, extensions.CLIs,
  extensions.Crawlers, extensions.ExtraDevices, extensions.Emails, extensions.Fetchers,
  extensions.InApps, extensions.Libraries, extensions.MediaPlayers, extensions.Vehicles];

const flags: boolean[] = [helpers.isAIBot(ua), helpers.isBot(r1), helpers.isChromeFamily(ua),
  helpers.isElectron(), helpers.isFromEU(), helpers.isFrozenUA(ua), helpers.isStandalonePWA(),
  bots.isAIAssistant(ua), bots.isAICrawler(r1), bots.isBot(ua), browsers.isChromeFamily(r1),
  browsers.isElectron(), browsers.isFromEU(), browsers.isStandalonePWA()];
const vendor: string | undefined = devices.getDeviceVendor('SM-G991B') ?? helpers.getDeviceVendor('x');
const silicon: RegExpMatchArray | null | false = devices.isAppleSilicon(ua) || helpers.isAppleSilicon(r1);
const edition: string | undefined = helpers.getOutlookEdition('Microsoft Outlook', '16.0.17126');

export const used = [r2, r3, r4, s, name, isChrome, text, copy, refined, checked, item, version,
  keys, chrome, same, arm, curl, tesla, all, exts, flags, vendor, silicon, edition];
