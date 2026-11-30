// The trophy shelf: the big bookcase on the right of the office (it looks the same as ever).
// Rust counts everything in every mode (stats.json); only the office shows it: a toast when
// something is reached, a line from Wolfgang once he's free, and the shelf itself as a panel.
// In „Normaler Modus“ none of this runs, so trophies pile up and are announced (as one summary)
// when the user comes back to the office.
// Uses app.js's helpers ($, api, nine, named, say …); everything here runs after it loaded.
'use strict';

const Trophies = (() => {
  // An 11×12 goblet. o outline, L highlight, l light, m mid, d shade, . empty.
  const CUP = [
    'ooooooooooo',
    'oLLlllllmdo',
    'oLlllllmmdo',
    '.oLllllmdo.',
    '.oLllllmdo.',
    '..olllmdo..',
    '...olmdo...',
    '....omo....',
    '....omo....',
    '...ooooo...',
    '..oLlllmo..',
    '..ooooooo..',
  ];
  const INK = '#1c0c16';
  // bronze, silver, gold, the top of a ladder (platinum), a secret
  const PALETTES = [
    { o: INK, L: '#f6cf9c', l: '#cf8a45', m: '#a5632b', d: '#6e3e1c' },
    { o: INK, L: '#ffffff', l: '#d6dbe2', m: '#a7afba', d: '#6f7884' },
    { o: INK, L: '#fff4b8', l: '#f2c94c', m: '#d49f1f', d: '#94650d' },
    { o: INK, L: '#ffffff', l: '#bdefff', m: '#74c8e4', d: '#367fa3' },
    { o: INK, L: '#ffd9ff', l: '#cf8fe0', m: '#9c5cbc', d: '#5f327c' },
  ];
  // Not reached yet: the spot on the shelf where it will stand.
  const LOCKED = { o: '#8a7461', L: '#cdbca4', l: '#cdbca4', m: '#c2b096', d: '#b5a289' };

  const icons = {};
  function icon(rank, locked = false) {
    const key = `${rank}${locked ? '-' : ''}`;
    if (!icons[key]) {
      const c = document.createElement('canvas');
      c.width = 11;
      c.height = 12;
      const g = c.getContext('2d');
      const pal = locked ? LOCKED : PALETTES[rank] || PALETTES[0];
      CUP.forEach((row, y) => [...row].forEach((ch, x) => {
        if (ch === '.') return;
        g.fillStyle = pal[ch];
        g.fillRect(x, y, 1, 1);
      }));
      icons[key] = c.toDataURL();
    }
    return icons[key];
  }

  /* ── Toasts: one after the other, on the right under the bubble ─────── */

  const queue = [];
  let busy = false;

  function toast(t) {
    queue.push(t);
    if (!busy) next();
  }

  async function next() {
    const t = queue.shift();
    if (!t) { busy = false; return; }
    busy = true;
    let box = $('toasts');
    if (!box) {
      box = document.createElement('div');
      box.id = 'toasts';
      box.className = 'px';
      $('stage').appendChild(box);
    }
    const el = document.createElement('div');
    el.className = 'toast' + (t.icon ? '' : ' plain');
    el.innerHTML = `${t.icon ? `<img src="${t.icon}" alt="">` : ''}${t.star ? '<div class="star-badge">★</div>' : ''}
      <div class="toast-text"><div class="kicker">${escapeHtml(t.kicker)}</div><div class="title">${escapeHtml(t.title)}</div>${t.sub ? `<div class="sub">${escapeHtml(t.sub)}</div>` : ''}</div>`;
    box.appendChild(el);
    nine(el, 'answer');
    t.sound?.();
    await sleep(t.ms || 4200);
    el.classList.add('out');
    await sleep(400);
    el.remove();
    next();
  }

  /* ── News: asked after runs, checks, pats … and when the office opens ── */

  let line = null; // what Wolfgang says next time he's free
  const pick = list => list[Math.floor(Math.random() * list.length)];

  /** Shows what's new. `welcome`: the office just opened (maybe after a long time in normal mode). */
  async function check({ welcome = false } = {}) {
    if (normal) return;
    let news;
    try { news = await api.invoke('stats_news'); } catch { return; }
    const got = news.achievements || [], n = got.length;
    if (n > 3 || (welcome && n > 1)) {
      // A whole pile: one summary, no single trophy.
      toast({ kicker: welcome ? 'Während du weg warst' : 'Ganz schön was los', title: `${n.toLocaleString('de-DE')} neue Trophäen`, sub: 'Steht alles im Regal.', sound: () => Sound.trophy(), ms: 5200 });
      line = welcome
        ? `Schön, dass du wieder im Büro bist! In der Zwischenzeit sind ${n} Trophäen dazugekommen – guck mal ins Regal.`
        : `${n} neue Trophäen auf einmal! Mein Regal wird langsam voll.`;
    } else if (n) {
      got.forEach(a => toast({ icon: icon(a.rank), kicker: a.secret ? 'Geheime Trophäe!' : 'Neue Trophäe', title: a.title, sub: named(a.text), sound: () => Sound.trophy() }));
      const a = got[n - 1];
      line = n > 1
        ? `${n} neue Trophäen fürs Regal! Zuletzt: „${a.title}“.`
        : pick([
            `Guck mal ins Regal: „${a.title}“ steht jetzt da.`,
            `Oh, eine neue Trophäe: „${a.title}“! Die stell ich gleich zu den anderen.`,
            `„${a.title}“ – na, wenn das mal keinen Platz im Regal verdient.`,
            `Ich hab dir was ins Regal gestellt: „${a.title}“.`,
          ]);
    }
    if (news.rank) {
      const r = news.rank, title = named(r.title);
      toast({ star: true, kicker: `Stufe ${r.level}`, title, sub: 'Aufgestiegen!', sound: () => Sound.levelUp() });
      line = line ? `${line} Und du bist jetzt Stufe ${r.level}: ${title}.` : `Glückwunsch, du bist aufgestiegen: Stufe ${r.level}, ${title}!`;
    }
  }

  /** Wolfgang's next line about the shelf, once (or nothing). */
  function takeLine() {
    const l = line;
    line = null;
    return l && named(l);
  }

  /** Something worth counting happened in the office (Wilma, coffee …). */
  function count(event) {
    if (normal) return;
    api.invoke('stats_event', { event })
      .then(() => check())
      .then(() => { if (line && mode === 'idle') goIdle(); }) // he's free: he says it right away
      .catch(() => {});
  }

  /* ── The shelf ─────────────────────────────────────────────────────── */

  const fmt = n => Number(n).toLocaleString('de-DE');
  const pct = (a, b) => Math.max(0, Math.min(100, Math.round((a / Math.max(1, b)) * 100)));
  let byId = {};

  function cup(t) {
    byId[t.id] = t;
    return `<img class="cup${t.unlocked ? '' : ' locked'}" data-id="${escapeHtml(t.id)}" src="${icon(t.rank, !t.unlocked)}" alt="">`;
  }

  function board(b) {
    const got = b.trophies.filter(t => t.unlocked).length;
    const next = b.trophies.find(t => !t.unlocked);
    return `<div class="board">
      <div class="board-head"><span>${escapeHtml(b.name)}</span><span class="muted">${escapeHtml(b.amount)} · ${got}/${b.trophies.length}</span></div>
      <div class="cups">${b.trophies.map(cup).join('')}</div>
      ${next
        ? `<div class="next"><span class="muted">Als Nächstes: „${escapeHtml(next.title)}“ – ${escapeHtml(named(next.text))}</span><div class="xp thin"><div style="width:${pct(next.progress, next.goal)}%"></div></div></div>`
        : '<div class="next muted">Alles geschafft. Hut ab!</div>'}
    </div>`;
  }

  async function panel() {
    $('panel-title').textContent = 'Trophäenregal';
    count('shelf');
    const s = await api.invoke('stats_shelf');
    if ($('panel-title').textContent !== 'Trophäenregal') return; // closed meanwhile
    byId = {};
    const r = s.rank;
    const secretsGot = s.secrets.filter(t => t.unlocked).length;
    const facts = [r.next_title && named(r.next_title), `${s.unlocked} von ${s.total} Trophäen`, s.since].filter(Boolean);
    const body = $('panel-body');
    body.innerHTML = `
      <div class="rank">
        <div class="rank-top"><b>Stufe ${r.level} · ${escapeHtml(named(r.title))}</b><span class="muted">${fmt(r.xp - r.start)} / ${fmt(r.next - r.start)} XP</span></div>
        <div class="xp"><div style="width:${pct(r.xp - r.start, r.next - r.start)}%"></div></div>
        <div class="muted">${escapeHtml(facts.join(' · '))}</div>
      </div>
      <div class="numbers">${s.numbers.map(([k, v]) => `<div><b>${escapeHtml(v)}</b><span>${escapeHtml(k)}</span></div>`).join('')}</div>
      ${s.boards.map(board).join('')}
      <div class="board">
        <div class="board-head"><span>Geheimfach</span><span class="muted">${secretsGot}/${s.secrets.length}</span></div>
        <div class="cups">${s.secrets.map(cup).join('')}</div>
        <div class="next muted">Die verraten sich erst, wenn du sie hast.</div>
      </div>`;
    body.querySelectorAll('.cup').forEach(c => {
      c.onmouseenter = () => showTip(c);
      c.onmouseleave = hideTip;
    });
    body.onscroll = hideTip;
    restyle();
  }

  function showTip(el) {
    const t = byId[el.dataset.id];
    if (!t) return;
    let tip = $('trophy-tip');
    if (!tip) {
      tip = document.createElement('div');
      tip.id = 'trophy-tip';
      $('stage').appendChild(tip);
    }
    const status = t.unlocked ? `Geschafft am ${t.unlocked}` : t.secret ? '' : `${fmt(t.progress)} von ${fmt(t.goal)}`;
    tip.innerHTML = `<b>${escapeHtml(t.title)}</b><div>${escapeHtml(named(t.text))}</div>${status ? `<div class="muted">${escapeHtml(status)}</div>` : ''}`;
    tip.style.display = 'block';
    const stage = $('stage').getBoundingClientRect(), r = el.getBoundingClientRect();
    const left = Math.min(r.left - stage.left, stage.width - tip.offsetWidth - 4 * scale);
    let top = r.bottom - stage.top + 2 * scale;
    if (top + tip.offsetHeight > stage.height) top = r.top - stage.top - tip.offsetHeight - 2 * scale;
    tip.style.left = `${Math.max(2 * scale, left)}px`;
    tip.style.top = `${top}px`;
  }

  function hideTip() {
    const tip = $('trophy-tip');
    if (tip) tip.style.display = 'none';
  }

  return { check, takeLine, count, panel, hideTip, icon };
})();
