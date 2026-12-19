// Wolfgang's office: the scene, the conversation and the panels.
// Talks to Rust through Tauri (or to mock.js when opened in a normal browser).
'use strict';

const T = window.__TAURI__;
const api = T
  ? {
      invoke: (cmd, args) => T.core.invoke(cmd, args),
      listen: (ev, f) => T.event.listen(ev, e => f(e.payload)),
      onDrop: f => T.webview.getCurrentWebview().onDragDropEvent(e => f(e.payload)),
    }
  : window.WolfgangMock;

const $ = id => document.getElementById(id);

// Errors are reported to Rust once the UI is up (logged; WOLFGANG_SELFTEST=1 exits on them).
const uiErrors = [];
addEventListener('error', e => uiErrors.push(`${e.message} (${e.filename?.split('/').pop()}:${e.lineno})`));
addEventListener('unhandledrejection', e => uiErrors.push(`unhandled: ${e.reason}`));
const sleep = ms => new Promise(r => setTimeout(r, ms));
// Typewriter: a comfortable pace for short lines, but a whole bubble never takes
// much longer than TYPE_BUDGET_MS (long texts like the summary simply type faster).
const TYPE_MS = 22;
const TYPE_MIN_MS = 6;
const TYPE_BUDGET_MS = 1800;

let SCENE, IMG = {}, UI;
let CHARACTER = { key: 'wolfgang', name: 'Wolfgang' }; // who this app is: Wolfgang, Ully or Burgunde
const named = text => text.replaceAll('{name}', CHARACTER.name);
let scale = 4;
let mode = 'idle';          // idle | talk | work | panel | check (looking at a URL) | report (its printout)
let token = 0;              // bumps on every new view; stale async work checks it
let typing = null;          // { finish() } while the typewriter runs
let choices = [], sel = 0;  // current answers: [{ label, current, small, run }]
let hover = null;
let normal = false;         // „Normaler Modus“: normal.js runs the window, none of the office
let news = null;            // what's new since the last update (changelog.json), until answered
let nameQuestion = null;    // „Wie darf ich dich nennen?“ ({ lines, max_len }), once per start until answered

/* ── Loading ───────────────────────────────────────────────────────────── */

const load = src => new Promise((ok, err) => { const i = new Image(); i.onload = () => ok(i); i.onerror = err; i.src = src; });

async function init() {
  try { CHARACTER = await api.invoke('character'); } catch { /* keep Wolfgang */ }
  document.title = CHARACTER.name;
  // Normal mode: no office at all. (In a browser: `?normal`.)
  const prefs = await api.invoke('app_prefs').catch(() => ({}));
  if (prefs.normal_mode) {
    normal = true;
    $('stage').remove();
    return Normal.start({ api, tauri: !!T, character: CHARACTER, errors: uiErrors });
  }
  SCENE = await (await fetch('pixel/scene.json')).json();
  // This character's office, desk sprite and portraits (Wolfgang's stand in for what's missing).
  const art = SCENE.characters[CHARACTER.key] || SCENE.characters.wolfgang;
  Object.assign(SCENE, { background: art.background, wolfgang: art.desk, portraits: art.portraits });
  const files = [...new Set([SCENE.background, SCENE.wolfgang.sheet, SCENE.ui.sheet, SCENE.wilma.sheet, ...Object.values(SCENE.portraits)])];
  for (const f of files) IMG[f] = await load('pixel/' + f);
  UI = SCENE.ui.frames;

  try { Sound.enabled = (await api.invoke('settings')).sound; } catch { /* keep default */ }

  // Preview in a browser: `?wilma` makes her wake up right away.
  Wilma.init(SCENE, performance.now(), !T && new URLSearchParams(location.search).has('wilma') ? 300 : null);
  fit();
  addEventListener('resize', fit);
  document.fonts?.ready.then(restyle);
  requestAnimationFrame(tick);

  api.onDrop(onDrop);
  // Files dropped on the Dock icon: Rust keeps them until we ask (also covers app launch).
  const takePending = async () => { const p = await api.invoke('take_pending'); if (p.length) dropFiles(p); };
  api.listen('files-opened', takePending);
  api.listen('progress', onProgress);
  api.listen('finished', onFinished);
  api.listen('failed', msg => { mode = 'talk'; play('idle'); oops(msg); });
  api.listen('update-progress', onUpdateProgress);
  api.listen('transcription-progress', onAddonProgress);
  api.listen('transcription-done', onAddonDone);

  setupStage();
  $('help').onclick = () => { Sound.confirm(); openPanel('help'); };
  news = await api.invoke('news_pending', { mode: 'office' }).catch(() => null);
  nameQuestion = await api.invoke('name_question').catch(() => null);
  // Left open overnight: the first greeting of the day comes when the window is used again.
  addEventListener('focus', greetIfNewDay);
  goIdle({ welcome: true }); // trophies reached elsewhere (normal mode, the command line, oton) come now
  startIntro();
  if (T) takePending();
  if (T) setTimeout(() => api.invoke('frontend_ready', { errors: uiErrors, scale }), 1500);
  setTimeout(checkUpdate, 2500);

  // Demo hooks for looking at the UI in a browser (mock.js).
  const q = new URLSearchParams(location.search);
  if (!T && q.has('demo')) dropFiles(['/demo/' + q.get('demo')]);
  if (!T && q.has('panel')) openPanel(q.get('panel'));
  if (!T && q.has('check')) setTimeout(() => checkUrl('example.com'), 600);
  if (!T && q.get('update') === 'install') setTimeout(installUpdate, 3500);
}

/* ── Scaling and pixel frames ──────────────────────────────────────────── */

function fit() {
  scale = Math.max(1, Math.floor(Math.min(innerWidth / 320, innerHeight / 180)));
  document.documentElement.style.setProperty('--scale', scale);
  restyle();
}

const pieces = {};
function piece(name) {
  if (!pieces[name]) {
    const f = UI[name], c = document.createElement('canvas');
    c.width = f.w; c.height = f.h;
    c.getContext('2d').drawImage(IMG[SCENE.ui.sheet], f.x, f.y, f.w, f.h, 0, 0, f.w, f.h);
    pieces[name] = c.toDataURL();
  }
  return pieces[name];
}

function nine(el, name) {
  const s = UI[name].slice;
  el.style.borderImage = `url(${piece(name)}) ${s} fill / ${s * scale}px stretch`;
  el.style.borderWidth = `${s * scale}px`;
}

function restyle() {
  if (!UI) return;
  nine($('say'), 'bubble');
  nine($('portrait'), 'portrait-frame');
  nine($('panel'), 'panel');
  nine($('help'), 'answer-hover');
  document.querySelectorAll('.answer').forEach((a, i) => nine(a, i === sel && !a.classList.contains('input') ? 'answer-hover' : 'answer'));
  document.querySelectorAll('.btn').forEach(b => nine(b, b.classList.contains('on') ? 'button-on' : 'button'));
  document.querySelectorAll('.cursor').forEach(c => (c.style.backgroundImage = `url(${piece('cursor')})`));
  markPanelFocus();
  placeTail();
  placePrintout();
}

function placeTail() {
  const t = $('tail'), say = $('say');
  t.hidden = say.hidden || mode === 'report'; // the printout lies over Wolfgang
  if (say.hidden) return;
  t.style.backgroundImage = `url(${piece('tail')})`;
  t.style.left = `${(SCENE.speaker[0] - 5) * scale}px`;
  t.style.top = `${say.offsetTop + say.offsetHeight - 2 * scale}px`;
}

/* ── Wolfgang's animation ──────────────────────────────────────────────── */

let anim = 'idle', step = 0, stepAt = 0, animTimer = null;

function play(name, ms, then = 'idle') {
  if (!SCENE.wolfgang.animations[name]) return;
  anim = name; step = 0; stepAt = performance.now();
  clearTimeout(animTimer);
  if (ms) animTimer = setTimeout(() => play(then), ms);
}

function tick(now) {
  const ctx = $('scene').getContext('2d');
  ctx.imageSmoothingEnabled = false;
  const W = SCENE.wolfgang, steps = W.animations[anim];
  while (steps[step][1] > 0 && now - stepAt > steps[step][1]) {
    stepAt += steps[step][1];
    step = (step + 1) % steps.length;
  }
  ctx.drawImage(IMG[SCENE.background], 0, 0);
  const f = W.frames[steps[step][0]];
  ctx.drawImage(IMG[W.sheet], f.x, f.y, f.w, f.h, W.origin[0], W.origin[1], f.w, f.h);
  Wilma.update(now);
  Wilma.draw(ctx, now);
  if (hover === 'wilma' || (hover && mode !== 'work')) {
    sparkle(ctx, hover === 'wilma' ? Wilma.box() : SCENE.hotspots[hover].rects[0], Math.floor(now / 260));
  }
  drawIntro(ctx, now);
  requestAnimationFrame(tick);
}

/** The sparkle at the top-right corner of a rect (frame `n` of its animation). */
function sparkle(ctx, r, n) {
  const sp = SCENE.ui.animations.sparkle, s = UI[sp[n % sp.length][0]];
  ctx.drawImage(IMG[SCENE.ui.sheet], s.x, s.y, s.w, s.h, r.x + r.w - 4, r.y - 4, s.w, s.h);
}

/* When the office opens, a snake of sparkles winds through everything clickable once:
   Wilma, the coffee, the clipboard, Wolfgang, the desk, the computer and last the bookcase
   (the trophy shelf). Each blinks three times, the shelf four; the next one joins every 700 ms.
   Not with „Bewegung reduzieren“. Chosen from research/sparkle-wave.html (variant H). */
const INTRO = { order: ['wilma', 'mug', 'clipboard', 'wolfgang', 'desk', 'computer', 'shelf'], step: 700, frame: 260 };
let introAt = null;

function startIntro() {
  if (!matchMedia('(prefers-reduced-motion: reduce)').matches) introAt = performance.now() + 800;
}

function drawIntro(ctx, now) {
  if (introAt === null || now < introAt) return;
  const t = now - introAt;
  let running = false;
  INTRO.order.forEach((key, i) => {
    const dt = t - i * INTRO.step, frames = (key === 'shelf' ? 4 : 3) * 2;
    if (dt < frames * INTRO.frame) running = true;
    if (dt < 0 || dt >= frames * INTRO.frame) return;
    const r = key === 'wilma' ? Wilma.box() : SCENE.hotspots[key]?.rects[0];
    if (r) sparkle(ctx, r, Math.floor(dt / INTRO.frame));
  });
  if (!running) introAt = null;
}

/* ── Wilma, the office cat ─────────────────────────────────────────────
   She lives under the desk in her cushion. Mostly she sleeps; now and then she
   wakes up, looks into the camera, sits up for a yawn, wanders along the floor in
   front of the desk, sits, washes, and goes back to bed. Clicking her gets a „mrrp“
   or „miau“. Her looks are in assets/pixel/src/wilma.sprite. */
const Wilma = (() => {
  const SPEED = 15; // scene pixels per second
  const reduced = matchMedia('(prefers-reduced-motion: reduce)').matches; // then she just sleeps
  const rnd = (a, b) => a + Math.random() * (b - a);
  let S, home, floor, last = 0;
  const st = { act: 'sleep', anim: 'sleep', step: 0, stepAt: 0, until: 0, x: 0, y: 0, face: 1, target: null, trips: 0, homeward: false, settle: false, twitch: 0 };

  const setAnim = (name, now) => { if (st.anim !== name) Object.assign(st, { anim: name, step: 0, stepAt: now }); };
  const inBed = () => Math.abs(st.x - home.x) < 0.5 && Math.abs(st.y - home.y) < 0.5;
  const sleep = (now, ms = rnd(60, 180) * 1000) => { st.act = 'sleep'; setAnim('sleep', now); st.until = now + ms; };
  const awake = (now, ms = rnd(4, 9) * 1000) => { st.act = 'awake'; setAnim('awake', now); st.until = now + ms; };
  const yawn = now => { st.act = 'yawn'; setAnim('yawn', now); st.until = now + S.animations.yawn.reduce((t, [, ms]) => t + ms, 0); };
  const sit = (now, ms = rnd(5, 12) * 1000) => { st.act = 'sit'; setAnim('sit', now); st.until = now + ms; };
  const wash = now => { st.act = 'wash'; setAnim('wash', now); st.until = now + 2700; };
  const walkTo = (now, x, y) => { st.act = 'walk'; st.target = { x, y }; st.face = x >= st.x ? 1 : -1; setAnim('walk', now); };
  const wander = now => walkTo(now, rnd(floor.x0, floor.x1), floor.y);
  const goHome = now => { st.homeward = true; walkTo(now, home.x, home.y); };

  // What comes after an activity.
  function next(now) {
    switch (st.act) {
      case 'sleep': return reduced ? sleep(now) : awake(now);
      case 'awake':
        if (st.settle) { st.settle = false; return sleep(now); }
        if (!inBed()) return sit(now);
        return Math.random() < 0.4 ? sleep(now) : yawn(now);
      case 'yawn': st.trips = 1 + Math.floor(rnd(0, 3)); return wander(now);
      case 'sit': return Math.random() < 0.4 ? wash(now) : --st.trips > 0 ? wander(now) : goHome(now);
      case 'wash': return sit(now, rnd(2, 5) * 1000);
      case 'walk':
        if (!st.homeward) return sit(now);
        st.homeward = false;
        st.face = 1;
        st.settle = true; // a last look around, then curl up
        return awake(now, rnd(2, 4) * 1000);
    }
  }

  function init(scene, now, firstNap) {
    S = scene.wilma;
    home = { x: S.origin[0], y: S.origin[1] };
    const [x0, x1, y] = scene.wilma_floor;
    floor = { x0, x1, y };
    Object.assign(st, { x: home.x, y: home.y });
    sleep(now, firstNap ?? rnd(20, 90) * 1000); // the first stroll comes soon after the app opens
    last = now;
  }

  function update(now) {
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    const steps = S.animations[st.anim];
    while (steps[st.step][1] > 0 && now - st.stepAt > steps[st.step][1]) {
      st.stepAt += steps[st.step][1];
      st.step = (st.step + 1) % steps.length;
    }
    if (st.act === 'sleep' && now > st.twitch && Math.random() < dt * 0.05) st.twitch = now + 350; // ear twitch
    if (st.act === 'walk') {
      const dx = st.target.x - st.x, dy = st.target.y - st.y, d = Math.hypot(dx, dy), go = SPEED * dt;
      if (d <= go) { Object.assign(st, st.target); next(now); }
      else { st.x += (dx / d) * go; st.y += (dy / d) * go; }
    } else if (now >= st.until) next(now);
  }

  function frameName(now) {
    if (st.act === 'sleep' && now < st.twitch) return 'sleepear';
    const steps = S.animations[st.anim];
    return steps[st.step][0];
  }

  /** Bottom centre at (x, y); side views are mirrored when she faces left. */
  function put(ctx, name, x, y, flip) {
    const f = S.frames[name], sheet = IMG[S.sheet];
    const dx = Math.round(x - f.w / 2), dy = Math.round(y - f.h);
    if (!flip) return ctx.drawImage(sheet, f.x, f.y, f.w, f.h, dx, dy, f.w, f.h);
    ctx.save();
    ctx.translate(dx + f.w, dy);
    ctx.scale(-1, 1);
    ctx.drawImage(sheet, f.x, f.y, f.w, f.h, 0, 0, f.w, f.h);
    ctx.restore();
  }

  // In her cushion she lies one row above the top of its front rim, which hides her lowest row.
  const bedLift = () => S.frames.bedfront.h - 1;

  function draw(ctx, now) {
    const name = frameName(now), side = st.anim === 'walk';
    put(ctx, 'bed', home.x, home.y);
    if (inBed()) {
      put(ctx, name, st.x, st.y - bedLift(), side && st.face < 0);
      put(ctx, 'bedfront', home.x, home.y);
    } else {
      put(ctx, 'bedfront', home.x, home.y);
      put(ctx, name, st.x, st.y, side && st.face < 0);
    }
  }

  /** Where she is right now (scene pixels), for hovering and clicking. */
  function box() {
    const f = S.frames[frameName(performance.now())];
    const lift = inBed() ? bedLift() : 0;
    return { x: st.x - f.w / 2, y: st.y - lift - f.h, w: f.w, h: f.h };
  }

  function hit(x, y) {
    const b = box();
    return x >= b.x && y >= b.y && x < b.x + b.w && y < b.y + b.h;
  }

  /** A pat: asleep she lifts her head with a „mrrp“, otherwise she sits down for a „miau“. */
  function pet() {
    const now = performance.now();
    if (st.act === 'sleep') { Sound.mrrp(); awake(now, 5000); st.settle = inBed(); return; }
    Sound.meow();
    if (st.act === 'walk') { st.homeward = false; st.trips = Math.max(st.trips, 1); }
    if (inBed()) awake(now, 4000);
    else sit(now, rnd(4, 7) * 1000);
  }

  const label = () => (st.act === 'sleep' ? 'Wilma schläft' : 'Wilma');
  return { init, update, draw, box, hit, pet, label };
})();

// Now and then, when nobody needs him, Wolfgang has a sip of coffee.
setInterval(() => { if (!normal && mode === 'idle' && anim === 'idle' && Math.random() < 0.35) { play('sip', 2300); Sound.sip(); } }, 20000);

/* ── Speaking ──────────────────────────────────────────────────────────── */

function setFace(mood) {
  if (!mood) { $('portrait').hidden = true; return; }
  const options = SCENE.moods[mood] || SCENE.moods.neutral;
  $('face').src = 'pixel/' + SCENE.portraits[options[Math.floor(Math.random() * options.length)]];
  $('portrait').hidden = false;
}

/** Shows lines in the bubble with a typewriter; resolves when all text is out. */
function say(lines, { mood = null, idle = false } = {}) {
  typing?.finish();
  const box = $('say'), text = $('say-text'), my = token;
  box.hidden = mode === 'panel'; // a panel covers the scene; the bubble comes back when it closes
  box.classList.toggle('idle', idle);
  $('progress').hidden = true;
  setFace(mood);
  fitText(lines);
  const paras = lines.map(() => { const p = document.createElement('p'); text.appendChild(p); return p; });
  placeTail();
  if (!lines.length) return Promise.resolve();
  if (!idle) play('talk');

  const chars = lines.reduce((n, l) => n + l.length, 0);
  const per = Math.max(TYPE_MIN_MS, Math.min(TYPE_MS, TYPE_BUDGET_MS / Math.max(1, chars)));
  const pause = Math.round(per * 5);

  return new Promise(done => {
    let li = 0, ci = 0, timer = null;
    const end = () => {
      clearTimeout(timer);
      paras.forEach((p, i) => (p.textContent = lines[i]));
      typing = null;
      if (anim === 'talk') play('idle');
      placeTail();
      done();
    };
    typing = { finish: end };
    const next = () => {
      if (my !== token) return end();
      if (li >= lines.length) return end();
      ci++;
      paras[li].textContent = lines[li].slice(0, ci);
      if (lines[li][ci - 1] && lines[li][ci - 1] !== ' ' && ci % 2) Sound.blip();
      if (ci >= lines[li].length) { li++; ci = 0; timer = setTimeout(next, pause + 60); }
      else timer = setTimeout(next, /[.,!?…:]/.test(lines[li][ci - 1]) ? pause : per);
    };
    next();
  });
}

/** Long text gets a smaller font until the bubble fits above Wolfgang's head.
 *  Leaves the bubble empty, but already at its final height. */
function fitText(lines) {
  const box = $('say'), text = $('say-text');
  text.style.minHeight = '';
  text.innerHTML = lines.map(l => `<p>${escapeHtml(l)}</p>`).join('');
  const max = (box.classList.contains('idle') ? 40 : 58) * scale;
  let size = box.classList.contains('idle') ? 6 : 6.5;
  box.style.fontSize = '';
  while (box.offsetHeight > max && size > 4.6) {
    size -= 0.3;
    box.style.fontSize = `${size * scale}px`;
  }
  // Keep the final height while typing, so the bubble (and its tail) doesn't grow line by line.
  text.style.minHeight = `${text.offsetHeight}px`;
  text.innerHTML = '';
}

const escapeHtml = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

/* ── Answers ───────────────────────────────────────────────────────────── */

function setChoices(list, { input = null } = {}) {
  choices = list;
  sel = Math.max(0, list.findIndex(c => c.current));
  const box = $('answers');
  box.innerHTML = '';
  // Real answers first (one per line), then small extras side by side (back, Finder …).
  const order = [...list.keys()].sort((a, b) => !!list[a].small - !!list[b].small);
  choices = order.map(i => list[i]);
  const row = document.createElement('div');
  row.className = 'answer-row';
  choices.forEach((c, i) => {
    const a = document.createElement('div');
    a.className = 'answer' + (c.small ? ' small' : '');
    a.innerHTML = `<div class="cursor"></div>${escapeHtml(c.label)}${c.current ? '<span class="star">★</span>' : ''}`;
    a.onmouseenter = () => select(i);
    a.onclick = () => activate(i);
    (c.small ? row : box).appendChild(a);
  });
  if (row.children.length) box.appendChild(row);
  sel = Math.max(0, choices.findIndex(c => c.current));
  if (input) showInput(input, list);
  select(sel, true);
}

function select(i, quiet) {
  if (!choices.length) return;
  sel = (i + choices.length) % choices.length;
  document.querySelectorAll('#answers .answer').forEach((a, j) => a.classList.toggle('sel', j === sel));
  if (!quiet) Sound.move();
  restyle();
}

function activate(i) {
  const c = choices[i];
  if (!c) return;
  typing?.finish(); // answering while Wolfgang still talks is fine
  c.back ? Sound.back() : Sound.confirm();
  c.run();
}

/** The custom answer: a text field in answer style. `submit` replaces sending it to the
 *  conversation; `below`: small answers that stay clickable under the field. */
function showInput(spec, others = [], { submit = null, below = [] } = {}) {
  const box = $('answers');
  box.innerHTML = '';
  choices = [];
  const a = document.createElement('div');
  a.className = 'answer input sel';
  const hint = spec.hint ?? (spec.kind === 'number' && spec.min != null
    ? `${spec.min}–${spec.max}${spec.unit ? ' ' + spec.unit : ''} · Enter · Esc = zurück`
    : `Enter · Esc = zurück`);
  a.innerHTML = `<div class="cursor"></div><input type="text" spellcheck="false" autocomplete="off"><div class="hint">${hint}</div>`;
  box.appendChild(a);
  if (below.length) {
    const row = document.createElement('div');
    row.className = 'answer-row';
    below.forEach(c => {
      const b = document.createElement('div');
      b.className = 'answer small';
      b.innerHTML = `<div class="cursor"></div>${escapeHtml(c.label)}`;
      b.onclick = () => { typing?.finish(); Sound.confirm(); c.run(); };
      row.appendChild(b);
    });
    box.appendChild(row);
  }
  const field = a.querySelector('input');
  field.placeholder = spec.placeholder || '';
  if (spec.max_len) field.maxLength = spec.max_len;
  if (spec.kind === 'number') field.inputMode = 'numeric';
  field.onkeydown = e => {
    e.stopPropagation();
    if (e.key === 'Enter' && field.value.trim()) { Sound.confirm(); submit ? submit(field.value) : act(api.invoke('type_answer', { text: field.value })); }
    if (submit) return; // no „back“ from a question outside the conversation
    if (e.key === 'Escape' || (e.ctrlKey && e.key === '[')) { Sound.back(); others.length ? setChoices(others) : back(); }
  };
  restyle();
  setTimeout(() => field.focus(), 0);
}

/* Keyboard. Everyone: ↑↓ Enter Esc Space, 1–9, ⌘O, ⌘,, ?. On top, for vim
   people, letters that do nothing otherwise: j k l h g G i / o s p q, Ctrl-[.
   None of it applies while typing in a text field. */
addEventListener('keydown', e => {
  if (normal) return;
  // ⌘+ / ⌘− / ⌘0: bigger, smaller, best fit (always whole pixel steps).
  if (e.metaKey && T && ['=', '+', '-', '0'].includes(e.key)) {
    e.preventDefault();
    api.invoke('zoom', { delta: e.key === '-' ? -1 : e.key === '0' ? 0 : 1 });
    return;
  }
  if (e.target.tagName === 'INPUT') return;
  if (e.metaKey && e.key === 'v') { e.preventDefault(); pasteUrl(); return; }
  if (mode === 'report' && e.metaKey && e.key === 'c' && !getSelection().toString()) { e.preventDefault(); copyReport(); return; }
  if (e.metaKey && e.key === 'o') { e.preventDefault(); pickFiles(); return; }
  if (e.metaKey && e.key === ',') { e.preventDefault(); openPanel('settings'); return; }
  const key = e.ctrlKey && e.key === '[' ? 'Escape' : e.key;
  if ((e.metaKey || e.ctrlKey || e.altKey) && key !== 'Escape') return; // leave other shortcuts to macOS
  if (mode === 'panel') return panelKey(e, key);
  if (mode === 'report') return reportKey(e, key);
  if (typing && key === ' ') { e.preventDefault(); typing.finish(); return; } // Space skips; Enter answers right away
  const first = choices.findIndex(c => !c.small);
  switch (key) {
    case 'ArrowDown': case 'j': select(sel + 1); break;
    case 'ArrowUp': case 'k': select(sel - 1); break;
    case 'g': select(0); break;
    case 'G': select(choices.length - 1); break;
    case 'Enter': case ' ': case 'l': activate(sel); break;
    case 'Escape': case 'h': { const b = choices.findIndex(c => c.back); if (b >= 0) activate(b); break; }
    case 'i': case '/': { const t = choices.findIndex(c => c.typed); if (t >= 0) activate(t); break; }
    case 'o': pickFiles(); break;
    case 's': openPanel('settings'); break;
    case 'p': openPanel('presets'); break;
    case 't': openPanel('trophies'); break;
    case '?': openPanel('help'); break;
    default:
      // 1–9: that answer right away (the big ones, in the order shown).
      if (/^[1-9]$/.test(key) && first >= 0 && choices[first + Number(key) - 1] && !choices[first + Number(key) - 1].small) activate(first + Number(key) - 1);
      else return;
  }
  e.preventDefault();
});

/** The Finder dialog: files and folders, several at once (desk click, ⌘O, o). */
async function pickFiles() {
  if (mode === 'work' || picking) return;
  picking = true;
  try {
    const paths = await api.invoke('pick_files');
    if (paths.length) dropFiles(paths);
  } catch (e) {
    oops(e);
  } finally {
    picking = false;
  }
}
let picking = false;

/* ── Conversation ──────────────────────────────────────────────────────── */

function act(promise) {
  promise.then(render).catch(oops);
}

async function oops(msg) {
  token++;
  mode = 'talk';
  setChoices([]);
  Sound.sad();
  await say([String(msg)], { mood: 'sorry' });
  setChoices([{ label: 'Okay', run: goIdle }]);
}

async function dropFiles(paths) {
  if (mode === 'work') {
    say(['Moment, ich bin noch mit dem letzten Stapel beschäftigt.'], { mood: 'thinking' });
    return;
  }
  closePanel();
  hideReport();
  Sound.plop();
  token++;
  mode = 'talk';
  setChoices([]);
  say(['Moment, ich guck mir das an …'], { idle: true });
  play('happy', 900);
  act(api.invoke('drop_files', { paths }));
}

async function render(view) {
  const my = ++token;
  mode = 'talk';
  setChoices([]);
  const extra = [];
  if (view.output && view.type !== 'start') extra.push({ label: '📂 Im Finder zeigen', small: true, run: () => api.invoke('reveal', { path: view.output }) });

  if (view.type === 'ask') {
    if (view.node === 'done') play('hand', 2600, 'happy');
    const talking = say(view.lines, { mood: view.mood });
    const list = view.answers.map((a, i) => ({ label: a.label, current: a.current, run: () => act(api.invoke('choose', { index: i })) }));
    if (view.input && list.length) list.push({ label: '✎ Selbst eintippen …', typed: true, run: () => showInput(view.input, choices) });
    list.push(...extra);
    if (view.can_go_back) list.push({ label: '← Zurück', small: true, back: true, run: back });
    // Answers show up right away: no need to wait for Wolfgang to finish talking.
    setChoices(list, { input: view.input && !view.answers.length ? view.input : null });
    await talking;
  } else if (view.type === 'start') {
    await say(view.lines, { mood: view.mood });
    if (my !== token) return;
    startWork();
  } else {
    // end / cancelled: Wolfgang's last word (if any), a moment to read it, then the empty desk.
    // No second „Danke“: „Im Finder zeigen“ was there in the question before.
    if (view.lines.length) {
      await say(view.lines, { mood: view.mood });
      if (my !== token) return;
      await sleep(2200);
      if (my !== token) return;
    }
    goIdle();
  }
}

function back() { act(api.invoke('back')); }

async function goIdle({ welcome = false } = {}) {
  if (news?.items.length) return tellNews({ welcome });
  if (nameQuestion) return askName();
  if (update && !update.offered) return offerUpdate();
  const my = ++token;
  hideReport();
  mode = 'idle';
  setChoices([{ label: 'Dateien auswählen …', small: true, run: pickFiles }]);
  play('idle');
  // New trophies (also from the command line or oton meanwhile): Wolfgang mentions them first.
  await Trophies.check({ welcome });
  if (my !== token) return;
  const brag = Trophies.takeLine();
  if (brag) {
    play('happy', 900);
    await say([brag], { mood: 'proud' });
    // Time to read it, then back to his usual line (and the portrait goes away again).
    await new Promise(r => setTimeout(r, Math.max(12000, brag.length * 120)));
    if (my !== token || mode !== 'idle') return;
  }
  // The first time the desk is free on a day: a greeting instead of the usual line.
  const line = await api.invoke('greeting_line').catch(() => null)
    || await api.invoke('idle_line').catch(() => 'Leg mir einfach was auf den Tisch.');
  if (my === token) say([line], { idle: true });
}

/** The window comes back (maybe the next morning): greet if it's a new day and he's free. */
async function greetIfNewDay() {
  if (normal || mode !== 'idle' || typing) return;
  const my = token;
  const line = await api.invoke('greeting_line').catch(() => null);
  if (line && my === token && mode === 'idle') say([line], { idle: true });
}

/* ── „Wie darf ich dich nennen?“ ───────────────────────────────────────── */

/** Once on the empty desk: a new user on the first start, everyone else after the update.
 *  Dropping files instead leaves it for the next start. */
async function askName() {
  const q = nameQuestion;
  nameQuestion = null;
  token++;
  mode = 'talk';
  hideReport();
  play('happy', 900);
  const answer = async name => {
    const my = ++token;
    choices = [];
    $('answers').innerHTML = '';
    const lines = await api.invoke('name_answer', { name }).catch(() => []);
    if (my !== token) return;
    if (lines.length) {
      await say(lines, { mood: name ? 'happy' : 'neutral' });
      if (my !== token) return;
      await sleep(Math.max(2200, lines.join(' ').length * 45));
      if (my !== token) return;
    }
    goIdle();
  };
  showInput({ kind: 'text', placeholder: 'Dein Name', hint: 'Enter', max_len: q.max_len }, [], {
    submit: answer,
    below: [{ label: 'Sag ich nicht', run: () => answer(null) }],
  });
  await say(q.lines, { mood: 'happy' });
}

/* ── What's new (changelog.json) ───────────────────────────────────────── */

// What „Zeig mir …“ can open in the office; other targets get no button here.
const NEWS_SHOW = {
  trophies: { label: 'Zeig mir das Regal!', open: () => openPanel('trophies') },
  settings: { label: 'Zeig mir die Einstellungen!', open: () => openPanel('settings') },
  presets: { label: 'Zeig mir die Vorlagen!', open: () => openPanel('presets') },
};

/** Right after an update: what's new, before trophies and everything else. Comes back
 *  next start unless answered. */
async function tellNews({ welcome }) {
  const n = news;
  news = null;
  token++;
  mode = 'talk';
  hideReport();
  play('happy', 900);
  const lines = n.items.map(i => named(i.text));
  if (n.more) lines.push('… und noch ein paar Kleinigkeiten.');
  const done = then => () => {
    api.invoke('news_seen', { mode: 'office' }).catch(() => {});
    goIdle({ welcome });
    then?.();
  };
  const list = n.items.filter(i => NEWS_SHOW[i.show]).map(i => ({ label: NEWS_SHOW[i.show].label, run: done(NEWS_SHOW[i.show].open) }));
  list.push({ label: 'Alles klar', run: done() });
  setChoices(list.filter((c, i) => list.findIndex(d => d.label === c.label) === i)); // one button per target
  await say(lines, { mood: 'happy' });
}

/* ── Working ───────────────────────────────────────────────────────────── */

let workLineTimer = null;

async function startWork() {
  mode = 'work';
  play('type');
  const line = await api.invoke('working_line');
  $('say-text').innerHTML = `<p>${escapeHtml(line)}</p>`;
  $('progress').hidden = false;
  $('fill').style.width = '0%';
  $('progress-label').textContent = 'Geht los …';
  placeTail();
  setChoices([{ label: 'Abbrechen', small: true, back: true, run: () => { api.invoke('cancel'); $('progress-label').textContent = 'Okay, ich hör auf …'; } }]);
  clearInterval(workLineTimer);
  workLineTimer = setInterval(async () => {
    if (mode !== 'work') return clearInterval(workLineTimer);
    const l = await api.invoke('working_line');
    const p = $('say-text').querySelector('p');
    if (p) p.textContent = l;
  }, 4500);
  api.invoke('start').catch(oops);
}

function onProgress(p) {
  if (mode !== 'work') return;
  $('fill').style.width = `${Math.round((p.fraction ?? p.done / Math.max(1, p.total)) * 100)}%`;
  $('progress-label').textContent = `${p.done} von ${p.total} · ${p.current}`;
  placeTail();
  if (p.ok !== null && p.ok !== undefined) Sound.stamp();
}

function onFinished(view) {
  clearInterval(workLineTimer);
  $('progress').hidden = true;
  Sound.jingle();
  render(view);
  setTimeout(() => Trophies.check(), 900); // after the jingle; Wolfgang mentions them once he's free
}

/* ── „Guck mal, die Seite“: a pasted URL, checked and printed ──────────── */

let reportText = '';

/** ⌘V on the empty desk: the clipboard's text, if it's a web address. */
async function pasteUrl() {
  if (mode !== 'idle') return; // mid-conversation or at work, pasting would lose that
  const text = (await api.invoke('clipboard_text').catch(() => null))?.trim();
  if (text) checkUrl(text);
}

async function checkUrl(url) {
  let looking;
  try {
    looking = await api.invoke('check_looking', { url });
  } catch (e) {
    return oops(e);
  }
  const my = ++token;
  mode = 'check';
  Sound.plop();
  play('type');
  setChoices([{ label: 'Lass mal', small: true, back: true, run: goIdle }]);
  say([looking], { mood: 'thinking' });
  let view;
  try {
    view = await api.invoke('check_url', { url });
  } catch (e) {
    if (my === token) oops(e);
    return;
  }
  if (my !== token) return; // „Lass mal“, or files dropped meanwhile
  showReport(view);
}

/** Wolfgang's verdict in the bubble, the printout under it. */
function showReport(view) {
  mode = 'report';
  reportText = view.report;
  setChoices([]);
  $('answers').hidden = true;
  view.verdict === 'fine' ? Sound.jingle() : Sound.sad();
  say([view.says], { mood: view.mood });
  $('portrait').hidden = true; // the paper covers that corner
  $('report').textContent = view.report;
  $('paper').scrollTop = 0;
  $('printout').hidden = false;
  $('printout').classList.add('printing');
  setTimeout(() => $('printout').classList.remove('printing'), 1200);
  setTimeout(() => Sound.print(), 150);
  // Once the paper is out: the stamp. Green only if every line is a ✓.
  const stamp = $('stamp'), pass = view.verdict === 'fine';
  stamp.hidden = true;
  stamp.className = pass ? 'pass' : 'fail';
  stamp.firstElementChild.textContent = pass ? 'Bestanden' : 'Fehler!';
  setTimeout(() => {
    if (mode !== 'report' || reportText !== view.report) return;
    stamp.hidden = false;
    stamp.classList.add('down');
    Sound.stamp();
  }, 1350);
  play('hand', 1800, 'idle');
  restyle();
  setTimeout(() => Trophies.check(), 1500);
}

/** The paper starts right under the bubble (whatever its height) and reaches down. */
function placePrintout() {
  if ($('printout').hidden) return;
  const say = $('say');
  $('printout').style.top = `${say.offsetTop + say.offsetHeight + 3 * scale}px`;
}

function hideReport() {
  if ($('printout').hidden) return;
  $('printout').hidden = true;
  $('answers').hidden = false;
}

function closeReport() {
  Sound.confirm();
  goIdle();
}

async function copyReport() {
  const b = $('report-copy');
  try {
    if (T) await api.invoke('copy_text', { text: reportText });
    else await navigator.clipboard.writeText(reportText);
    Sound.confirm();
    b.textContent = 'Kopiert ✓';
  } catch {
    Sound.sad();
    b.textContent = 'Ging nicht';
  }
  setTimeout(() => (b.textContent = 'Kopieren'), 1600);
}

/** In the printout: j/k (↑↓) a line, Space/b a page, g/G top/bottom, c copies, Esc/q closes. */
function reportKey(e, key) {
  const paper = $('paper'), line = 4.5 * 1.45 * scale, page = paper.clientHeight - 2 * line;
  switch (key) {
    case 'Escape': case 'q': closeReport(); break;
    case 'c': copyReport(); break;
    case 'ArrowDown': case 'j': paper.scrollBy(0, line); break;
    case 'ArrowUp': case 'k': paper.scrollBy(0, -line); break;
    case ' ': case 'PageDown': paper.scrollBy(0, e.shiftKey ? -page : page); break;
    case 'b': case 'PageUp': paper.scrollBy(0, -page); break;
    case 'g': case 'Home': paper.scrollTop = 0; break;
    case 'G': case 'End': paper.scrollTop = paper.scrollHeight; break;
    default: return;
  }
  e.preventDefault();
}

// If macOS's Edit menu takes ⌘V before the keydown above sees it, the webview gets a paste event instead.
addEventListener('paste', e => {
  if (normal) return;
  if (e.target.tagName === 'INPUT' || mode !== 'idle') return;
  const text = e.clipboardData?.getData('text/plain')?.trim();
  if (!text) return;
  e.preventDefault();
  checkUrl(text);
});

$('report-close').onclick = closeReport;
$('report-copy').onclick = copyReport;
$('panel-close').onclick = () => { Sound.confirm(); closePanel(); };

/* ── Updates ───────────────────────────────────────────────────────────── */

let update = null; // { version, offered } when a newer Wolfgang is on GitHub

async function checkUpdate() {
  const found = await api.invoke('check_update').catch(() => null);
  if (!found) return;
  update = { ...found, offered: false };
  if (mode === 'idle') offerUpdate(); // otherwise he asks once the current pile is done
}

async function offerUpdate() {
  update.offered = true;
  token++;
  mode = 'talk';
  play('happy', 900);
  const talking = say([`Psst – es gibt eine neue Version von mir: ${update.version}.`, 'Soll ich mich mal eben auffrischen? Dauert nur kurz, dann bin ich gleich wieder da.'], { mood: 'happy' });
  setChoices([{ label: 'Ja, mach mal!', run: installUpdate }, { label: 'Später', run: goIdle }]);
  await talking;
}

function installUpdate() {
  closePanel();
  token++;
  mode = 'work';
  play('type');
  setChoices([]);
  setFace(null);
  $('say').hidden = false;
  $('say').classList.remove('idle');
  $('say-text').innerHTML = `<p>Ich mach mich mal eben frisch …</p>`;
  $('progress').hidden = false;
  $('fill').style.width = '0%';
  $('progress-label').textContent = 'Hole die neue Version …';
  placeTail();
  // On success the app restarts as the new version; we only come back here on errors.
  api.invoke('install_update').catch(e => { update = null; mode = 'talk'; play('idle'); oops(e); });
}

function onUpdateProgress(p) {
  if (mode !== 'work') return;
  const mb = n => (n / 1e6).toFixed(1).replace('.', ',');
  $('fill').style.width = p.total ? `${Math.round((p.done / p.total) * 100)}%` : '50%';
  $('progress-label').textContent = p.total && p.done >= p.total ? 'Gleich wieder da!' : `${mb(p.done)}${p.total ? ` von ${mb(p.total)}` : ''} MB`;
  placeTail();
}

/* ── Drag and drop, hotspots ───────────────────────────────────────────── */

function onDrop(e) {
  // The whole desk lights up (its biggest rect; the first one is the mat, for the sparkle).
  const desk = SCENE.hotspots.desk.rects.reduce((a, b) => (b.w * b.h > a.w * a.h ? b : a)), d = $('drop');
  if (e.type === 'enter' || e.type === 'over') {
    Object.assign(d.style, { left: `${desk.x * scale}px`, top: `${desk.y * scale}px`, width: `${desk.w * scale}px`, height: `${desk.h * scale}px` });
    d.classList.add('on');
    if (e.type === 'enter' && mode !== 'work') play('happy');
  } else if (e.type === 'leave') {
    d.classList.remove('on');
    if (anim === 'happy') play('idle');
  } else if (e.type === 'drop') {
    d.classList.remove('on');
    if (e.paths?.length) dropFiles(e.paths);
  }
}

function setupStage() {
  const stage = $('stage'), tip = $('tip');
  const at = e => { const r = stage.getBoundingClientRect(); return [(e.clientX - r.left) / scale, (e.clientY - r.top) / scale]; };
  // The smallest object under the pointer wins (the mug sits on the desk, not the other way round).
  const area = s => Math.max(...s.rects.map(r => r.w * r.h));
  const hit = ([x, y]) =>
    Object.entries(SCENE.hotspots)
      .filter(([, s]) => s.rects.some(r => x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h))
      .sort(([, a], [, b]) => area(a) - area(b))[0];
  stage.addEventListener('mousemove', e => {
    const overUi = e.target.closest('.bubble, .answer, #panel, #portrait, #help, #printout');
    const p = at(e);
    // Wilma can be patted any time (also while Wolfgang works); she's in front of everything.
    const covered = mode === 'panel' || mode === 'report';
    const cat = !overUi && !covered && Wilma.hit(...p);
    const h = cat ? ['wilma', { label: Wilma.label() }] : overUi || covered || mode === 'work' || mode === 'check' ? null : hit(p);
    const clickable = !!h;
    hover = clickable ? h[0] : null;
    stage.style.cursor = clickable ? 'pointer' : 'default';
    tip.style.display = clickable ? 'block' : 'none';
    if (clickable) {
      const r = stage.getBoundingClientRect();
      tip.textContent = named(h[1].label);
      tip.style.left = `${e.clientX - r.left + 12}px`;
      tip.style.top = `${e.clientY - r.top + 12}px`;
    }
  });
  stage.addEventListener('click', e => {
    if (typing && e.target.closest('#say')) return typing.finish();
    // The printout too: its × closes it first (mode is idle again by now), the click mustn't then reach the shelf behind it.
    if (e.target.closest('.bubble, .answer, #panel, #help, #printout') || mode === 'panel' || mode === 'report') return;
    if (Wilma.hit(...at(e))) { Trophies.count('wilma'); return Wilma.pet(); }
    if (mode === 'work' || mode === 'check') return;
    const h = hit(at(e));
    if (!h) return;
    const action = h[1].action;
    if (action === 'sip') { play('sip', 2300); Sound.sip(); Trophies.count('coffee'); }
    else if (action === 'pick') pickFiles();
    else if (action === 'trophies') openPanel('trophies');
    else if (action === 'settings' || action === 'presets' || action === 'about') {
      if (action === 'about') Trophies.count('about');
      openPanel(action);
    }
  });
}

/* ── Panels: settings (computer), presets (clipboard), about (Wolfgang), trophies (bookcase) ── */

let panelReturn = null;

function openPanel(kind) {
  if (mode === 'work' || mode === 'check' || mode === 'report') return;
  panelReturn = mode;
  mode = 'panel';
  hover = null;
  $('tip').style.display = 'none';
  $('panel').hidden = false;
  $('answers').hidden = true;
  $('say').hidden = true;
  $('tail').hidden = true;
  panelFocus = { row: 0, col: 0, shown: false };
  ({ settings: settingsPanel, presets: presetsPanel, about: aboutPanel, help: helpPanel, trophies: Trophies.panel })[kind]?.();
  restyle();
}

/* Keyboard in panels: j/k (↑↓) rows, h/l (←→) buttons in a row, Enter/Space
   presses, Esc/q closes. The highlight shows only once the keyboard is used. */
let panelFocus = { row: 0, col: 0, shown: false };

function panelRows() {
  const rows = [...$('panel-body').querySelectorAll('.row, .preset')].filter(r => r.querySelector('.btn'));
  return [...rows, $('panel-close')];
}

function panelKey(e, key) {
  const rows = panelRows();
  // A panel without buttons (the trophy shelf): j/k (↑↓) and g/G scroll it.
  if (rows.length === 1) {
    const body = $('panel-body'), step = 12 * scale;
    const by = { ArrowDown: step, j: step, ArrowUp: -step, k: -step, g: -1e6, G: 1e6 }[key];
    if (by) { body.scrollBy(0, by); Trophies.hideTip(); e.preventDefault(); return; }
  }
  const f = panelFocus;
  const buttons = r => (r.classList.contains('btn') ? [r] : [...r.querySelectorAll('.btn')]);
  const move = () => { f.shown = true; f.row = Math.max(0, Math.min(rows.length - 1, f.row)); f.col = Math.max(0, Math.min(buttons(rows[f.row]).length - 1, f.col)); Sound.move(); markPanelFocus(); };
  // The first arrow or vim key only shows where you are (the chosen option of the first row).
  if (!f.shown && ['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight', 'j', 'k', 'h', 'l', 'g', 'G'].includes(key)) {
    f.col = Math.max(0, buttons(rows[0]).findIndex(b => b.classList.contains('on')));
    move();
    e.preventDefault();
    return;
  }
  switch (key) {
    case 'Escape': case 'q': Sound.confirm(); closePanel(); break;
    case 'ArrowDown': case 'j': f.row++; f.col = Math.max(0, buttons(rows[Math.min(f.row, rows.length - 1)]).findIndex(b => b.classList.contains('on'))); move(); break;
    case 'ArrowUp': case 'k': f.row--; f.col = Math.max(0, buttons(rows[Math.max(f.row, 0)]).findIndex(b => b.classList.contains('on'))); move(); break;
    case 'ArrowRight': case 'l': f.col++; move(); break;
    case 'ArrowLeft': case 'h': f.col--; move(); break;
    case 'g': f.row = 0; move(); break;
    case 'G': f.row = rows.length - 1; move(); break;
    case 'Enter': case ' ':
      if (!f.shown) { Sound.confirm(); closePanel(); break; } // as before: Enter closes
      buttons(rows[f.row])[f.col]?.click();
      break;
    default: return;
  }
  e.preventDefault();
}

function markPanelFocus() {
  document.querySelectorAll('#panel .kbd, #panel .kbd-row').forEach(el => el.classList.remove('kbd', 'kbd-row'));
  if (mode !== 'panel' || !panelFocus.shown) return;
  const rows = panelRows();
  const row = rows[Math.min(panelFocus.row, rows.length - 1)];
  if (!row) return;
  const buttons = row.classList.contains('btn') ? [row] : [...row.querySelectorAll('.btn')];
  row.classList.add('kbd-row');
  buttons[Math.min(panelFocus.col, buttons.length - 1)]?.classList.add('kbd');
}

/** „Was kann ich?“ (the ? button bottom left, or ?): what {name} does, then the keys. */
function helpPanel() {
  $('panel-title').textContent = 'Was ich kann';
  const body = $('panel-body');
  body.innerHTML = `<div class="help">${Help.html(true, CHARACTER.name)}<h4>Tastatur</h4>${keysHtml()}</div>`;
  body.scrollTop = 0;
}

function keysHtml() {
  const line = (k, what) => `<div class="key"><span class="k">${k}</span><span>${what}</span></div>`;
  return `
    <div class="keys">
      <div>
        <p class="muted">Für alle</p>
        ${line('↑ ↓', 'Antwort aussuchen')}
        ${line('Enter', 'antworten')}
        ${line('1 – 9', 'Antwort direkt')}
        ${line('Esc', 'zurück')}
        ${line('Leertaste', 'Text ganz zeigen')}
        ${line('⌘O', 'Dateien auswählen')}
        ${line('⌘V', 'Webadresse prüfen')}
        ${line('⌘,', 'Einstellungen')}
        ${line('⌘+ ⌘−', 'größer, kleiner')}
        ${line('?', 'diese Hilfe')}
      </div>
      <div>
        <p class="muted">Für Vim-Leute</p>
        ${line('j k', 'runter, rauf')}
        ${line('l', 'antworten')}
        ${line('h', 'zurück')}
        ${line('g G', 'erste, letzte Antwort')}
        ${line('i /', 'selbst eintippen')}
        ${line('o', 'Dateien auswählen')}
        ${line('s p', 'Einstellungen, Vorlagen')}
        ${line('t', 'Trophäenregal')}
        ${line('q', 'Fenster zu')}
        ${line('Ctrl-[', 'wie Esc')}
      </div>
    </div>`;
}

function closePanel() {
  if ($('panel').hidden) return;
  Trophies.hideTip();
  $('panel').hidden = true;
  $('answers').hidden = false;
  $('say').hidden = false;
  mode = panelReturn === 'talk' ? 'talk' : 'idle';
  restyle();
}

function button(label, on, run) {
  const b = document.createElement('div');
  b.className = 'btn' + (on ? ' on' : '');
  b.textContent = label;
  b.onclick = () => { Sound.confirm(); run(); };
  return b;
}

// „Meine Standards“ start folded every time the settings open.
let standardsOpen = false;

async function settingsPanel() {
  $('panel-title').textContent = 'Einstellungen';
  standardsOpen = !T && new URLSearchParams(location.search).has('standards'); // preview: `?panel=settings&standards`
  let d = await api.invoke('settings');
  let size = T ? await api.invoke('office_size').catch(() => null) : { current: 4, max: 6, default: 4 };
  const body = $('panel-body');
  const save = async patch => {
    d = await api.invoke('set_settings', { defaults: { ...d, ...patch } });
    Sound.enabled = d.sound;
    draw();
  };
  const row = (label, options, value, key, run = v => save({ [key]: v })) => {
    const r = document.createElement('div');
    r.className = 'row';
    r.innerHTML = `<div class="label">${label}</div>`;
    const seg = document.createElement('div');
    seg.className = 'seg';
    const values = options.map(o => o[1]);
    if (!values.includes(value)) options = [...options, [value === null ? 'Original' : `${value}${key === 'video_size' ? 'p' : ''}`, value]];
    options.forEach(([text, v]) => seg.appendChild(button(text, v === value, () => run(v))));
    r.appendChild(seg);
    body.appendChild(r);
  };
  // A row with one button that does something (rather than picking a value).
  const action = (label, text, run) => {
    const r = document.createElement('div');
    r.className = 'row';
    r.innerHTML = `<div class="label">${label}</div><div class="seg"></div>`;
    r.lastChild.appendChild(button(text, false, run));
    body.appendChild(r);
    return r;
  };
  const toggle = () => { standardsOpen = !standardsOpen; draw(); };
  // Bürogröße: Klein, Normal, Groß … as far as the screen allows (⌘+ / ⌘− do the same).
  const sizes = () => {
    const names = { 2: 'Winzig', 3: 'Klein', 4: 'Normal', 5: 'Groß', 6: 'Riesig' };
    const list = Object.keys(names).map(Number).filter(n => n <= size.max).map(n => [names[n], n]);
    return list.length ? list : [[`${size.current}×`, size.current]];
  };
  const draw = () => {
    body.innerHTML = '';
    action('Ansicht', 'Normaler Modus', switchToNormal);
    nameRow(body);
    row('Geräusche', [['An', true], ['Aus', false]], d.sound, 'sound');
    if (size) row('Bürogröße', sizes(), size.current, 'size', async v => { size = await api.invoke('set_office_size', { scale: v }).catch(() => size); draw(); });
    addonRow(body, draw);
    otonRow(body, draw);
    const fold = action(`${standardsOpen ? '▾' : '▸'} Meine Standards`, standardsOpen ? 'Zuklappen' : 'Aufklappen', toggle);
    fold.classList.add('fold');
    fold.querySelector('.label').onclick = () => { Sound.confirm(); toggle(); };
    if (standardsOpen) {
      row('Fürs Web am liebsten', [['WebP', 'webp'], ['AVIF', 'avif']], d.web_format, 'web_format');
      row('Größe fürs Web', [['800', 800], ['1600', 1600], ['2400', 2400]], d.max_side, 'max_side');
      row('Qualität fürs Web', [['65', 65], ['80', 80], ['90', 90]], d.quality, 'quality');
      row('Hochwertig am liebsten', [['JPG', 'jpg'], ['WebP', 'webp'], ['AVIF', 'avif'], ['PNG', 'png']], d.hq_format, 'hq_format');
      row('Wörter trennen mit', [['bild-name', 'dash'], ['bild_name', 'underscore'], ['BildName', 'caps']], d.separator, 'separator');
      row('Videos am liebsten', [['MP4', 'mp4'], ['WebM', 'webm']], d.video_format, 'video_format');
      row('Videogröße', [['720p', 720], ['1080p', 1080], ['Original', null]], d.video_size, 'video_size');
      row('Videoqualität', [['Kleiner', 'smaller'], ['Ausgewogen', 'balanced'], ['Schöner', 'nicer']], d.video_quality, 'video_quality');
      row('Audio am liebsten', [['MP3', 'mp3'], ['AAC', 'aac']], d.audio_format, 'audio_format');
    }
    restyle();
  };
  [addon, oton] = await Promise.all([api.invoke('transcription'), api.invoke('oton_status').catch(() => null)]);
  draw();
}

/** „So nennt Wolfgang dich“: a field right in the row; Enter or clicking elsewhere saves,
 *  „Weglassen“ empties it. Either way Wolfgang won't ask anymore. */
function nameRow(body) {
  const r = document.createElement('div');
  r.className = 'row';
  r.innerHTML = `<div class="label">So nennt ${escapeHtml(CHARACTER.name)} dich</div><div class="seg"><input class="namefield" type="text" spellcheck="false" autocomplete="off" placeholder="Kein Name"></div>`;
  const seg = r.lastChild, field = seg.firstChild;
  field.maxLength = 24;
  let saved = '';
  const show = name => {
    saved = name || '';
    field.value = saved;
    seg.querySelector('.btn')?.remove();
    if (saved) seg.appendChild(button('Weglassen', false, () => store(null)));
    restyle();
  };
  const store = async name => {
    const stored = await api.invoke('set_user_name', { name }).catch(() => saved || null);
    nameQuestion = null; // answered here: no question on the desk anymore
    show(stored);
  };
  field.onkeydown = e => {
    e.stopPropagation();
    if (e.key === 'Enter') field.blur();
    if (e.key === 'Escape') { field.value = saved; field.blur(); }
  };
  field.onblur = () => { if (field.value.trim() !== saved) store(field.value.trim() || null); };
  api.invoke('user_name').then(show).catch(() => {});
  body.appendChild(r);
}

/** „Normaler Modus“: remembered for this app; the window reshapes and the page starts over. */
async function switchToNormal() {
  try {
    await api.invoke('set_normal_mode', { on: true });
    location.reload();
  } catch (e) {
    closePanel();
    oops(e);
  }
}

/* ── Add-on for „Nur aufschreiben“ (a row in the settings) ─────────────── */

let addon = null;    // { installed, installing, size } once the settings asked
let addonDone = 0;   // bytes so far while it downloads
let addonNote = '';  // what went wrong last time, under the row

const addonMB = n => Math.round(n / 1e6);
const addonLabel = () => (addon?.installing ? `Besprechungen aufschreiben: lade … ${addonMB(addonDone)} von ${addonMB(addon.size)} MB` : 'Besprechungen aufschreiben');

function addonRow(body, redraw) {
  const r = document.createElement('div');
  r.className = 'row addon';
  r.innerHTML = `<div class="label">${addonLabel()}</div>`;
  const seg = document.createElement('div');
  seg.className = 'seg';
  if (addon.installed) {
    seg.appendChild(button('Installiert ✓', true, () => {}));
    seg.appendChild(button('Entfernen', false, async () => {
      try { addon = await api.invoke('remove_transcription'); addonNote = ''; } catch (e) { addonNote = String(e); }
      redraw();
    }));
  } else if (addon.installing) {
    seg.appendChild(button('Abbrechen', false, () => api.invoke('cancel_transcription_install')));
  } else {
    seg.appendChild(button(`Installieren (${addonMB(addon.size)} MB)`, false, async () => {
      addonNote = '';
      addonDone = 0;
      addon = await api.invoke('install_transcription');
      redraw();
    }));
  }
  r.appendChild(seg);
  body.appendChild(r);
  if (addonNote) {
    const note = document.createElement('p');
    note.className = 'muted';
    note.textContent = addonNote;
    body.appendChild(note);
  }
}

/* ── oton, the reel in the menu bar (a row in the settings) ──────────── */

let oton = null;     // { available, running, recording, transcribing } once the settings asked
let otonNote = '';   // why switching didn't work

function otonRow(body, redraw) {
  if (!oton?.available) return;
  const r = document.createElement('div');
  r.className = 'row';
  r.innerHTML = '<div class="label">Aufnahme in der Menüleiste</div>';
  const seg = document.createElement('div');
  seg.className = 'seg';
  for (const [text, on] of [['An', true], ['Aus', false]]) {
    seg.appendChild(button(text, oton.running === on, async () => {
      if (oton.running === on) return;
      try { oton = await api.invoke('set_oton', { on }); otonNote = on ? 'Die Spule ist in der Menüleiste: Klick nimmt auf, nochmal Klick schreibt auf.' : ''; }
      catch (e) { otonNote = String(e); }
      redraw();
    }));
  }
  r.appendChild(seg);
  body.appendChild(r);
  if (otonNote) {
    const note = document.createElement('p');
    note.className = 'muted';
    note.textContent = otonNote;
    body.appendChild(note);
  }
}

const settingsOpen = () => mode === 'panel' && $('panel-title').textContent === 'Einstellungen';

function onAddonProgress(p) {
  addonDone = p.done;
  if (addon) addon.installing = true;
  const label = document.querySelector('#panel .addon .label');
  if (label && settingsOpen()) label.textContent = addonLabel();
}

// The download ended: { Ok: state } or { Err: message } (cancelled counts as Ok).
async function onAddonDone(r) {
  addonNote = r.Err ? String(r.Err) : '';
  addon = r.Ok || { ...addon, installing: false };
  if (settingsOpen()) return settingsPanel();
  if (mode !== 'idle') return;
  if (r.Err) return oops(r.Err);
  if (addon.installed) {
    play('happy', 900);
    await say(['Das Zusatzmodul ist da. Jetzt kann ich auch aufschreiben, was in Besprechungen gesagt wird.'], { mood: 'happy' });
  }
}

async function presetsPanel() {
  $('panel-title').textContent = 'Vorlagen';
  const body = $('panel-body');
  const draw = list => {
    body.innerHTML = '';
    if (!list.length) {
      body.innerHTML = '<p class="muted">Noch keine Vorlagen. Nach einer Runde kann ich mir deine Einstellungen merken – sag einfach „Als Vorlage merken“.</p>';
    }
    list.forEach(p => {
      const r = document.createElement('div');
      r.className = 'preset';
      r.innerHTML = `<div><div>${escapeHtml(p.name)}</div><div class="desc">${escapeHtml(p.description)}</div></div>`;
      r.appendChild(button('Weg damit', false, async () => draw(await api.invoke('remove_preset', { name: p.name }))));
      body.appendChild(r);
    });
    restyle();
  };
  draw(await api.invoke('presets'));
}

async function aboutPanel() {
  $('panel-title').textContent = `Über ${CHARACTER.name}`;
  const body = $('panel-body');
  const draw = (a, note = '') => {
    body.innerHTML = `
      <p>${escapeHtml(CHARACTER.name)} ${escapeHtml(a.version)}<br><span class="muted">Wandelt Bilder, Videos, Audio und Schriften um, damit du's nicht musst.</span></p>
      ${update ? `<div class="row update"><div class="label">Neu: Version ${escapeHtml(update.version)}</div></div>` : ''}
      <div class="row cli"><div class="label">${escapeHtml(CHARACTER.name)} im Terminal (<code>wolfgang</code>)</div></div>
      <p class="muted">${escapeHtml(note)}</p>
      <p class="muted">Hilfe und alle Tastenkürzel: <b>?</b> oder der Knopf unten links.</p>
      <p class="muted">Schrift: Pixelify Sans, Ziffern aus VT323 (beide SIL Open Font License)<br>Videos und Audio: FFmpeg (LGPL 2.1, ffmpeg.org)<br>Aufschreiben: whisper.cpp und Whisper von OpenAI (MIT)</p>`;
    body.querySelector('.update')?.appendChild(button('Auffrischen', false, installUpdate));
    const r = body.querySelector('.cli');
    r.appendChild(a.cli_installed ? button('Installiert ✓', true, () => {}) : button('Installieren', false, async () => {
      try { draw(await api.invoke('install_cli'), 'Fertig! Probier mal „wolfgang“ in einem neuen Terminal.'); }
      catch (e) { draw(a, String(e)); }
    }));
    restyle();
  };
  draw(await api.invoke('about'));
}

init().catch(e => { uiErrors.push(`init: ${e}`); if (T) api.invoke('frontend_ready', { errors: uiErrors, scale: 0 }); });
