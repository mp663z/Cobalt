#!/usr/bin/env node
// Cross-check a fixture against real Chrome.
//
//   node tools/chrome-probe.mjs <file.html> [width] [fills|rects] [--zero-margin] [--select "#a,#b"]
//   node tools/chrome-probe.mjs <file.html> [width] --screenshot out.png
//
// `fills` prints every element with a non-transparent background as
//   [x, y, width, height, 0xRRGGBB, tag, text, fontSize, fontFamily]
// `rects` prints the border box of every element with an id as [id, x, y, width, height].
//
// Why this exists: when a test expectation and the engine disagree, the argument about which is right
// costs more than the measurement. Chrome is the source of truth for layout numbers in this project,
// so a disagreement is one run. Two findings that came out of it: the nested-row case where neither
// the test nor the engine had the right form x (Chrome 68, engine 72, old expectation 80 - the 4px
// was the character-advance model, not the row), and the unshrinkable nested-flex row where the
// engine stacks and Chrome overflows on one line.
//
// No packages: headless Chrome over the DevTools protocol from node's built-in WebSocket (node 22+).
import { spawn } from 'node:child_process';
import { resolve } from 'node:path';

const argv = process.argv.slice(2);
const positional = argv.filter((a) => !a.startsWith('--'));
const flags = new Set(argv.filter((a) => a.startsWith('--')));
const selectIndex = argv.indexOf('--select');
const select = selectIndex >= 0 ? argv[selectIndex + 1] : '[id]';
const [file, widthArg, modeArg] = positional;
if (!file) {
  console.error('usage: node tools/chrome-probe.mjs <file.html> [width] [fills|rects] [--zero-margin] [--select CSS]');
  process.exit(2);
}
const width = Number(widthArg || 600);
const mode = modeArg === 'rects' ? 'rects' : 'fills';
const port = 9333;

const chrome = spawn(
  process.env.CHROME || '/usr/bin/google-chrome',
  // A scrollbar takes 15px of the layout width, so the device comparison (which lays out at the full
  // width and masks the scrollbar columns) needs Chrome to HAVE one: pass --scrollbars. Without the
  // flag the capture hides it and the two layouts differ by the scrollbar width.
  ['--headless=new', '--no-sandbox', '--disable-gpu', ...(argv.includes('--scrollbars') ? [] : ['--hide-scrollbars']),
    `--remote-debugging-port=${port}`, `--window-size=${width},900`, 'about:blank'],
  { stdio: ['ignore', 'ignore', 'pipe'] },
);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let wsUrl = null;
for (let attempt = 0; attempt < 60 && !wsUrl; attempt++) {
  await sleep(200);
  try {
    const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    wsUrl = targets.find((t) => t.type === 'page')?.webSocketDebuggerUrl ?? null;
  } catch {}
}
if (!wsUrl) {
  console.error('chrome did not expose a devtools target');
  chrome.kill();
  process.exit(1);
}

const ws = new WebSocket(wsUrl);
await new Promise((resolve) => ws.addEventListener('open', resolve));
let nextId = 0;
const pending = new Map();
ws.addEventListener('message', (event) => {
  const message = JSON.parse(event.data);
  const resolve = pending.get(message.id);
  if (resolve) { pending.delete(message.id); resolve(message); }
});
const send = (method, params = {}) =>
  new Promise((resolve) => { const id = ++nextId; pending.set(id, resolve); ws.send(JSON.stringify({ id, method, params })); });

await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: false });
// Absolute, so a relative fixture path from the repo root is not read as file://tools/...
await send('Page.navigate', { url: `file://${resolve(file)}` });
await sleep(600);
if (flags.has('--zero-margin')) {
  await send('Runtime.evaluate', {
    expression: 'document.documentElement.style.margin=0;document.body.style.margin=0;void 0',
  });
  await sleep(100);
}

const expression = mode === 'fills'
  ? `(() => {
      const out = [];
      for (const element of document.querySelectorAll('*')) {
        const style = getComputedStyle(element);
        const match = style.backgroundColor.match(/rgba?\\(([^)]+)\\)/);
        if (!match) continue;
        const parts = match[1].split(',').map(Number);
        if (parts.length > 3 && parts[3] === 0) continue;
        const rect = element.getBoundingClientRect();
        if (rect.width === 0 || rect.height === 0) continue;
        const color = ((parts[0] & 255) << 16) | ((parts[1] & 255) << 8) | (parts[2] & 255);
        out.push([Math.round(rect.x), Math.round(rect.y), Math.round(rect.width), Math.round(rect.height),
          color, element.tagName.toLowerCase(), (element.textContent || '').trim().slice(0, 12),
          style.fontSize, style.fontFamily.split(',')[0]]);
      }
      return out;
    })()`
  : `(() => {
      const out = [];
      for (const element of document.querySelectorAll(${JSON.stringify(select)})) {
        const rect = element.getBoundingClientRect();
        out.push([element.id || element.tagName.toLowerCase(), Math.round(rect.x), Math.round(rect.y),
          Math.round(rect.width), Math.round(rect.height)]);
      }
      return out;
    })()`;

const shotIndex = argv.indexOf('--screenshot');
if (shotIndex >= 0) {
  // The Chrome half of a pixel comparison: a full-page PNG at the probe width, which the engine's
  // own raster is compared against with /downloads/pdiff.py.
  const path = argv[shotIndex + 1];
  const shot = await send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: true });
  const data = shot.result?.data;
  if (!data) {
    console.error('screenshot failed: ' + JSON.stringify(shot));
    process.exitCode = 1;
  } else {
    const { writeFileSync } = await import('node:fs');
    writeFileSync(path, Buffer.from(data, 'base64'));
    console.log(JSON.stringify(['screenshot', path, width]));
  }
  ws.close();
  chrome.kill();
  process.exit();
}

const response = await send('Runtime.evaluate', { expression, returnByValue: true });
const value = response.result?.result?.value;
if (value === undefined) {
  console.error(JSON.stringify(response, null, 1));
  process.exitCode = 1;
} else {
  for (const row of value) console.log(JSON.stringify(row));
  if (flags.has('--json')) console.log(JSON.stringify(value));
}
ws.close();
chrome.kill();
