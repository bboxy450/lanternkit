#!/usr/bin/env node
// Lanternkit — https://github.com/bboxy450/lanternkit Keep origin and credit reuse. https://github.com/bboxy450/lanternkit/blob/main/ATTRIBUTION.md
// The tool shape is adapted from Lanternmarch's tools/shot.mjs (https://github.com/bboxy450/lanternmarch).
//
// The web arcade in headless Chrome, with nobody at the keys: serve docs/ (or test a deployed URL), and for
// every game check that the browser runs the cartridge through bboxy450-wasm's web host, draws real frames,
// takes real key presses, and lets the built-in player play. Exit 0 only if all of it held and the page threw
// nothing.
//   node test/web.mjs [url]       screenshots go to target/web-<game>.png

import { createServer } from 'node:http';
import { readFile, mkdir } from 'node:fs/promises';
import { writeFileSync, rmSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import { extname, join, normalize } from 'node:path';

const root = join(import.meta.dirname, '..');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
let base = process.argv[2], server = null;
if (!base) {
  server = createServer(async (req, res) => {
    const path = normalize(decodeURIComponent(new URL(req.url, 'http://x').pathname)).replace(/^(\.\.[/\\])+/, '');
    try { const body = await readFile(join(root, 'docs', path === '/' ? 'index.html' : path)); res.writeHead(200, { 'content-type': TYPES[extname(path)] || 'text/html' }); res.end(body); }
    catch { res.writeHead(404); res.end('not found'); }
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  base = `http://127.0.0.1:${server.address().port}/`;
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const port = 9400 + Math.floor(Math.random() * 400);
const profile = join(tmpdir(), 'lanternkit-chrome-' + port);
const chrome = spawn(process.env.CHROME || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', [
  '--headless=new', '--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--force-device-scale-factor=1',
  '--window-size=1280,800', '--remote-debugging-port=' + port, '--user-data-dir=' + profile, 'about:blank'], { stdio: 'ignore' });
let ws = null;
for (let i = 0; i < 80 && !ws; i++) {
  await sleep(150);
  try { const page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page'); if (page) ws = new WebSocket(page.webSocketDebuggerUrl); } catch { /* starting */ }
}
await new Promise((r) => ws.addEventListener('open', r));
let id = 0, thrown = [];
const pending = new Map();
ws.addEventListener('message', (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
  else if (m.method === 'Runtime.exceptionThrown') { const d = m.params.exceptionDetails; thrown.push((d.exception?.description || d.text).slice(0, 600)); }
});
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const js = async (expression) => (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })).result.result?.value;
const until = async (expression, ms = 15000) => { for (let t = 0; t < ms; t += 100) { if (await js(expression)) return true; await sleep(100); } return false; };
const press = async (key) => { await send('Input.dispatchKeyEvent', { type: 'keyDown', key, text: key.length === 1 ? key : undefined }); await sleep(80); await send('Input.dispatchKeyEvent', { type: 'keyUp', key }); };
await send('Runtime.enable'); await send('Page.enable');
await mkdir(join(root, 'target'), { recursive: true });

let failures = 0;
const check = (ok, what) => { console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`); if (!ok) failures++; };
// For each game: manual keys, manual and autoplay log prefixes, and an optional autoplay key.
const GAMES = [
  ['lanterndelve2', ['Enter', '1'], 'begin ember', 'begin '],
  ['lanternmarch2', ['Enter', '1'], 'begin', 'battle '],
  ['tidekin'],
  ['wreck', [' '], 'wreck cast', 'wreck auto', 'p'],
  ['wickwarren', ['Enter'], 'The Ember wakes', 'Nobody rules: the Overseer'],
  ['horde', ['b'], 'pilot off', 'first blood'],
];
for (const [game, key, started, bot, botKey] of GAMES) {
  await send('Page.navigate', { url: `${base}?game=${game}` });
  check(await until('window.drawn && window.drawn.n > 30'), `${game}: the web host runs it and draws frames`);
  check(await js(`document.querySelector('a[aria-current]')?.search === '?game=${game}' && document.documentElement.scrollWidth <= innerWidth`), `${game}: selected and fits desktop`);
  const drawn = await js('JSON.stringify(window.drawn)');
  check(await js('window.drawn.boxes + window.drawn.rects > 50'), `${game}: a real picture (${drawn})`);
  if (key) {
    for (const k of key) { await press(k); await sleep(200); }
    check(await until(`window.logs.some((l) => l.startsWith(${JSON.stringify(started)}))`, 3000), `${game}: responds to input (${started})`);
    if (botKey) {
      await js('window.logs.length = 0');
      await press(botKey);
    } else await send('Page.reload'); // let the built-in player take over after three idle seconds
    check(await until(`window.logs.some((l) => l.startsWith(${JSON.stringify(bot)}))`, 20000), `${game}: the built-in player plays (${bot})`);
    if (game === 'wreck') {
      check(await until("window.logs.includes('wreck collapse')", 10000), 'wreck: autoplay displaces structure');
      await press('m');
      check(await until("window.logs.includes('wreck bonded')"), 'wreck: reattach loose bricks');
      await press('g');
      check(await until("window.logs.includes('wreck glue')"), 'wreck: adjust glue strength');
      await press('r');
      check(await until("window.logs.includes('wreck rebuilt')"), 'wreck: rebuild after collapse');
      await js('window.logs.length = 0');
      const [x,y] = await js(`(() => {
        const r = document.querySelector('canvas').getBoundingClientRect();
        return [r.left + r.width / 2 + 4.5 * r.height / 33, r.top + r.height * 0.402];
      })()`);
      await send('Input.dispatchMouseEvent', {type:'mousePressed', x, y, button:'left', clickCount:1, buttons:1});
      await sleep(1100);
      await send('Input.dispatchMouseEvent', {type:'mouseReleased', x, y, button:'left', clickCount:1});
      check(await until("window.logs.includes('wreck player fracture')", 4500), 'wreck: player fractures tower with pointer');
      check(await until("window.logs.includes('wreck landing fracture')", 9000), 'wreck: fallen tower splits on impact');
      check(await until("window.logs.includes('wreck five casters')", 8000), 'wreck: five NPCs have cast');
      check(await until("window.logs.includes('wreck idle auto')", 12000), 'wreck: idle pilot takes over');
      await press('7');
      check(await until("window.logs.includes('AIR') && window.logs.includes('wreck manual')"), 'wreck: air spell returns manual control');
      await press(' ');
      for (const district of ['PAINTED ROW','SUNSET','THE PIERS','OLD TOWN','DOWNTOWN']) {
        // Let the cartridge sample key release before the next press.
        const frame = await js('window.drawn.n');
        check(await until('window.drawn.n > '+(frame+1)), 'wreck: ready for '+district);
        await send('Input.dispatchKeyEvent', {type:'keyDown',key:'b',text:'b'});
        const down = await js('window.drawn.n');
        check(await until('window.drawn.n > '+down), 'wreck: sampled travel key');
        await send('Input.dispatchKeyEvent', {type:'keyUp',key:'b'});
        check(await until('window.logs.includes('+JSON.stringify(district)+')'), 'wreck: travel to '+district);
      }
      await press('2');
      await js('window.logs.length = 0');
      await press(' ');
      check(await until("window.logs.includes('wreck rail')"), 'wreck: fire water rail');
    }
    if (game === 'wickwarren') {
      check(await until(`window.logs.some(l => l.startsWith('Blueprint: Nest')) &&
        window.logs.some(l => l.includes('furnishes a nest')) &&
        window.logs.some(l => l.startsWith('Blueprint: Larder'))`, 40000),
        'wickwarren: Overseer finishes the nest and starts the larder');
    }
    await sleep(4000);
  } else await sleep(3000);
  const shot = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(join(root, 'target', `web-${game}.png`), Buffer.from(shot.result.data, 'base64'));
}
await send('Emulation.setDeviceMetricsOverride', { width: 375, height: 812, deviceScaleFactor: 1, mobile: true });
await js("document.querySelector('button').click()");
check(await js(`['lanterndelve','lanternmarch'].every(name =>
  [...document.links].some(a => a.href === 'https://bboxy450.github.io/' + name + '/'))`), 'original games link to their Play pages');
check(await js(`document.querySelectorAll('nav a').length === ${GAMES.length + 2} && [...document.links].every(a => {
  const r = a.getBoundingClientRect();
  return r.width && r.left >= 0 && r.right <= innerWidth && r.bottom <= innerHeight;
})`), 'phone: all game links visible');
writeFileSync(join(root, 'target', 'web-menu.png'), Buffer.from((await send('Page.captureScreenshot', { format: 'png' })).result.data, 'base64'));
for (const [game] of GAMES) {
  await js(`document.querySelector('a[href="?game=${game}"]').click()`);
  check(await until(`location.search === '?game=${game}' && window.drawn?.n > 15 && !document.querySelector('nav').offsetHeight`), `phone: ${game} opens and closes menu`);
  await js("document.querySelector('button').click()");
}
await send('Emulation.clearDeviceMetricsOverride');
// A game pad, scripted: the page's navigator.getGamepads hands back a pad we hold. Start opens the hero
// choice; the pointer is put on a card, the right stick nudges it, A takes the card.
await send('Page.navigate', { url: `${base}?game=lanterndelve2` });
check(await until('window.drawn && window.drawn.n > 30'), 'pad: lanterndelve2 runs');
await js(`window.pad = { connected: true, buttons: Array.from({ length: 17 }, () => ({ pressed: false, value: 0 })), axes: [0, 0, 0, 0] }; navigator.getGamepads = () => [window.pad]; true`);
const hold = async (n, ms = 150) => { await js(`window.pad.buttons[${n}].pressed = true`); await sleep(ms); await js(`window.pad.buttons[${n}].pressed = false`); await sleep(150); };
await hold(9);
const card = await js(`(() => { const r = document.getElementById('screen').getBoundingClientRect(), cw = Math.min(232, Math.floor((r.width - 134) / 4)); return [r.left + r.width / 2 - 7 - cw / 2, r.top + r.height / 2]; })()`);
await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: card[0], y: card[1] });
await js('window.pad.axes = [0, 0, 0.3, 0.3]'); await sleep(100); await js('window.pad.axes = [0, 0, 0, 0]');
writeFileSync(join(root, 'target', 'web-pad.png'), Buffer.from((await send('Page.captureScreenshot', { format: 'png' })).result.data, 'base64'));
await hold(0);
check(await until(`window.logs.some((l) => l.startsWith('begin tide '))`, 3000), 'pad: Start, the stick and A take the second hero (begin tide)');
check(thrown.length === 0, `no exceptions${thrown.length ? ': ' + thrown.join(' | ') : ''}`);
ws.close(); chrome.kill(); server?.close(); await sleep(200);
try { rmSync(profile, { recursive: true, force: true }); } catch { /* best effort */ }
console.log(failures ? `${failures} failed` : 'all passed');
process.exit(failures ? 1 : 0);
