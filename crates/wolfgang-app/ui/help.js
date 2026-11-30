// „Was kann ich?“: the help behind the ? button (office: bottom left; normal mode: next to
// the gear). One text for both: in the office {name} speaks himself, in normal mode it's
// about him. The office adds the keyboard shortcuts (helpPanel in app.js).
'use strict';

const Help = (() => {
  /** HTML for `office` (true) or normal mode; `name` is Wolfgang, Ully or Burgunde. */
  function html(office, name) {
    const v = (o, n) => (office ? o : n);
    return `
  <p>${v('Leg mir', `Leg ${name}`)} Dateien oder ganze Ordner hin: ${v('auf den Schreibtisch ziehen, aufs Dock-Symbol, oder auf den Schreibtisch klicken bzw. <b>⌘O</b>', 'ins Fenster ziehen, aufs Dock-Symbol, oder auf die Fläche klicken bzw. <b>⌘O</b>')}.
  ${v('Ich frage kurz nach, was du willst', 'Pro Art von Dateien wählst du, was passieren soll')}, und alles Fertige liegt danach in einem Ordner <code>wolfgang_output</code>. <b>${v('Deine Originale fasse ich nie an.', 'Deine Originale fasst er nie an.')}</b></p>

  <h4>Dateien umwandeln</h4>
  <ul>
    <li><b>Bilder</b> (JPG, PNG, HEIC, RAW …) → <b>fürs Web</b>: WebP oder AVIF in passender Größe, ohne Metadaten und GPS, mit Dateinamen, die Google mag. Oder <b>hochwertig</b>: nur ein anderes Format, Originalgröße.</li>
    <li><b>Videos</b> (MOV, MP4, MKV …) → MP4 oder WebM in 720p, 1080p oder Originalgröße, auf Wunsch ohne Ton und mit Vorschaubild. Animierte GIFs werden kleine Videos.</li>
    <li><b>Audio</b> (WAV, M4A, MP3 …) → MP3 oder AAC, für Sprache oder Musik. Sprache wird gleich laut.</li>
    <li><b>PDFs</b> → die Bilder rausholen, Seite für Seite nummeriert. Oder das PDF <b>kleiner machen</b> für den Download.</li>
    <li><b>Tabellen</b> → Excel (auch XLS, ODS) wird CSV, ein Blatt pro Datei, und CSV wird Excel. Postleitzahlen behalten ihre Null.</li>
    <li><b>Schriften</b> (TTF, OTF, WOFF) → WOFF2, eins zu eins.</li>
  </ul>

  <h4>Besprechungen aufschreiben</h4>
  <p>Leg eine Aufnahme hin (Video oder Audio) und wähl „Nur aufschreiben“. Du bekommst eine Textdatei, auf Wunsch mit Zeitangaben. Eine Stunde dauert etwa 4 Minuten. Alles bleibt auf deinem Mac. Braucht einmal das Zusatzmodul aus den Einstellungen.</p>

  <h4>Besprechungen aufnehmen: oton</h4>
  <p>Die Tonband-Spule oben in der Menüleiste: einmal klicken, oton nimmt auf; nochmal klicken, und das Transkript ist gleich fertig, mit „Für Gemini kopieren“. Einschalten in den Einstellungen („Aufnahme in der Menüleiste“).</p>

  <h4>Webseiten prüfen</h4>
  <p>Eine Adresse kopieren und ${v('im leeren Büro', 'auf der leeren Fläche')} <b>⌘V</b> drücken. ${v('Ich prüfe', `${name} prüft`)} DNS, Weiterleitungen und jeden Server einzeln, ${v('sage', 'sagt')} in einem Satz, was los ist, und ${v('gebe', 'gibt')} dir einen Bericht zum Kopieren.</p>

  <h4>Wo landet alles?</h4>
  <ul>
    <li>Ein <b>Ordner</b> → <code>wolfgang_output</code> liegt <b>darin</b>, Unterordner werden gespiegelt.</li>
    <li><b>Einzelne Dateien</b> → <code>wolfgang_output</code> liegt <b>daneben</b>.</li>
    <li>Denselben Ordner nochmal hinlegen: ${v('Ich erkenne, was schon fertig ist, und mache', `${name} erkennt, was schon fertig ist, und macht`)} nur das Neue.</li>
  </ul>

  <h4>Gut zu wissen</h4>
  <ul>
    <li>${v('Ich merke mir', `${name} merkt sich`)} deine letzte Wahl („So wie letztes Mal“), und Lieblingseinstellungen kannst du als <b>Vorlage</b> speichern.</li>
    <li>${v('Lieber ohne Büro? In den Einstellungen gibt es den <b>Normalen Modus</b>.', 'Lust auf mehr? In den Einstellungen gibt es den <b>Spiel-Modus</b>: das Pixel-Büro, mit Trophäen.')}</li>
    <li>Fürs Terminal gibt es den Befehl <code>wolfgang</code>: ${v('auf mich klicken → Installieren', 'Einstellungen → Kommandozeile')}.</li>
  </ul>`;
  }

  return { html };
})();
