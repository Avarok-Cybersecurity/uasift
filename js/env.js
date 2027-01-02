'use strict';
// Every read of the host environment lives here (SBIO): the rest of js/ is pure and receives
// what it needs from these probes. Like 2.0.11, the parser takes `window.navigator` and its
// `userAgentData` once, when the package loads; the fields of that navigator, and everything the
// detection functions read, are read when called.

const NAVIGATOR = typeof window !== 'undefined' && window ? window.navigator : undefined;
const USER_AGENT_DATA = NAVIGATOR ? NAVIGATOR.userAgentData : undefined;

function windowNavigator() {
  return NAVIGATOR || undefined;
}

function userAgentData() {
  return USER_AGENT_DATA || undefined;
}

function isHeadersInstance(value) {
  return typeof Headers === 'function' && value instanceof Headers;
}

function hasWindow() {
  return typeof window !== 'undefined';
}

function hasElectronVersion() {
  return typeof process === 'object' && process !== null && !!process.versions &&
    typeof process.versions.electron !== 'undefined';
}

/** The three standalone signals, in order, each read only if the previous is falsy: the
 * display-mode media query, iOS `navigator.standalone`, a Trusted Web Activity referrer. */
function standaloneSignal() {
  const nav = window.navigator;
  return window.matchMedia('(display-mode: standalone)').matches ||
    (nav && nav.standalone) ||
    document.referrer.startsWith('android-app://');
}

/** The page's resolved time zone through `window.Intl`, or undefined without one. */
function windowTimeZone() {
  const intl = window.Intl;
  return intl && intl.DateTimeFormat && intl.DateTimeFormat().resolvedOptions().timeZone;
}

/** The unmasked WebGL renderer, or false without a window or when any step of reading it fails:
 * 2.0.11 answers false for every such failure (a thrown getContext included), so this probe
 * converts them; the value is returned as the page gives it. */
function webglRenderer() {
  if (!hasWindow()) return false;
  try {
    const canvas = document.createElement('canvas');
    const gl = canvas.getContext('webgl2') || canvas.getContext('webgl') ||
      canvas.getContext('experimental-webgl');
    return gl.getParameter(gl.getExtension('WEBGL_debug_renderer_info').UNMASKED_RENDERER_WEBGL);
  } catch {
    return false;
  }
}

module.exports = {
  windowNavigator,
  userAgentData,
  isHeadersInstance,
  hasWindow,
  hasElectronVersion,
  standaloneSignal,
  windowTimeZone,
  webglRenderer,
};
