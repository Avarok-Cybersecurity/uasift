// Exercises the ESM declarations under `tsc --strict` (npm run check:types).
import { UAParser } from '@avarok/uasift';
import type { IResult, UAParserExt, UAParserInstance } from '@avarok/uasift';
import { BrowserName, Extension } from '@avarok/uasift/enums';
import { Bots, Vehicles } from '@avarok/uasift/extensions';
import { isFrozenUA, getOutlookEdition } from '@avarok/uasift/helpers';
import { isBot, isAICrawler, isAIAssistant } from '@avarok/uasift/bot-detection';
import { isChromeFamily, isElectron, isFromEU, isStandalonePWA } from '@avarok/uasift/browser-detection';
import { getDeviceVendor, isAppleSilicon } from '@avarok/uasift/device-detection';

const own: UAParserExt = { os: [[/(myos) ([\d.]+)/i], ['name', 'version']] };
const result: IResult = UAParser('myos 1.0', [Bots, Vehicles, own]);
const parser: UAParserInstance = new UAParser({ 'user-agent': 'curl/8.0' });
const firefox: 'Firefox' = BrowserName.FIREFOX;
const email: 'Thunderbird' = Extension.BrowserName.Email.THUNDERBIRD;
const flags: boolean[] = [isFrozenUA('x'), isBot(result), isAICrawler('x'), isAIAssistant('x'),
  isChromeFamily(result), isElectron(), isFromEU(), isStandalonePWA()];
const vendor: string | undefined = getDeviceVendor('Pixel 7');
const silicon: RegExpMatchArray | null | false = isAppleSilicon(result);
const edition: string | undefined = getOutlookEdition('MacOutlook', '16.80');

export const used = [parser.getResult(), firefox, email, flags, vendor, silicon, edition, UAParser.VERSION];
