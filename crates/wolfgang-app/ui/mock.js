// Stand-in for the Rust side when ui/index.html is opened in a normal browser
// (not inside the app): a short scripted conversation, so the UI can be looked
// at and tested. Inside the app, window.__TAURI__ exists and this does nothing.
//   ?demo=mode|size|confirm|done   start with a dropped pile at that step
//   ?demo=work                       watch Wolfgang work
//   ?panel=settings|presets|about    open a panel
//   ?panel=settings&standards        … with „Meine Standards“ open
//   ?update                          pretend a newer Wolfgang is on GitHub
//   ?update=install                  … and say yes to it
//   ?addon                           the add-on for „Nur aufschreiben“ is installed
//   ?addon=installing                … or is being downloaded
//   ?oton                            oton (the reel in the menu bar) is switched on
//   ?character=ully|burgunde         look at the office as Ully or Burgunde
//   ?check                           paste example.com (⌘V) and get the printout
//   ?panel=trophies                  the trophy shelf (or click the bookcase)
//   ?news | ?news=welcome            new trophies after a run / a pile of them on opening
//   ?normal                          „Normaler Modus“ (with &demo for a dropped pile,
//                                    &demo=photos for photos only, &panel=settings)
'use strict';

if (!window.__TAURI__) {
  window.WolfgangMock = (() => {
    const listeners = {};
    const emit = (ev, payload) => (listeners[ev] || []).forEach(f => f(payload));
    const ask = (node, mood, lines, answers, extra = {}) => ({ type: 'ask', node, mood, lines, answers: answers.map(a => (typeof a === 'string' ? { label: a, current: false } : a)), input: null, can_go_back: true, output: null, ...extra });

    // A real report (wolfgang check example.com), for the printout.
    const exampleReport = "WOLFGANGS SEITEN-CHECK                                 11.11.2026, 16:52\nexample.com\n────────────────────────────────────────────────────────────────────────\n\nERGEBNIS\n! Die Seite bleibt auf http – es gibt keine Weiterleitung auf https.\n✓ DNS ist überall gleich: example.com 104.20.23.154, 172.66.147.243,\n  2606:4700:10::6814:179a, 2606:4700:10::ac42:93f3.\n✓ Alle 4 Adressen von example.com antworten gleich.\n✓ Die Seite lädt (200) in 31 ms: „Example Domain“.\n\nDNS  example.com\n  Zone example.com, Nameserver: elliott.ns.cloudflare.com,\n  hera.ns.cloudflare.com\n\n  Eigene Nameserver der Domain (die Wahrheit):\n    elliott.ns.cloudflare.com  (gültig 5 Min.)\n      104.20.23.154, 172.66.147.243, 2606:4700:10::6814:179a,\n      2606:4700:10::ac42:93f3\n    hera.ns.cloudflare.com  (gültig 5 Min.)\n      104.20.23.154, 172.66.147.243, 2606:4700:10::6814:179a,\n      2606:4700:10::ac42:93f3\n\n  Öffentliche Resolver (was die Welt sieht):\n    Cloudflare (1.1.1.1)  (noch 2 Min.)\n      104.20.23.154, 172.66.147.243, 2606:4700:10::6814:179a,\n      2606:4700:10::ac42:93f3\n    Google (8.8.8.8)  (noch 5 Min.)\n      104.20.23.154, 172.66.147.243, 2606:4700:10::6814:179a,\n      2606:4700:10::ac42:93f3\n    Quad9 (9.9.9.9)  (noch 2 Min.)\n      104.20.23.154, 172.66.147.243, 2606:4700:10::6814:179a,\n      2606:4700:10::ac42:93f3\n\n  Dieser Mac:\n    104.20.23.154, 172.66.147.243, 2606:4700:10::6814:179a,\n    2606:4700:10::ac42:93f3\n\nWEG DER ANFRAGE\n   1  200   31 ms\n      http://example.com/\n      an 2606:4700:10::6814:179a, Server: cloudflare, über Cloudflare\n\nJEDE ADRESSE EINZELN\n  example.com:\n    104.20.23.154                           200  39 ms  cloudflare\n    172.66.147.243                          200  39 ms  cloudflare\n    2606:4700:10::6814:179a                 200  41 ms  cloudflare\n    2606:4700:10::ac42:93f3                 200  37 ms  cloudflare\n\nDIE SEITE\n  http://example.com/\n  Status:          200\n  Titel:           Example Domain\n  WordPress:       nein\n  Suchmaschinen:   erlaubt\n\n────────────────────────────────────────────────────────────────────────\n";
    const characterKey = new URLSearchParams(location.search).get('character') || 'wolfgang';
    const character = { key: characterKey, name: characterKey[0].toUpperCase() + characterKey.slice(1) };
    const views = {
      mode: ask('mode', 'thinking', ['Moin! Zeig mal her, was du da hast.', 'Ich seh 42 Fotos und 6 Schriften.', 'Mit einer Datei kann ich nix anfangen, die lass ich einfach liegen.', 'Wofür brauchst du die Bilder?'],
        ['Fürs Web vorbereiten – klein und schnell', 'Hochwertig behalten – nur ein anderes Format'], { can_go_back: false }),
      size: ask('web_size', 'thinking', ['Wie groß sollen sie werden? Ich mein die längste Seite.'],
        ['Klein (800 px) – für Vorschaubilder', { label: 'Normal (1600 px) – passt fast immer', current: true }, 'Groß (2400 px) – für große Titelbilder'],
        { input: { kind: 'number', placeholder: 'z. B. 1920', unit: 'px', min: 100, max: 8000 } }),
      confirm: ask('confirm', 'happy', ['Also: 42 Fotos fürs Web als WebP, 1600 px, Qualität 80, Name „Kunde Müller“ – Dateinamen wie „kunde-mueller-buero-0001.webp“, dazu 6 Schriften als WOFF2. Landet alles in „Kunde-wolfgang“.', 'Passt das so?'],
        ["Los geht's!", 'Nochmal ändern', 'Lass mal, doch nicht']),
      start: { type: 'start', mood: 'happy', lines: [], output: null },
      done: ask('done', 'proud', ['So, erledigt. 41,7 MB rein, 1,2 MB raus – 98 Prozent gespart.', 'Liegt alles in „Kunde/wolfgang_output“.'],
        ['Als Vorlage merken', `Danke, ${character.name}!`], { can_go_back: false, output: '/Users/du/Kunde/wolfgang_output' }),
      end: { type: 'end', mood: 'happy', lines: ['Bis bald!'], output: '/Users/du/Kunde/wolfgang_output' },
      cancelled: { type: 'cancelled', mood: 'neutral', lines: ['Kein Ding. Wenn du’s dir anders überlegst, ich bin hier.'], output: null },
    };
    const next = { mode: ['size', 'confirm'], size: ['confirm', 'confirm', 'confirm'], confirm: ['start', 'mode', 'cancelled'], done: ['end', 'end'] };
    let node = 'mode', history = [];
    let settings = { web_format: 'webp', max_side: 1600, quality: 80, hq_format: 'jpg', separator: 'dash', video_format: 'mp4', video_size: 1080, video_quality: 'balanced', audio_format: 'mp3', sound: true };
    let presets = [{ name: 'Blog-Bilder', description: 'fürs Web als WebP, 1600 px, Qualität 80' }];
    const addonParam = new URLSearchParams(location.search).get('addon');
    let addon = { installed: addonParam === '', installing: false, size: 574_926_293 };
    let addonTimer = null;
    let oton = { available: true, running: new URLSearchParams(location.search).has('oton'), recording: false, transcribing: false };

    const work = () => {
      const total = 42;
      let done = 0;
      const t = setInterval(() => {
        done++;
        emit('progress', { done, total, current: `Fotos/IMG_${4700 + done}.heic`, fraction: done / total, ok: true });
        if (done === total) { clearInterval(t); node = 'done'; emit('finished', views.done); }
      }, 90);
    };

    // Normal mode: remembered per tab, so switching (which reloads) works in the preview.
    const q = new URLSearchParams(location.search);
    let normalMode = sessionStorage.getItem('normal') ? sessionStorage.getItem('normal') === '1' : q.has('normal');
    const pile = (key, total, known = 0) => ({ key, total, known });
    const deskViews = {
      mixed: {
        piles: [pile('images', 42, 12), pile('videos', 3), pile('audio', 1), pile('pdfs', 1), pile('fonts', 6)], csv_tables: 0, known: 12, fresh: 41,
        unknown: ['Kunde/Notizen.pages', 'Kunde/.DS_Store-alt', 'Kunde/Logo.ai'], duplicates: 1,
        keyword_folders: [{ dir: 'Team', words: 'team meeting koeln' }], folders_without_keywords: ['', 'Buero'], root_name: 'Kunde',
        videos_with_sound: 2, animated_gifs: 1, transparent_gifs: 1, media_tools_missing: false, transcription: addonParam === '',
        output_folder: 'Kunde/wolfgang_output',
      },
      photos: {
        piles: [pile('images', 18)], csv_tables: 0, known: 0, fresh: 18, unknown: [], duplicates: 0,
        keyword_folders: [], folders_without_keywords: [''], root_name: 'Urlaub', videos_with_sound: 0, animated_gifs: 0, transparent_gifs: 0,
        media_tools_missing: false, transcription: false, output_folder: 'Urlaub/wolfgang_output',
      },
    };
    let desk = null;
    const seo = s => s.toLowerCase().replace(/ä/g, 'ae').replace(/ö/g, 'oe').replace(/ü/g, 'ue').replace(/ß/g, 'ss').split(/[^a-z0-9]+/).filter(Boolean);
    const lastRun = { images: { mode: 'web', format: 'webp', max_side: 1600, quality: 80, naming: { prefix: 'Kunde Müller', use_keyword_files: true, folder_keywords: {}, keywords_all: '', separator: 'dash', append_original: false } } };

    const commands = {
      app_prefs: () => ({ normal_mode: normalMode, normal_size: null }),
      set_normal_mode: ({ on }) => { normalMode = on; sessionStorage.setItem('normal', on ? '1' : '0'); return { normal_mode: on }; },
      office_size: () => ({ current: 4, max: 6, default: 4 }),
      set_office_size: ({ scale }) => ({ current: scale, max: 6, default: 4 }),
      desk_drop: ({ paths, add }) => {
        if (add && desk && !paths.length) return desk;
        const kind = (paths[0] || '').split('/').pop();
        desk = { ...(deskViews[kind] || deskViews.mixed), defaults: settings, last_run: lastRun, presets: presets.map(p => ({ name: p.name, settings: lastRun })) };
        return desk;
      },
      desk_clear: () => { desk = null; },
      desk_preview: ({ web }) => {
        const n = web.naming;
        const words = [...seo(n.prefix), ...seo(n.keywords_all || ''), ...(n.append_original ? ['img', '4711'] : []), '0001'];
        const name = n.separator === 'caps' ? words.map(w => w[0].toUpperCase() + w.slice(1)).join('') : words.join(n.separator === 'underscore' ? '_' : '-');
        return `${name}.${web.format}`;
      },
      desk_estimate: ({ settings: s }) => (s.videos ? 'etwa 9 Minuten' : s.video_transcript || s.audio_transcript ? 'etwa 4 Minuten' : null),
      desk_start: () => {
        const total = 30;
        let done = 0;
        const t = setInterval(() => {
          done++;
          emit('progress', { done, total, current: `Kunde/Team/IMG_${4700 + done}.heic`, fraction: done / total, ok: true });
          if (done === total) {
            clearInterval(t);
            emit('desk-finished', { converted: 29, cancelled: false, saved: '41,7 MB → 1,2 MB (97 % kleiner)', duration: '12 Sekunden',
              lines: ['3 Bilder aus PDFs geholt.', '1 Video: Original übernommen, war schon gut gepackt.'],
              failed: [['Kunde/kaputt.heic', 'Das Bild lässt sich nicht lesen']], output: '/Users/du/Kunde/wolfgang_output', output_folder: 'Kunde/wolfgang_output' });
          }
        }, 60);
      },
      save_preset: ({ name }) => { presets = [...presets.filter(p => p.name !== name), { name, description: 'fürs Web als WebP, 1600 px, Qualität 80' }]; return presets.map(p => ({ name: p.name, settings: lastRun })); },
      settings: () => settings,
      set_settings: ({ defaults }) => (settings = defaults),
      presets: () => presets,
      remove_preset: ({ name }) => (presets = presets.filter(p => p.name !== name)),
      about: () => ({ version: '2.1.0 (Vorschau)', cli_installed: false }),
      install_cli: () => { throw 'In der Vorschau geht das nicht.'; },
      idle_line: () => 'Leg mir einfach was auf den Tisch. Bilder, Schriften … ich guck’s mir an.',
      working_line: () => ['Moment, bin dran …', 'Jubdidubdidub. Was? Ja gleich fertig.', 'Pixel sortieren, Bytes rausschütteln …'][Math.floor(Math.random() * 3)],
      drop_files: ({ paths }) => {
        const want = (paths[0] || '').split('/').pop();
        node = views[want] ? want : 'mode';
        history = [];
        if (want === 'work') { node = 'start'; return { ...views.start, lines: ['Los geht’s.'] }; }
        return views[node];
      },
      choose: ({ index }) => {
        history.push(node);
        node = next[node]?.[index] || 'mode';
        if (node === 'start') return views.start;
        return views[node];
      },
      type_answer: () => { history.push(node); node = 'confirm'; return views.confirm; },
      back: () => { node = history.pop() || 'mode'; return views[node]; },
      start: () => { work(); },
      cancel: () => {},
      reveal: () => {},
      pick_files: () => ['/demo/mode'],
      take_pending: () => [],
      character: () => character,
      clipboard_text: () => 'example.com',
      frontend_ready: () => {},
      check_looking: ({ url }) => {
        if (!url.includes('.')) throw `„${url}“ ist keine Adresse, mit der ich was anfangen kann`;
        return `Moment, ich guck mir ${url} mal an …`;
      },
      check_url: () => new Promise(ok => setTimeout(() => ok({ verdict: 'odd', mood: 'thinking', says: "Geht – aber guck mal: Die Seite bleibt auf http – es gibt keine Weiterleitung auf https.", finding: 'Die Seite bleibt auf http – es gibt keine Weiterleitung auf https.', report: exampleReport }), 2500)),
      transcription: () => addon,
      oton_status: () => oton,
      set_oton: ({ on }) => (oton = { ...oton, running: on }),
      install_transcription: () => {
        // Pretends to download the add-on in about 8 seconds.
        if (addon.installing) return addon;
        addon = { ...addon, installing: true };
        let done = 0;
        addonTimer = setInterval(() => {
          done = Math.min(addon.size, done + 30_000_000);
          emit('transcription-progress', { done, total: addon.size });
          if (done === addon.size) { clearInterval(addonTimer); addon = { ...addon, installing: false, installed: true }; emit('transcription-done', { Ok: addon }); }
        }, 400);
        return addon;
      },
      cancel_transcription_install: () => { clearInterval(addonTimer); addon = { ...addon, installing: false }; emit('transcription-done', { Ok: addon }); },
      remove_transcription: () => (addon = { ...addon, installed: false }),
      check_update: () => (new URLSearchParams(location.search).has('update') ? { version: '2.2.0' } : null),
      // `?changelog`: the trophy news after an update; `?changelog=many`: several versions skipped.
      news_pending: ({ mode }) => {
        const p = new URLSearchParams(location.search).get('changelog');
        if (p === null || sessionStorage.getItem('news-seen-' + mode)) return { items: [], more: false };
        const trophies = { version: '2.3.8', text: mode === 'office' ? 'Neu bei mir: Trophäen! Für vieles, was du hier machst, stell ich dir was ins Regal rechts.' : 'Neu im Spiel-Modus: Trophäen für deine Arbeit.', show: 'trophies' };
        if (p !== 'many') return { items: [trophies], more: false };
        return { items: [{ version: '2.4.1', text: mode === 'office' ? 'Meine Vorlagen kann man jetzt umbenennen.' : 'Vorlagen lassen sich jetzt umbenennen.', show: mode === 'office' ? 'presets' : 'settings' }, { version: '2.4.0', text: 'PDFs werden jetzt kleiner.', show: null }, trophies], more: true };
      },
      news_seen: ({ mode }) => { sessionStorage.setItem('news-seen-' + mode, '1'); },
      // `?name=new`: the first start; `?name` (or anything else): someone who knows Wolfgang.
      name_question: () => {
        const p = new URLSearchParams(location.search).get('name');
        if (p === null || sessionStorage.getItem('name-asked')) return null;
        const lines = p === 'new'
          ? ['Ah, Besuch! Ich bin Wolfgang. Das hier ist mein Büro, und die Katze da unten ist Wilma.', 'Wie darf ich dich nennen?']
          : ['Sag mal … wir haben uns nie richtig vorgestellt. Meinen Namen kennst du ja, deinen hab ich nie mitbekommen.', 'Wie darf ich dich nennen?'];
        return { lines, max_len: 24 };
      },
      name_answer: ({ name }) => {
        const n = commands.set_user_name({ name });
        return n ? [`${n}. Schöner Name, hab ich mir gemerkt.`, 'Leg mir einfach was auf den Tisch, wenn du so weit bist.']
          : ["Auch gut, dann bleibt's beim Du.", "Falls du's dir anders überlegst: Am Computer da drüben kannst du ihn jederzeit eintragen."];
      },
      user_name: () => sessionStorage.getItem('user-name'),
      set_user_name: ({ name }) => {
        sessionStorage.setItem('name-asked', '1');
        const n = (name || '').replace(/[{}\s]+/g, ' ').trim().slice(0, 24);
        const tidy = n && n[0].toUpperCase() + n.slice(1);
        tidy ? sessionStorage.setItem('user-name', tidy) : sessionStorage.removeItem('user-name');
        return tidy || null;
      },
      // `?greet`: the first greeting of the day, once per browser tab.
      greeting_line: () => {
        if (!new URLSearchParams(location.search).has('greet') || sessionStorage.getItem('greeted')) return null;
        sessionStorage.setItem('greeted', '1');
        const n = sessionStorage.getItem('user-name');
        return n ? `Moin, ${n}! Kaffee ist schon durch.` : 'Moin! Kaffee ist schon durch.';
      },
      trophy_line: ({ key, title, count, level }) => ({
        one: `Guck mal ins Regal: „${title}“ steht jetzt da.`,
        several: `${count} neue Trophäen fürs Regal! Zuletzt: „${title}“.`,
        while_away: `Schön, dass du wieder im Büro bist! In der Zwischenzeit sind ${count} Trophäen dazugekommen – guck mal ins Regal.`,
        pile: `${count} neue Trophäen auf einmal! Mein Regal wird langsam voll.`,
        level_up: `Glückwunsch, du bist aufgestiegen: Stufe ${level}, ${title}!`,
        level_up_too: `Und du bist jetzt Stufe ${level}: ${title}.`,
      })[key] || '',
      install_update: () => new Promise(() => {
        // Pretends to download 18 MB; in the real app Wolfgang restarts at the end.
        const total = 18_000_000;
        let done = 0;
        const t = setInterval(() => { done = Math.min(total, done + 900_000); emit('update-progress', { done, total }); if (done === total) clearInterval(t); }, 100);
      }),
    };

    // The trophy shelf: a few boards with made-up numbers.
    const ladder = (group, name, unit, verb, have, tiers) => {
      const n = tiers.length;
      return {
        group, name, amount: `${have.toLocaleString('de-DE')} ${unit}`,
        trophies: tiers.map(([goal, title], i) => ({
          id: `${group}-${goal}`, title, text: `${goal.toLocaleString('de-DE')} ${unit} ${verb}`, secret: false,
          rank: i + 1 === n ? 3 : i * 10 < n * 4 ? 0 : i * 4 < n * 3 ? 1 : 2,
          unlocked: have >= goal ? '3.12.2026' : null, progress: Math.min(have, goal), goal,
        })),
      };
    };
    const secret = (id, title, text, got) => ({ id, title: got ? title : '???', text: got ? text : 'Ein Geheimnis. Mach einfach weiter.', secret: true, rank: 4, unlocked: got ? '24.12.2026' : null, progress: got ? 1 : 0, goal: 1 });
    const shelf = () => ({
      rank: { level: 7, title: 'Azubi', xp: 1420, start: 1300, next: 1700, next_title: 'Fachkraft ab Stufe 8' },
      since: 'seit 27.11.2026', unlocked: 23, total: 152,
      numbers: [['Runden', '57'], ['Dateien', '3.412'], ['Bilder', '3.140'], ['Gesprochen', '12×'], ['Gespart', '4,7 GB'], ['Tage', '31']],
      boards: [
        ladder('runs', 'Runden', 'Runden', 'mit dir gedreht', 57, [[1, 'Der erste Stapel'], [10, 'Eingearbeitet'], [50, 'Stammkundschaft'], [100, 'Hundert Runden'], [200, 'Zweihundert'], [300, 'Dreihundert'], [400, 'Vierhundert'], [500, 'Halbes Tausend'], [750, 'Dreiviertel'], [1000, 'Tausendsassa'], [2000, 'Zweitausend'], [3000, 'Dreitausend'], [5000, 'Fünftausend'], [10000, 'Zehntausend Runden']]),
        ladder('images', 'Bilder', 'Bilder', 'umgewandelt', 3140, [[1, 'Klick!'], [10, 'Ein Fotostreifen'], [50, 'Diashow'], [100, 'Fotoalbum'], [250, 'Bildband'], [500, 'Galerie'], [1000, 'Tausend Bilder'], [2500, 'Ausstellung'], [5000, 'Bildarchiv'], [10000, 'Zehntausend Bilder'], [25000, 'Museum'], [50000, 'Bilderflut'], [100000, 'Hunderttausend Bilder'], [250000, 'Pixelozean'], [500000, 'Halbe Million Bilder']]),
        ladder('talks', 'Aufgeschrieben', 'Mal', 'mit {name} gesprochen', 12, [[1, 'Ich bin ganz Ohr'], [5, 'Plauderstunde'], [10, 'Gesprächspartner'], [25, 'Stammtisch'], [50, 'Vertrauensperson'], [100, 'Hundert Gespräche'], [200, 'Protokollführung'], [300, 'Sitzungsmarathon'], [400, 'Die Stimme im Büro'], [500, 'Fünfhundert Gespräche'], [750, 'Dauergast im Ohr'], [1000, 'Tausend und ein Gespräch']]),
        ladder('fonts', 'Schriften', 'Schriften', 'zu WOFF2 gepackt', 0, [[1, 'Schriftsetzer'], [10, 'Setzkasten'], [50, 'Schriftmusterbuch'], [100, 'Typo-Nerd'], [250, 'Druckerei'], [500, 'Gutenberg'], [1000, 'Font-Foundry']]),
        ladder('tables', 'Tabellen', 'Tabellen', 'umgewandelt', 600, [[1, 'Zellenkunde'], [10, 'Kalkulation'], [50, 'Controlling'], [100, 'Buchhaltung'], [500, 'Excel-Flüsterer']]),
      ],
      secrets: [secret('wilma-1', 'Katzenmensch', 'Wilma gestreichelt', true), secret('xmas', 'Stille Nacht', 'An Heiligabend umgewandelt', true), ...Array.from({ length: 25 }, (_, i) => secret(`s${i}`, '', '', false))],
    });
    const newsParam = q.get('news');
    let newsGiven = false;
    const news = () => {
      if (newsGiven || newsParam === null) return { achievements: [], rank: null };
      newsGiven = true;
      const s = shelf(), all = s.boards.flatMap(b => b.trophies).filter(t => t.unlocked);
      return newsParam === 'welcome'
        ? { achievements: all, rank: s.rank }
        : { achievements: [all[0], s.secrets[0]], rank: s.rank };
    };
    Object.assign(commands, { stats_shelf: shelf, stats_news: news, stats_event: () => {} });

    if (addonParam === 'installing') setTimeout(() => commands.install_transcription(), 200);

    return {
      invoke: (cmd, args = {}) => new Promise((ok, err) => setTimeout(() => { try { ok(commands[cmd](args)); } catch (e) { err(e); } }, 30)),
      listen: (ev, f) => { (listeners[ev] ||= []).push(f); },
      onDrop: f => {
        // Normal browser drag & drop (no real paths, but enough to try the flow).
        addEventListener('dragenter', e => { e.preventDefault(); f({ type: 'enter' }); });
        addEventListener('dragover', e => { e.preventDefault(); f({ type: 'over' }); });
        addEventListener('dragleave', e => { if (!e.relatedTarget) f({ type: 'leave' }); });
        addEventListener('drop', e => { e.preventDefault(); f({ type: 'drop', paths: [...e.dataTransfer.files].map(x => x.name) }); });
      },
    };
  })();
}
