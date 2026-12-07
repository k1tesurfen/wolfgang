<p align="center">
  <img src="docs/readme/screenshot.png" alt="Die Wolfgang-App: Wolfgang sitzt in seinem Pixel-Büro hinter dem Schreibtisch und sagt „Leg mir einfach was auf den Tisch. Bilder, Videos, Musik, PDFs, Tabellen, Schriften … ich guck's mir an.“ Vor dem Schreibtisch schläft Wilma, die orange Bürokatze, in ihrem Körbchen. Unten links der ?-Knopf, unten rechts „Dateien auswählen …“" width="100%">
</p>

<h1 align="center">Wolfgang</h1>

<p align="center">
  <b>Wolfgang wandelt um, damit du's nicht musst.</b><br>
  Bilder, Videos, Audio, PDFs, Tabellen und Schriften – fürs Web oder fürs Archiv.<br>
  Dazu: Besprechungen aufnehmen und aufschreiben, Webseiten prüfen.<br>
  <sub>Für Macs mit Apple-Chip · macOS 14 oder neuer · Deutsch · ganz ohne Zusatzinstallationen</sub>
</p>

<p align="center">
  <a href="https://github.com/k1tesurfen/wolfgang/releases/latest/download/Wolfgang.dmg"><img src="https://img.shields.io/badge/Wolfgang_herunterladen-f%C3%BCr_Macs_mit_Apple--Chip-8a5a35?style=for-the-badge" alt="Wolfgang herunterladen (für Macs mit Apple-Chip)" height="40"></a><br>
  <img src="https://img.shields.io/github/v/release/k1tesurfen/wolfgang?label=neueste%20Version&style=flat-square&color=8a5a35" alt="neueste Version">
</p>

---

> *„Moin! Leg mir einfach was auf den Tisch. Bilder, Videos, Musik, Tabellen, Schriften … ich guck's mir an.
> Kaffee ist da, Zeit hab ich auch.“*
> — Wolfgang

Wolfgang ist ein gemütlicher Typ mit Dutt, Vollbart, Brille und gestreifter Strickjacke. Er sitzt
in seinem kleinen Pixel-Büro, trinkt Kaffee und kümmert sich um all das, wofür man sonst fünf
verschiedene Programme und eine Suchmaschine bräuchte. Du ziehst ihm deine Dateien auf den
Schreibtisch, er stellt dir ein paar Fragen – und kurz darauf liegt alles fertig in einem Ordner
daneben. **Deine Originale fasst er dabei nie an.**

## Was Wolfgang kann

<table><tr><td width="50%"><a href="#1-dateien-umwandeln"><b>Dateien umwandeln</b></a><br>Bilder, Videos, Audio, PDFs, Tabellen und Schriften – fürs Web oder fürs Archiv</td><td width="50%"><a href="#2-besprechungen-aufschreiben"><b>Besprechungen aufschreiben</b></a><br>aus einer Aufnahme wird Text, komplett auf deinem Mac</td></tr><tr><td width="50%"><a href="#3-besprechungen-aufnehmen-oton"><b>Besprechungen aufnehmen: oton</b></a><br>klicken, reden, klicken – das Transkript ist sofort da</td><td width="50%"><a href="#4-webseiten-prüfen"><b>Webseiten prüfen</b></a><br>⌘V mit einer Adresse: DNS, Server oder WordPress?</td></tr></table>

### 1. Dateien umwandeln

Dateien oder ganze Ordner ins Fenster ziehen, Wolfgang fragt kurz nach, was du willst, und legt alles
fertig in einen Ordner `wolfgang_output`. Mehr dazu unter [Gut zu wissen beim Umwandeln](#gut-zu-wissen-beim-umwandeln).

| Du gibst ihm | Er macht daraus |
|---|---|
| **Bilder** – fürs Web | WebP oder AVIF, auf die richtige Größe gebracht, ohne Metadaten (auch kein GPS), mit Dateinamen, die Google mag: `hotel-seeblick-terrasse-0001.webp` |
| **Bilder** – hochwertig | nur ein anderes Format (JPG, WebP, AVIF, PNG) – Originalgröße, Farbprofil bleibt erhalten |
| **Videos** | MP4 (läuft überall) oder WebM (kleiner), in 720p, 1080p oder Originalgröße, auf Wunsch ohne Ton und mit Vorschaubild. iPhone-Videos in HDR sehen danach nicht flau aus. Animierte GIFs werden auch zu Videos – viel kleiner, gleicher Look |
| **Audio** | MP3 oder AAC – passend eingestellt für Sprache (Podcast, Interview) oder Musik. Sprache wird dabei gleich laut gemacht: die leise und die laute Aufnahme klingen hinterher gleich |
| **PDFs** | holt die Fotos und Grafiken heraus – so, wie sie drin sind, Seite für Seite nummeriert. Oder macht das ganze PDF kleiner für den Download: aus der 30-MB-Druckdatei wird eine handliche fürs Web |
| **Tabellen** | Excel (auch alte XLS und LibreOffice-ODS) wird CSV – ein Blatt, eine Datei –, und CSV wird Excel. Dabei rät Excel nichts um: Postleitzahlen behalten ihre Null vorne, und nichts wird zum Datum, was keins ist |
| **Schriften** | TTF, OTF und WOFF werden zu WOFF2 – eins zu eins, nichts wird weggelassen, und hinterher Glyphe für Glyphe nachgeprüft |

<details>
<summary><b>Er liest fast alles</b> – alle Formate zeigen</summary>

JPG, PNG, HEIC, AVIF, WebP, GIF, TIFF und Kamera-RAW (CR2, CR3, NEF, ARW, DNG) ·
MP4, MOV, M4V, MKV, WebM, AVI, MTS, MPG, WMV, 3GP ·
WAV, AIFF, FLAC, M4A, MP3, AAC, OGG, Opus, CAF, WMA ·
PDF · XLSX, XLS, ODS, CSV · TTF, OTF, WOFF

</details>

### 2. Besprechungen aufschreiben

Eine Aufnahme hinlegen (Video oder Audio), und Wolfgang schreibt auf, was gesagt wird – als
Textdatei, auf Wunsch mit Zeitangaben. Läuft komplett auf deinem Mac, nichts geht ins Internet.
[Mehr dazu](#besprechungen-aufschreiben)

### 3. Besprechungen aufnehmen: oton

Eine Tonband-Spule in der Menüleiste: klicken, aufnehmen, nochmal klicken – das Transkript ist
sofort fertig, mit einem Klick für Gemini kopiert. [Mehr dazu](#besprechungen-aufnehmen-oton)

### 4. Webseiten prüfen

Adresse kopieren, ⌘V drücken: Wolfgang prüft DNS, Weiterleitungen und jeden Server einzeln und sagt,
ob's am DNS, am Server oder an WordPress liegt – mit einem Bericht zum Kopieren.
[Mehr dazu](#webseiten-prüfen-guck-mal-die-seite)

### Und so benutzt du ihn

- als **App** mit Pixel-Büro, in dem du mit Wolfgang redest (und Trophäen sammelst) –
  oder im **Normalen Modus** als schlichtes Werkzeug ohne Spiel
- als **Kommandozeile** `wolfgang` für Skripte und Terminal-Fans. App und Kommandozeile führen
  dasselbe Gespräch und teilen sich Einstellungen und Vorlagen.

Was er alles kann, zeigt Wolfgang auch selbst: der **?**-Knopf unten links.

---

## So kommst du zu Wolfgang

<p>
  <a href="https://github.com/k1tesurfen/wolfgang/releases/latest/download/Wolfgang.dmg"><img src="https://img.shields.io/badge/Wolfgang_herunterladen-f%C3%BCr_Macs_mit_Apple--Chip-8a5a35?style=for-the-badge" alt="Wolfgang herunterladen (für Macs mit Apple-Chip)" height="40"></a>
</p>

**Was dein Mac braucht:**

- einen **Apple-Chip** (M1, M2, M3, M4 …). Auf Macs mit Intel-Prozessor läuft Wolfgang nicht.
- **macOS 14 Sonoma** oder neuer

Nachschauen kannst du das im Apple-Menü (oben links) → **Über diesen Mac**: Steht bei „Chip“ etwas mit
„Apple M…“ und bei „macOS“ eine 14 oder höher, passt alles.

1. Auf den Knopf oben klicken – das lädt `Wolfgang.dmg`, immer die neueste Version.
   (Ältere Versionen gibt's auf der [Releases-Seite](../../releases).)
2. Die Datei öffnen und **Wolfgang** in den Ordner **Programme** ziehen.
3. Wolfgang starten. Beim allerersten Mal braucht macOS einen kleinen Schubs (siehe unten).

Mehr musst du nicht installieren – kein Homebrew, kein ffmpeg, nichts. Wolfgang bringt alles mit.

### Der erste Start

Wolfgang ist (noch) nicht von Apple beglaubigt. macOS sagt deshalb beim ersten Start etwas wie
„Wolfgang kann nicht geöffnet werden, da Apple nicht überprüfen kann …“. Kein Grund zur Sorge:

1. Den Hinweis mit **Fertig** schließen.
2. **Systemeinstellungen → Datenschutz & Sicherheit** öffnen und ganz nach unten scrollen.
3. Bei „Wolfgang wurde blockiert …“ auf **Dennoch öffnen** klicken und bestätigen.

Das ist nur einmal nötig. Wer's lieber im Terminal mag:

```bash
xattr -dr com.apple.quarantine /Applications/Wolfgang.app
```

### Neue Versionen

Um Updates musst du dich nicht kümmern. Wolfgang schaut beim Start selbst nach, und wenn es
was Neues gibt, fragt er: *„Psst – es gibt 'nen neuen Wolfgang …“* Ein Klick, kurz warten,
fertig. Wer „Später“ sagt, findet das Angebot wieder, wenn man auf Wolfgang klickt.
(Das klappt ab Version 2.1. Von 2.0 aus einmal die neue `.dmg` von Hand installieren.)

Nach einem Update erzählt Wolfgang einmal kurz, was er jetzt Neues kann (im normalen Modus steht
es unten rechts in einer kleinen Notiz). Mit „Alles klar“ oder × ist es weg.

---

## Ein Besuch bei Wolfgang

<p align="center">
  <img src="docs/readme/moods.png" alt="Wolfgang in sechs Stimmungen: fröhlich, nachdenklich, überrascht, lachend, skeptisch, verlegen" width="100%">
</p>

Zieh Dateien oder ganze Ordner ins Fenster – direkt auf seinen Schreibtisch – oder aufs
Dock-Symbol. Kein Fan von Ziehen? Dann klick auf den Schreibtisch oder drück **⌘O** und such dir
im Finder-Fenster Dateien oder Ordner aus. Wolfgang guckt sich den Stapel an und erzählt dir, was er sieht:

> *„Ich seh 42 Fotos, 3 Videos und eine Schrift. Mit einer Datei kann ich nix anfangen,
> die lass ich einfach liegen.“*

Dann fragt er nach, was er wissen muss – erst zu den Fotos, dann zu den Videos, dann zum Audio.
Nicht mehr als nötig: Schriften brauchen gar keine Fragen, und wenn keins der Videos Ton hat,
fragt er auch nicht danach. Kurz vor dem Loslegen fasst er alles zusammen:

> *„Also: 42 Fotos fürs Web als WebP, 1600 px, Qualität 80 – Dateinamen wie
> „hotel-seeblick-0001.webp“ und 3 Videos als MP4, 1080p, mit Ton und Vorschaubild,
> dazu eine Schrift als WOFF2. Landet alles in „Hotel/wolfgang_output“. Passt das so?“*

Während er arbeitet, tippt er, stempelt und nippt am Kaffee. Danach reicht er dir den Ordner
rüber – mit „📂 Im Finder zeigen“ bist du direkt da.

| Was | Wie |
|---|---|
| Dateien auswählen | auf den **Schreibtisch** klicken, **⌘O** oder „Dateien auswählen …“ |
| Antworten | anklicken, oder **↑ ↓** und **Enter**, oder gleich die Nummer **1–9**. **Esc** = zurück, **Leertaste** = Wolfgangs Text sofort ganz zeigen |
| Eigene Antwort | „✎ Selbst eintippen …“, z. B. eine eigene Größe |
| „So wie letztes Mal“ | Wolfgang merkt sich deine letzte Wahl – für Fotos, Videos und Audio jeweils einzeln |
| Vorlagen | nach getaner Arbeit „Als Vorlage merken“; ansehen und löschen über das **Klemmbrett** |
| Einstellungen | auf den **Computer** klicken: Normaler Modus, Geräusche, Bürogröße, das Zusatzmodul fürs Aufschreiben – und eingeklappt unter „Meine Standards“ die Lieblingsformate für Bilder, Videos und Audio, Größe, Qualität und Schreibweise |
| Über Wolfgang | auf **Wolfgang selbst** klicken – dort gibt's auch die Kommandozeile |
| Kaffeepause | auf die **Tasse** klicken |
| Wilma | die orange Bürokatze wohnt in ihrem Kissen unterm Schreibtisch. Meistens schläft sie, manchmal macht sie eine Runde durchs Büro. Streicheln: draufklicken |
| Größer / kleiner | **⌘+** / **⌘−** oder „Bürogröße“ in den Einstellungen (Wolfgang merkt sich die Größe), **⌘0** = Standard |
| Hilfe und alle Tastenkürzel | der gelbe **?**-Knopf unten links, oder die Taste **?** |

**Für Tastatur- und Vim-Leute:** Wolfgang lässt sich komplett ohne Maus bedienen. Zusätzlich zu den
Pfeiltasten gibt's **j k** (runter, rauf), **l** (antworten), **h** (zurück), **g G** (erste, letzte
Antwort), **i** oder **/** (selbst eintippen), **o** (Dateien auswählen), **s** (Einstellungen),
**p** (Vorlagen), **q** (Fenster zu) und **Ctrl-[** wie Esc. In den Einstellungen gehen
**j k** durch die Zeilen und **h l** durch die Knöpfe, **Enter** drückt. Wer nur die Maus nimmt,
merkt davon nichts, und solange du in einem Textfeld tippst, sind die Buchstaben ganz normal Buchstaben.

### Lieber ohne Spiel: der normale Modus

Nicht jeder hat Lust auf Pixel-Büro und Gespräch. In den Einstellungen schaltet **„Normaler Modus“**
Wolfgang zu einem schlichten, dunklen Werkzeug um – gleiche Umwandlung, kein Büro, keine Figur.
Eine große Ablagefläche in der Mitte; nach dem Ablegen gibt es eine Karte pro Stapel (Fotos,
Videos, Audio, PDFs …). Auf jeder Karte wählst du zuerst, was passieren soll – fürs Web,
hochwertig, MP4, aufschreiben … –, dann klappen die passenden Einstellungen auf, vorbelegt wie
beim letzten Mal. Oben gibt es die Vorlagen, unten rechts **Konvertieren**. **⌘V** auf der leeren
Fläche prüft eine Webseite. Zurück ins Büro geht's in den Einstellungen (Zahnrad unten links,
oder **⌘,**) mit „Spiel-Modus“. Das Fragezeichen daneben zeigt, was Wolfgang alles kann. Jede App
merkt sich ihren Modus und ihre Fenstergröße.

---

## Gut zu wissen beim Umwandeln

**Wohin kommt alles?** Immer in einen Ordner `wolfgang_output` dort, wo deine Dateien liegen:
Gibst du Wolfgang einen Ordner, landet `wolfgang_output` *in* diesem Ordner. Gibst du ihm einzelne
Dateien (zum Beispiel ein Video), liegt `wolfgang_output` direkt *daneben*. Unterordner werden
gespiegelt, Schriften landen unter `fonts/`.

**Dateinamen für Web-Bilder** setzen sich zusammen aus `[Vorsilbe]-[Stichworte]-[alter Name]-[Nummer]`.
Umlaute werden zu `ae`, `oe`, `ue`, `ss`, die Nummer zählt pro Ordner in Finder-Reihenfolge.

**Stichworte:** Liegt in einem Bilderordner eine `.txt`-Datei mit Stichworten (eins pro Zeile),
nimmt Wolfgang die. Sonst fragt er: *„Worum geht's auf den Bildern?“*

**Videos und Audio** behalten ihren Namen, nur websicher: „Drohne Strand FINAL.MOV“ wird
`drohne-strand-final.mp4`, das Vorschaubild liegt als `drohne-strand-final.webp` daneben. Bei
Videos fliegen alle Metadaten raus (auch der Aufnahmeort), bei Audio bleiben Titel und Interpret
drin. WebM braucht deutlich länger als MP4 – der Fortschrittsbalken läuft auch innerhalb eines
langen Videos weiter, und „Abbrechen“ hört sofort auf.

**Lange Videos:** Bevor er loslegt, sagt Wolfgang, wie lange es ungefähr dauert („Das dauert
etwa 9 Minuten. Zeit für 'nen Kaffee.“). WebM braucht dabei ein Vielfaches von MP4.

**Schon gut gepackte Videos:** Wird ein Video beim Umwandeln größer als vorher und läuft das
Original schon so im Web, nimmt Wolfgang einfach das Original – ohne Metadaten und so, dass es
sofort losspielt. Sonst behält er seine Fassung und sagt Bescheid.

**Animierte GIFs** werden zu Videos. Haben sie durchsichtige Stellen, fragt Wolfgang, ob da Weiß
oder Schwarz hin soll (MP4 kann keine Transparenz). Damit sie auf der Webseite wie GIFs laufen,
brauchen sie `autoplay muted loop playsinline`. Nicht animierte GIFs bleiben Bilder.

**PDFs:** Wolfgang holt die Bilder raus, ohne sie anzufassen: JPGs bleiben Byte für Byte JPGs,
alles andere wird PNG. `Broschüre.pdf` → Ordner `broschuere/` mit `broschuere-seite-01-1.jpg`, `broschuere-seite-01-2.png` …
Der PDF-Name steckt in jedem Bild, damit man es auch woanders noch wiederfindet (lange Namen
kürzt Wolfgang auf etwa 40 Zeichen).
Winzige Schnipsel (Linien, Icons) und Logos, die auf jeder Seite wiederkommen, lässt er weg.

**PDFs kleiner machen:** Bei PDFs fragt Wolfgang, was passieren soll: die Bilder rausholen oder
*„Kleiner machen – für den Download“*. Dann werden zu große Bilder im PDF auf höchstens 2000 Pixel
verkleinert (eine volle A4-Seite in guter Bildschirmqualität) und als JPEG gepackt, Druckfarben (CMYK)
werden zu Bildschirmfarben. Was Illustrator und InDesign heimlich mitspeichern (oft der größte Teil
der Datei) und Seitenvorschaubilder fliegen raus. Text, Schriften und Vektorgrafik bleiben, wie sie
sind – Text bleibt also auswählbar und durchsuchbar. Strichzeichnungen, Logos und Scans in Schwarzweiß
bleiben scharf. Bringt das weniger als 5 %, legt Wolfgang das Original unverändert hin. Mit Passwort
geschützte oder digital unterschriebene PDFs fasst er nicht an (die Unterschrift wäre danach ungültig).

**Tabellen:** Aus einer Excel-Datei wird eine CSV pro Blatt (leere und ausgeblendete Blätter lässt
Wolfgang weg; das gilt auch für alte XLS- und LibreOffice-ODS-Dateien). Bei nur einem Blatt heißt sie wie die Datei (`Kontakte.xlsx` → `kontakte.csv`), bei
mehreren gibt's einen Ordner: `Preise 2024.xlsx` → `preise-2024/preise-2024-einkauf.csv`, `preise-2024-verkauf.csv` …
Die CSV ist so, wie Importe (Shop, CMS, Newsletter) sie erwarten: UTF-8, Kommas, Punkt in Zahlen,
Datum als `2024-03-01`. Umgekehrt liest Wolfgang CSV mit Komma, Semikolon oder Tab, in UTF-8 oder
im alten Windows-Format (wie deutsches Excel es speichert), und macht daraus eine Excel-Datei.
Dabei entscheidet Wolfgang selbst, was eine Zahl ist: nur echte Zahlen (`12`, `3,50` in
Semikolon-Dateien) werden Zahlen, alles andere bleibt genau so stehen – `01067`, `1-2`, `01.03.2024`.

**Nochmal ablegen:** Gibst du Wolfgang denselben Ordner noch einmal, erkennt er, was schon fertig
ist – *„Moment, die kenn ich doch!“* – und macht auf Wunsch nur die neuen Dateien.

**Schriften** werden nach ihren eigenen Angaben benannt (`inter-700-italic.woff2`).

**Einstellungen und Vorlagen** liegen in `~/Library/Application Support/Wolfgang/settings.json`
und gelten für App und Kommandozeile gemeinsam.

---

## Mehr als umwandeln

### Besprechungen aufschreiben

Leg die Aufnahme auf den Tisch (Video oder Audio) und nimm bei der ersten Frage die letzte Antwort, *„Nur aufschreiben, was gesagt wird“*. Wolfgang fragt dann
noch, ob vor jedem Absatz eine Zeitangabe stehen soll (`[00:12:30]`), und legt eine Textdatei mit
dem Namen der Aufnahme in `wolfgang_output`. Eine Stunde Besprechung dauert etwa 4 Minuten.
Er hört auf Deutsch zu (englische Wörter dazwischen schreibt er englisch) und überspringt
Wartemusik. Wer spricht, schreibt er nicht dazu, und Namen und Fachwörter schreibt er nach Gehör –
lies da lieber nochmal drüber. Dafür braucht er einmal ein Zusatzmodul (575 MB): in den
Einstellungen (**Computer**) bei „Besprechungen aufschreiben“ auf *Installieren*. Alles läuft auf
deinem Mac, die Aufnahme verlässt ihn nicht.

### Besprechungen aufnehmen: oton

**oton** kommt mit Wolfgang: eine kleine Tonband-Spule in der Menüleiste. Einschalten unter
**Einstellungen → Aufnahme in der Menüleiste** (braucht das Zusatzmodul fürs Aufschreiben).

1. **Klick** auf die Spule: oton nimmt auf, die Spule dreht sich.
2. **Nochmal klicken**: Aufnahme fertig, oton schreibt sofort auf, was gesagt wurde.
3. Mitteilung **„Transkript fertig“** → **Für Gemini kopieren**: Prompt und Transkript liegen in der Zwischenablage.
4. In [Gemini](https://gemini.google.com/app) einfügen, Enter.

oton läuft für sich: Die Aufnahme geht weiter, wenn Wolfgang zu ist, und es startet bei der Anmeldung
mit. **Rechtsklick** auf die Spule öffnet das Menü (Mikrofon wählen, letzte Transkripte, Prompt
bearbeiten, Einrichtung). Im Terminal: `ot start`, `ot stop`, `ot copy`, `ot list`, `ot mic`
(einrichten über Rechtsklick → Einrichtung). Alfred: Stichwort `ot`.

Transkripte liegen in `~/oton/transcriptions`, die Aufnahmen in `~/oton/recordings`. Aufnahme und
Aufschreiben laufen komplett auf deinem Mac; erst wenn du das Transkript in Gemini einfügst, verlässt
es den Rechner. Wer andere aufnimmt, fragt vorher.

Updates kommen mit Wolfgang – nie mitten in einer Aufnahme. Die frühere eigene oton-App ersetzt Wolfgang
beim ersten Start von selbst (Mikrofon-Erlaubnis und Einstellungen bleiben).

### Webseiten prüfen („Guck mal, die Seite“)

Eine Adresse kopieren (`kunde.de`, `https://www.kunde.de/kontakt` …)
und im leeren Büro ⌘V drücken. Wolfgang fragt die eigenen Nameserver der Domain (die Wahrheit),
Cloudflare, Google, Quad9 und den Mac selbst – sehen die etwas anderes, ist eine DNS-Änderung noch
nicht überall angekommen, und er sagt, wie lange das noch dauern kann. Dann folgt er der Anfrage
Schritt für Schritt bis zur Seite und schreibt dazu, wer jeweils umgeleitet hat (WordPress und Yoast
verraten sich, Cloudflare und der Webserver auch). Jede Adresse der Domain fragt er einzeln, auch
IPv6 – ein alter AAAA-Eintrag, der noch auf den früheren Server zeigt, fällt so auf. Auf der Seite
selbst guckt er nach Fehlern, WordPress' Wartungsmodus und `noindex` – und ob da überhaupt die
Website kommt: Eine Standardseite von nginx oder Apache, die Platzhalterseite von Plesk oder cPanel,
eine Parkseite, eine nackte Dateiliste, PHP als Quelltext oder ein WordPress ohne seine Datenbank
antworten auch mit 200, das erkennt er (auch einzeln pro Adresse, falls nur ein Server die Domain
nicht kennt). Er sagt, womit die Seite gebaut ist (WordPress, Astro, TYPO3 …); eine fast leere Seite,
an der nichts davon zu erkennen ist, nennt er verdächtig. Oben sagt er in einem Satz,
was los ist; darunter kommt der Bericht wie frisch aus dem Nadeldrucker – zum Scrollen, Kopieren
(etwa für die Mail an den Hoster) und mit × wieder weg. Geprüft wird von deinem Netz aus; Zertifikate
schaut er sich nicht an (die erneuern sich bei euch von selbst).

---

## Wolfgang im Terminal

In der App auf **Wolfgang** klicken → **Installieren**. macOS fragt einmal nach deinem Passwort,
danach gibt es den Befehl `wolfgang` in jedem Terminal. Dort führt er dasselbe Gespräch wie in der
App, nur mit Pfeiltasten – und mit seinem Porträt in bunten Klötzchen:

```bash
wolfgang ~/Bilder/Urlaub          # Wolfgang fragt, was du willst
wolfgang                          # Ordner ins Fenster ziehen oder Enter für den aktuellen
```

Optionen beantworten seine Fragen vorab. Mit `--yes` (oder in Skripten) fragt er gar nicht:

```bash
wolfgang --web -f avif -d 1600 -n "Hotel Seeblick" ~/Bilder/Hotel
wolfgang --hq -f png ~/Scans
wolfgang --only fonts ~/Projekt
wolfgang --only videos --video-format webm --video-size 720 --no-sound ~/Filme/Loop
wolfgang --audio speech ~/Podcast
wolfgang -p "Blog-Bilder" --yes ~/Bilder/Neu
wolfgang --json --yes ~/Bilder | jq .        # eine JSON-Zeile pro Ereignis
```

<details>
<summary><b>Alle Optionen</b></summary>

| Option | Bedeutung |
|---|---|
| `--web` / `--hq` | Bilder fürs Web vorbereiten / hochwertig behalten |
| `-f, --format` | `webp`, `avif` (Web) oder `jpg`, `png`, `webp`, `avif` (hochwertig) |
| `-d, --size` | längste Seite in Pixeln (Web, Standard 1600) |
| `-q, --quality` | 1–100 (Web, Standard 80) |
| `-n, --name` | Vorsilbe für die Dateinamen |
| `-k, --keywords` | Stichworte für Ordner ohne Stichwortzettel |
| `-s, --separator` | `dash` (bild-name), `underscore` (bild_name), `caps` (BildName) |
| `-a, --append` | alten Dateinamen mit in den neuen Namen |
| `--video-format` | `mp4` (Standard) oder `webm` |
| `--video-size` | `720`, `1080` (Standard), `original` oder die kürzere Seite in Pixeln |
| `--video-quality` | `smaller`, `balanced` (Standard), `nicer` |
| `--no-sound` / `--no-poster` | Videos ohne Ton / ohne Vorschaubild |
| `--gif-background` | was hinter durchsichtige Stellen animierter GIFs kommt: `white` (Standard) oder `black` |
| `--audio-format` | `mp3` (Standard) oder `aac` |
| `--audio` | was drauf ist: `speech` (wird gleich laut gemacht), `music` (Standard), `best` |
| `--video-format transcript`, `--audio-format transcript` | nur aufschreiben, was gesagt wird (braucht das Zusatzmodul) |
| `--pdf` | bei PDFs `pictures` (Bilder rausholen, Standard) oder `smaller` (kleiner für den Download) |
| `--timestamps` / `--no-timestamps` | beim Aufschreiben Zeitangaben vor jeden Absatz (Standard) / keine |
| `-p, --preset` | gespeicherte Vorlage benutzen |
| `--only images\|videos\|audio\|pdfs\|tables\|fonts` | nur einen Stapel bearbeiten |
| `--all` | auch schon Umgewandeltes nochmal machen |
| `-y, --yes` | nicht fragen |
| `--json` | maschinenlesbare Ausgabe |

Weitere Befehle: `wolfgang check kunde.de` (eine Webseite prüfen, `--json` für Skripte; Exit-Code 1,
wenn er ein Problem findet), `wolfgang transcription` (`install`, `remove`: das Zusatzmodul fürs Aufschreiben),
`wolfgang presets`, `wolfgang settings`, `wolfgang settings set web-format avif`
(Schlüssel: `web-format`, `size`, `quality`, `hq-format`, `separator`, `video-format`, `video-size`,
`video-quality`, `audio-format`, `sound`),
`wolfgang legacy-reset ORDNER` (siehe unten). Exit-Codes: 0 ok, 1 einzelne Dateien fehlgeschlagen,
2 falsche Bedienung, 130 abgebrochen.

</details>

### Vom alten Wolfgang (1.x) umsteigen

Der alte Wolfgang hat deine **Originaldateien umbenannt** (`DSC_4711.jpg` → `DSC_4711-0001.jpg`).
Das macht der neue nie. Alte Umbenennungen machst du so rückgängig:

```bash
wolfgang legacy-reset ~/Bilder/Urlaub          # zeigt erst, was passieren würde
wolfgang legacy-reset ~/Bilder/Urlaub --yes    # benennt zurück
```

Es werden nur Dateien zurückbenannt, die im alten Logbuch stehen. Der alte Bash-Wolfgang liegt in
[`legacy/`](legacy/).

---

## Für Entwickler

<details>
<summary><b>Bauen, testen, veröffentlichen</b></summary>

```bash
brew install cmake nasm pkg-config autoconf automake libtool   # nur zum Bauen der Codecs
scripts/build-ffmpeg.sh                          # Wolfgangs eigenes ffmpeg (~10 Min., nur einmal)
cargo test --workspace                           # alle Tests
cargo run --release -p wolfgang-cli -- ~/Bilder  # Kommandozeile
cargo run --release -p wolfgang-app              # App
cargo install tauri-cli --version "^2" --locked  # einmalig, für das Paket:
scripts/build-app.sh                             # → target/release/bundle/dmg/*.dmg (Wolfgang)
scripts/build-app.sh ully                        # dasselbe als Ully (oder burgunde)
scripts/test-oton.sh                             # oton (Swift): Tests, mit einem echten Durchlauf durch Wolfgang
scripts/make-oton-cert.sh                        # einmalig: Signier-Identität „oton Local“ (gibt's auf dem Release-Mac schon)
./install.sh                                     # nur die Kommandozeile nach /usr/local/bin
```

| Ordner | Was |
|---|---|
| `crates/wolfgang-core` | die Umwandlung: Ordner einlesen, Namen, Bilder (Apple ImageIO + mozjpeg/libwebp/rav1e), Schriften (Google woff2), Tabellen (calamine, rust_xlsxwriter), Videos/Audio (ffmpeg), Aufschreiben (whisper.cpp), Logbuch, Einstellungen |
| `crates/wolfgang-dialogue` | das Gespräch als Zustandsmaschine |
| `crates/wolfgang-check` | „Guck mal, die Seite“: eigener kleiner DNS-Client, Weiterleitungen, jede Adresse einzeln, der Bericht |
| `dialogue/de.yaml` | **alles, was Wolfgang sagt** – zum Ausprobieren ohne neu zu bauen: `WOLFGANG_DIALOGUE=dialogue/de.yaml wolfgang …` |
| `crates/wolfgang-cli` | der Befehl `wolfgang` |
| `oton/` | oton, die Aufnahme in der Menüleiste (Swift): Aufnahme, Mikrofonwahl, `ot`, Alfred. Kommt in `Wolfgang.app/Contents/Library/LoginItems/`, Wolfgang installiert es nach `~/Library/Application Support/oton/oton.app` (Entscheidungen: `oton/CONCEPT.md`) |
| `crates/wolfgang-app` | die App (Tauri 2, Oberfläche in `ui/` als schlichtes HTML/CSS/JS) |
| `crates/wolfgang-art` | baut die Pixel-Art, siehe [`assets/pixel/README.md`](assets/pixel/README.md) |
| `characters.json` | die drei Figuren – Wolfgang, Ully, Burgunde: Name, App-Kennung, Update-Datei, ob sie schon mit veröffentlicht werden |

**Drei Apps aus einem Quelltext:** Wolfgang, Ully und Burgunde sind dieselbe App mit anderem
Namen (und bald eigener Pixel-Art). Welche Figur gebaut wird, entscheidet `WOLFGANG_CHARACTER`
(Standard `wolfgang`): `WOLFGANG_CHARACTER=ully cargo run -p wolfgang-app`, oder fürs Paket
`scripts/build-app.sh ully`. Name, App-Kennung (`de.artismedia.ully`) und Update-Datei
(`latest-ully.json`) kommen aus `characters.json`. Einstellungen, Vorlagen und das Zusatzmodul
fürs Aufschreiben teilen sich alle drei, ebenso den Befehl `wolfgang` (der sich mit dem Namen der
App meldet, aus der er installiert wurde). In Texten steht der Name als `{name}`, und sie sind so
formuliert, dass sie für alle drei passen (kein „er“).
| `assets/pixel/src` | Büro, Porträts und Sprites – von Hand gezeichnet, direkt bearbeiten |
| `scripts/build-ffmpeg.sh` | baut ffmpeg + ffprobe nach `target/ffmpeg/bin` (siehe unten) |
| `PLAN.md` | der Plan und alle Entscheidungen |

Die Oberfläche lässt sich auch im normalen Browser ansehen (mit Platzhalter-Daten):
`cd crates/wolfgang-app/ui && python3 -m http.server`, dann z. B. `http://localhost:8000/?demo=confirm`.

**ffmpeg:** Wolfgang nimmt nie das ffmpeg aus Homebrew, sondern sein eigenes, das in der App
neben der Kommandozeile liegt (`./install.sh` legt es nach `/usr/local/libexec/wolfgang`).
Gebaut wird es von `scripts/build-ffmpeg.sh` mit festen Versionen und Prüfsummen, nur aus
LGPL-Teilen: Apples VideoToolbox (H.264) und AudioToolbox (AAC), libvpx (VP9), Opus, LAME (MP3)
und zimg (HDR → SDR) – kein x264/x265. Neue Versionen: Nummern und Prüfsummen im Skript ändern,
CI baut dann neu. Zum Testen mit einem anderen ffmpeg: `WOLFGANG_FFMPEG_DIR=/pfad/zum/ordner`.
Ohne gebautes ffmpeg werden die Video-/Audio-Tests übersprungen.

**Aufschreiben:** whisper.cpp (über `whisper-rs`, mit Metal) ist fest eingebaut, das Modell nicht:
Das Zusatzmodul (`large-v3-turbo` q5_0 + der Silero-Sprachfinder, zusammen 575 MB) lädt Wolfgang
mit dem `curl` des Macs von einer festen Hugging-Face-Version und prüft jede Datei gegen ihre
Prüfsumme (`crates/wolfgang-core/src/transcribe.rs`). Es liegt in
`~/Library/Application Support/Wolfgang/models`, zum Testen woanders: `WOLFGANG_MODELS_DIR`.
Die Aufschreib-Tests (deutsche Sprache von der Mac-Stimme „Anna“) laufen nur, wenn die beiden
Modelldateien in `target/models` liegen – sonst werden sie übersprungen, auch auf GitHub.

**Branch:** alles liegt auf `main` (der alte Branch `v2` ist stillgelegt). Die Tests auf GitHub
laufen bei jedem Push auf `main`, außer wenn nur Doku geändert wurde (`*.md`, `docs/`,
Referenzbilder) oder `[skip ci]` in der Commit-Nachricht steht. Ist bei GitHub gerade kein
Apple-Silicon-Rechner frei, meldet GitHub den Lauf als fehlgeschlagen, obwohl am Code nichts falsch ist.

**Eine neue Version veröffentlichen** – gebaut auf einem Mac wie denen der Kolleg:innen:
Version in `Cargo.toml` (workspace) und `crates/wolfgang-app/tauri.conf.json` anheben, committen,
dann `scripts/release.sh` (legt einen Entwurf an) oder `scripts/release.sh --publish`. Das Skript
prüft, ob alles committet ist, testet, baut jede Figur, die in `characters.json` mit
`"release": true` markiert ist (alle drei; Ully und Burgunde vorerst mit Wolfgangs Bildern, der
Download-Knopf hier im README lädt nur Wolfgang), schiebt
Commit und Tag `vX.Y.Z` zu GitHub und lädt pro Figur die `.dmg` (zweimal: mit Versionsnummer und
als `Wolfgang.dmg` für den Download-Knopf), die signierten Update-Dateien (`Wolfgang.app.tar.gz`,
`latest.json` bzw. `latest-ully.json` …) und den Text aus `.github/release-body.md` hoch. Sobald das Release veröffentlicht ist, bieten alle installierten
Wolfgangs das Update an. Ist kein passender Mac da: GitHub → Actions → „Release (fallback)“ →
Run workflow mit dem Tag; das baut dort und legt einen Entwurf an.

**Was ist neu?** Bringt eine Version etwas, das die Leute wissen sollten, kommt vorher ein Eintrag
in `changelog.json` (oben im Repo): Version, für welchen Modus (`office`, `normal`, `both`), ein
Satz von Wolfgang (Ich-Form, `{name}` wird zu Ully/Burgunde) und ein sachlicher für den normalen
Modus, optional `show` für „Zeig mal“. Versionen ohne Eintrag bleiben still. Ausprobieren im
Testbau: `open --env WOLFGANG_NEWS_AS=2.3.8 target/release/bundle/macos/Wolfgang.app`; was gesehen
wurde, steht in `news.json` neben den Einstellungen.

**Update-Schlüssel:** Updates werden mit einem eigenen Schlüssel signiert (nicht Apple). Er liegt
als Secret `TAURI_SIGNING_PRIVATE_KEY` (+ `_PASSWORD`) im GitHub-Repo und lokal in
`~/.tauri/wolfgang.key`. **Gut aufheben:** Geht er verloren, nehmen installierte Wolfgangs keine
Updates mehr an und müssen einmal von Hand neu installiert werden. Der öffentliche Teil steht in
`tauri.conf.json`.

</details>

---

## Lizenz & Dank

MIT © k1te – siehe [LICENSE](LICENSE).

- Schrift: [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans), die Ziffern aus [VT323](https://fonts.google.com/specimen/VT323) (besser lesbar), beide SIL Open Font License
- Videos und Audio: [FFmpeg](https://ffmpeg.org) unter der LGPL 2.1 (Lizenztext in der App unter
  `Contents/Resources/LICENSE-ffmpeg.txt`, Quellen und Bauweise: `scripts/build-ffmpeg.sh`), mit
  [libvpx](https://chromium.googlesource.com/webm/libvpx) (BSD), [Opus](https://opus-codec.org) (BSD),
  [LAME](https://lame.sourceforge.io) (LGPL) und [zimg](https://github.com/sekrit-twc/zimg) (WTFPL)
- Aufschreiben: [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (MIT) mit dem Modell
  [Whisper](https://github.com/openai/whisper) von OpenAI (MIT) und [Silero VAD](https://github.com/snakers4/silero-vad) (MIT)

<p align="center"><sub>☕ Gebraut mit viel Kaffee. Wolfgang wünscht einen schönen Tag.</sub></p>
