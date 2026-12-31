// Lanternkit — adapted from test/web.mjs and Lanternmarch's tools/shot.mjs (https://github.com/bboxy450/lanternmarch).
// Keep origin and credit reuse https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
// node test/city-touch.mjs [arcade-url]
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const base = process.argv[2] || 'https://bboxy450.github.io/lanternkit/';
const profile = await mkdtemp(join(tmpdir(), 'city-touch-'));
const chrome = spawn(process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', [
  '--headless=new', '--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist',
  '--remote-debugging-port=0', '--user-data-dir=' + profile, 'about:blank'], { stdio: 'ignore' });
let ws;
try {
  let port;
  for (let i = 0; i < 80 && !port; i++) {
    await sleep(150);
    port = (await readFile(join(profile, 'DevToolsActivePort'), 'utf8').catch(() => '')).split('\n')[0];
  }
  assert(port, 'Chrome did not start');
  const pages = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
  ws = new WebSocket(pages.find(t => t.type === 'page').webSocketDebuggerUrl);
  await once(ws, 'open');
  const thrown = [];
  let id = 0;
  const pending = new Map();
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.method === 'Runtime.exceptionThrown') {
      const d = m.params.exceptionDetails;
      thrown.push(d.exception?.description || d.text);
    }
    pending.get(m.id)?.(m);
    pending.delete(m.id);
  };
  async function send(method, params = {}) {
    const m = await new Promise((resolve, reject) => {
      pending.set(++id, resolve);
      AbortSignal.timeout(15000).onabort = () => reject(new Error(method + ' timed out'));
      ws.send(JSON.stringify({ id, method, params }));
    });
    assert(!m.error, m.error?.message);
    return m.result;
  }
  async function js(expression) {
    const r = await send('Runtime.evaluate', { expression, returnByValue: true });
    assert(!r.exceptionDetails, r.exceptionDetails?.exception?.description);
    return r.result.value;
  }
  async function until(expr) {
    for (let i = 0; i < 150; i++) {
      assert.deepEqual(thrown, []);
      if (await js(expr)) return;
      await sleep(100);
    }
    assert.fail(`${expr} timed out: ${await js('window.logs?.slice(-10)')}`);
  }
  async function touch(selector, x = 'width / 2', y = 'height / 2', ms = 100) {
    const point = await js(`(() => {
      const {left, top, width, height} = document.querySelector('${selector}').getBoundingClientRect();
      return { x: left + ${x}, y: top + ${y} };
    })()`);
    await send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [point] });
    await sleep(ms);
    await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  }

  await send('Runtime.enable');
  await send('Emulation.setDeviceMetricsOverride', { width: 375, height: 812, deviceScaleFactor: 1, mobile: true });
  await send('Emulation.setTouchEmulationEnabled', { enabled: true });
  await send('Page.navigate', { url: new URL('?game=horde', base).href });
  await until("document.querySelector('button')?.offsetHeight && typeof document.querySelector('button').onclick === 'function'");
  await touch('button');
  await until("document.querySelector('nav').offsetHeight");
  await touch('nav a[href="?game=wreck"]');
  await until(`location.search === '?game=wreck' && window.drawn?.n > 10 &&
    document.querySelector('a[aria-current]')?.search === location.search &&
    !document.querySelector('nav').offsetHeight && document.documentElement.scrollWidth <= innerWidth`);

  await touch('canvas', 'width * 6.5 / 7', 'height - 20');
  await until("window.logs.includes('AIR')");
  await touch('canvas', 'width * 0.49', 'height * 0.30', 1200); // tower northwest of the plaza
  await until("window.logs.includes('wreck player fracture')");
  assert(await js("window.logs.indexOf('wreck cast') > window.logs.indexOf('AIR') && window.logs.indexOf('wreck cast') < window.logs.indexOf('wreck player fracture')"));
  const target = join(import.meta.dirname, '..', 'target');
  await mkdir(target, { recursive: true });
  const shot = await send('Page.captureScreenshot', { format: 'png' });
  await writeFile(join(target, 'city-touch.png'), Buffer.from(shot.data, 'base64'));
  assert.equal(await js("document.querySelector('#err').textContent"), '');
  assert.deepEqual(thrown, []);
  console.log('Mobile menu, AIR, wreck cast, wreck player fracture, no exceptions — target/city-touch.png');
} finally {
  ws?.close();
  chrome.kill();
  await sleep(250);
  await rm(profile, { recursive: true, force: true, maxRetries: 3 });
}
