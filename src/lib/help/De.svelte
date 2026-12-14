<script lang="ts" module>
  // Die Rupert-Hilfe auf Deutsch (förmlich, „Sie“). Gleiche Abschnitte (und
  // ids) wie En.svelte; halten Sie beide und die Texte der App
  // (src/lib/i18n/de.ts) im Einklang.
  export const sections: { id: string; title: string; sub?: boolean }[] = [
    { id: "start", title: "Erste Schritte" },
    { id: "library", title: "Ihre Bibliothek" },
    { id: "finding", title: "Dokumente finden" },
    { id: "details", title: "Titel, Tags und Daten" },
    { id: "reminders", title: "Demnächst fällig und Erinnerungen" },
    { id: "tags", title: "Tags verwalten" },
    { id: "inbox", title: "Der Eingang" },
    { id: "scanning", title: "Scannen" },
    { id: "scansnap", title: "Umstieg von ScanSnap Home" },
    { id: "assistant", title: "Rupert fragen" },
    { id: "ai-models", title: "KI-Modelle einrichten" },
    { id: "local-ai", title: "Lokale KI (auf diesem Computer)", sub: true },
    { id: "claude", title: "Claude", sub: true },
    { id: "chatgpt-plan", title: "ChatGPT mit Ihrem Abo", sub: true },
    { id: "openai", title: "OpenAI-kompatible Dienste", sub: true },
    { id: "ai-trouble", title: "Wenn der Assistent nicht funktioniert", sub: true },
    { id: "iphone", title: "Die iPhone-App" },
    { id: "android", title: "Die Android-App" },
    { id: "storage", title: "Wo Rupert was speichert" },
    { id: "keys", title: "Tastenkürzel" },
    { id: "about", title: "Über Rupert" },
  ];
</script>

<script lang="ts">
  let { mac, windows, cmd, version, repo: REPO }: { mac: boolean; windows: boolean; cmd: string; version: string; repo: string } =
    $props();
  const linux = $derived(!mac && !windows);
  const fileManager = $derived(mac ? "im Finder" : windows ? "im Explorer" : "in Ihrem Dateimanager");
  const reveal = $derived(mac ? "Im Finder zeigen" : windows ? "Im Explorer zeigen" : "In Dateien zeigen");
  const keychain = $derived(
    mac ? "im macOS-Schlüsselbund" : windows ? "in der Windows-Anmeldeinformationsverwaltung" : "im Schlüsselbund des Systems",
  );
  const deleteKey = $derived(mac ? "⌘⌫" : "Entf");
</script>

<!-- MARK: Erste Schritte -->
<section id="start">
  <h1>Rupert, der Bibliothekar für Ihre Dokumente</h1>
  <p>
    Rupert behält den Überblick über Ihre gescannten Dokumente und andere Dateien in den Ordnern, die Sie schon
    verwenden: auf diesem Computer, in iCloud Drive, OneDrive oder Google Drive. Es wird nichts importiert oder kopiert.
    Ihre Ordner bleiben die Bibliothek, und Rupert ergänzt Suche, Tags, Daten, Favoriten und einen Eingang für neue Scans.
  </p>
  <h3>Die ersten Schritte</h3>
  <ol>
    <li>
      <strong>Fügen Sie einen Ordner hinzu.</strong> Klicken Sie in der Seitenleiste neben <b>Bibliotheksordner</b> auf
      <b>+</b> und wählen Sie einen Ordner, zum Beispiel Ihren Dokumente-Ordner oder einen Ordner in OneDrive oder Google
      Drive. Seine Unterordner gehören dazu. Fügen Sie so viele Ordner hinzu, wie Sie möchten.
    </li>
    <li>
      <strong>Warten Sie den ersten Durchgang ab.</strong> Rupert liest jedes Dokument einmal, damit es seinen Text
      durchsuchen kann. Die Statusleiste unten zeigt den Fortschritt. Sie können währenddessen weiterarbeiten.
    </li>
    <li>
      <strong>Richten Sie den Eingang ein</strong> (optional). Wählen Sie in den <b>Einstellungen</b> den Ordner, in dem
      neue Scans ankommen. Rupert erkennt ihren Text und schlägt vor, wie sie abgelegt werden. Siehe
      <a href="#inbox">Der Eingang</a>.
    </li>
    <li>
      <strong>Richten Sie lokale KI ein</strong> (optional), für Ablagevorschläge und den Assistenten, mit LM Studio,
      Ollama oder einer ähnlichen App. Siehe <a href="#local-ai">Lokale KI</a>.
    </li>
  </ol>
  <div class="note">
    Alles, was Sie {fileManager} oder in Ihrer Synchronisations-App tun, erscheint in Rupert, und was Sie in Rupert tun,
    ist eine gewöhnliche Änderung an den Dateien. Nichts ist in Rupert eingeschlossen.
  </div>
</section>

<!-- MARK: Bibliothek -->
<section id="library">
  <h2>Ihre Bibliothek</h2>
  <p>
    Die Seitenleiste zeigt Ihre <b>Bibliotheksordner</b>, die Ordner, die Sie hinzugefügt haben. Klicken Sie auf einen
    Ordner, um seine Dokumente zu sehen, und auf ein Dokument, um rechts seine Angaben zu sehen. Ein Doppelklick (oder
    <b>Öffnen</b>) öffnet es in seiner gewohnten App; <b>{reveal}</b> zeigt es {fileManager}.
  </p>
  <p>Die beiden Tasten über den Ordnern schalten die Seitenleiste zwischen Ihren <b>Ordnern</b> und Ihren <b>Tags</b> um.</p>
  <p>
    Die <b>Einstellungen</b> ({mac ? "⌘," : "Strg+,"} oder die Taste <b>Einstellungen</b> unten links) öffnen sich in einem
    eigenen Fenster, mit ihren Bereichen links: <b>Allgemein</b>, <b>Bibliothek</b>, <b>Eingang</b>,
    <b>Texterkennung</b>, <b>Lokale KI</b> und <b>Assistent</b>. Tippen Sie in das Suchfeld darüber, um eine Einstellung
    zu finden. <b>Bibliothek</b> zeigt Ihre Quellen mit ihren Optionen, denselben wie beim <b>⋯</b> neben jeder Quelle;
    <b>+</b> fügt einen Ordner hinzu. Änderungen gelten sofort.
  </p>
  <p>
    Um der Seitenleiste, den <b>Angaben</b> oder der Vorschau mit <b>Ablegen</b> im Eingang mehr oder weniger Platz zu
    geben, ziehen Sie den Rand zwischen den Spalten. Ein Doppelklick auf den Rand stellt die übliche Breite wieder her.
    Rupert merkt sich jede Breite, und die Mitte behält immer etwas Platz. Mit der Tastatur drücken Sie {mac ? "Wahl-Tab" : "die Tabulatortaste"},
    bis der Rand ausgewählt ist, und verwenden die Pfeiltasten (mit Umschalt in größeren Schritten).
  </p>
  <p>
    <b>Markdown-Dateien</b> (<code>.md</code>) öffnen sich in Ruperts eigenem Leser, formatiert mit Überschriften,
    Listen, Tabellen und Bildern. Links zu anderen Markdown-Dateien öffnen sich ebenfalls dort (<b>Zurück</b> kehrt
    zurück), Weblinks öffnen sich in Ihrem Browser, und <b>Mit Standard-App öffnen</b> übergibt die Datei Ihrem gewohnten
    Editor. Markdown-Dateien, die nur online verfügbar sind, öffnen sich in Ihrer gewohnten App, die sie herunterlädt.
  </p>
  <h3 id="views">Darstellungen</h3>
  <p>Die drei Tasten rechts neben dem Ordnerpfad ändern, wie Ordner gezeigt werden, für alle Ordner:</p>
  <ul>
    <li><b>Liste</b>: Namen, Arten, Größen und Daten.</li>
    <li>
      <b>Große Symbole</b>: ein Bild der ersten Seite jedes Dokuments (bei Markdown-Dateien der Anfang des Textes). Mit
      den Pfeiltasten wechseln Sie zwischen ihnen.
    </li>
    <li>
      <b>Galerie</b>: das ausgewählte Dokument groß, darunter ein Streifen mit allen Dokumenten. <kbd>←</kbd> und
      <kbd>→</kbd> wechseln zum vorherigen oder nächsten Dokument; <kbd>↑</kbd> und <kbd>↓</kbd> (oder die Pfeiltasten
      auf der Seite) blättern durch seine Seiten. Ein Klick auf die Seite öffnet sie in der
      <a href="#viewer">Seitenansicht</a>.
    </li>
  </ul>
  <p>
    <b>Sortieren:</b> Klicken Sie in der Liste auf einen Spaltentitel (Name, Größe, Datum, Geändert und Art, wenn Platz
    ist), um danach zu sortieren; ein weiterer Klick kehrt die Reihenfolge um. <b>Datum</b> ist das Datum auf dem Dokument
    (sonst das Datum seiner Datei). Bei großen Symbolen und in der Galerie wählen Sie die Reihenfolge unter
    <b>Sortieren</b> neben den Darstellungstasten. Ordner bleiben oben, und die Reihenfolge gilt für alle Ordner.
  </p>
  <p id="columns">
    <b>Spalten:</b> Die Liste zeigt Favorit (★), Name, Art, Größe, Datum und Geändert. Ziehen Sie die Linie zwischen
    zwei Spaltentiteln, um eine Spalte breiter oder schmaler zu machen (Doppelklick für die übliche Breite); Name nimmt
    den restlichen Platz. Ziehen Sie einen Spaltentitel zur Seite, um die Spalte zu verschieben. Mit einem Rechtsklick
    auf die Titel blenden Sie Spalten ein oder aus oder wählen <b>Spalten zurücksetzen</b>. Rupert behält die Spalten
    auf diesem Computer. In einem schmalen Fenster weicht zuerst Art. <b>Von</b>, <b>Betrag</b> und <b>Fällig am</b> sind
    zunächst ausgeblendet; blenden Sie sie in diesem Menü ein.
  </p>
  <p id="page-preview">
    <b>Seitenvorschau:</b> In der Liste, bei großen Symbolen und in Suchergebnissen steht die Seite des ausgewählten PDFs
    oder Bildes oben in den <b>Details</b>. Blättern Sie mit den Pfeilen darauf, und klicken Sie sie an, um die
    <a href="#viewer">Seitenansicht</a> zu öffnen. Nur online verfügbare Dokumente zeigen das kleine Bild, das Rupert
    behalten hat, ohne etwas herunterzuladen. Ziehen Sie die Kante unter der Seite, um sie höher oder niedriger zu machen
    (Doppelklick für die übliche Höhe). Wird das Fenster niedrig, gibt zuerst die Seite Platz ab, und die Details bleiben
    ganz sichtbar; ist kein Platz mehr, tritt eine Taste <b>Seite zeigen</b> an ihre Stelle. Das × auf der
    Seite{mac ? " oder Darstellung ▸ Seitenvorschau ausblenden" : ""} blendet sie aus, in den Details und im Eingang, bis Sie
    sie wieder einblenden.
  </p>
  <h3 id="viewer">Die Seitenansicht</h3>
  <p>
    Klicken Sie auf eine Seite (in der Galerie oder in der Vorschau des Eingangs), um sie groß zu sehen. Zoomen Sie mit
    <b>+</b> und <b>−</b>, {mac ? "⌘+ und ⌘−" : "Strg++ und Strg+−"}, mit zwei Fingern auf dem Trackpad oder mit
    {mac ? "⌘" : "Strg"} und dem Mausrad; ein Doppelklick vergrößert eine Stelle, ein weiterer zeigt die ganze Seite.
    <b>Ganze Seite</b> ({mac ? "⌘0" : "Strg+0"}) und <b>Seitenbreite</b> passen sie ins Fenster ein. Ziehen Sie die Seite
    oder scrollen Sie, um sich darin zu bewegen. Blättern Sie mit den Pfeilen, <kbd>←</kbd> <kbd>→</kbd>, Bild ↑ und
    Bild ↓, oder tippen Sie eine Seitenzahl. <b>Drehen</b> dreht einen seitlichen Scan nur zum Ansehen; die Datei bleibt
    unverändert. <b>Mit Standard-App öffnen</b> öffnet ihn in Ihrer gewohnten App. Escape oder ein Klick daneben
    schließt die Ansicht.
  </p>
  <p>
    Oder wählen Sie ein Dokument in einer beliebigen Ansicht oder in den Suchergebnissen aus und drücken Sie die
    <kbd>Leertaste</kbd>. Dann wechseln <kbd>↑</kbd> und <kbd>↓</kbd> zum vorherigen oder nächsten Dokument, und die
    <kbd>Leertaste</kbd> oder Escape schließt die Ansicht. Ein nur online verfügbares Dokument zeigt das kleine Bild, das
    Rupert davon behalten hat (siehe unten); heruntergeladen wird erst, wenn Sie es öffnen.
  </p>
  <p>
    Aus den Suchergebnissen öffnet sich die Ansicht auf der ersten Seite mit einem Treffer und markiert die gesuchten
    Wörter. <b>3 von 7</b> zählt die Treffer; die Pfeile daneben (oder {mac ? "⌘G und ⇧⌘G" : "Strg+G und Umschalt+Strg+G"}) springen zum nächsten oder vorherigen. Um andere Wörter zu suchen, drücken Sie in der Ansicht
    {cmd}F oder klicken Sie auf die Lupe und tippen Sie sie ein; die Eingabetaste springt zum nächsten Treffer. Gefunden
    wird in PDFs auf diesem Computer, auch in Scans, deren Text Rupert erkannt hat. In Dokumenten, die nur online
    verfügbar sind, geht das nicht, weil sie dafür heruntergeladen werden müssten.
  </p>
  <p>
    Die Bilder liegen in einem Zwischenspeicher auf diesem Computer und werden neu erstellt, sobald sich ein Dokument
    ändert. Rupert liest eine Datei, die nur online verfügbar ist, nie, um sie anzuzeigen, denn das würde sie
    herunterladen. Solange ein PDF aus einem Ordner in iCloud Drive, OneDrive oder Google Drive auf diesem Computer liegt,
    behält Rupert stattdessen ein kleines Bild seiner ersten Seite, damit es auch danach noch eines zeigt. Dokumente, die
    nur online verfügbar sind und kein solches Bild haben, zeigen ihr Symbol. In beiden Fällen bleibt die Wolke, und
    beim Öffnen wird das Dokument heruntergeladen.
  </p>
  <h3 id="selecting">Mehrere auswählen</h3>
  <p>
    Klicken Sie auf ein Dokument und dann mit gedrückter {mac ? "⌘-Taste" : "Strg-Taste"} auf weitere, um sie
    hinzuzufügen (oder eines wieder herauszunehmen), oder mit gedrückter Umschalttaste, um alles dazwischen auszuwählen.
    <kbd>{cmd}A</kbd> wählt alles im Ordner oder in den Suchergebnissen aus, und die Umschalttaste mit <kbd>↑</kbd>
    <kbd>↓</kbd> (<kbd>←</kbd> <kbd>→</kbd> bei großen Symbolen) erweitert die Auswahl über die Tastatur. Das geht in der
    Liste, bei großen Symbolen, im Streifen der Galerie und in den Suchergebnissen.
  </p>
  <p>
    Sind mehrere ausgewählt, zeigt <b>Details</b>, wie viele es sind, ihre Gesamtgröße und die gemeinsamen Tags, dazu,
    was Sie mit allen tun können: Symbole zum Markieren mit Stern, Teilen, Senden per E-Mail und Exportieren, <b>⋯</b>
    für Dokumente umbenennen … und Angaben lesen …, und der Papierkorb (zeigen Sie auf ein Symbol, um zu sehen, was es
    tut), darunter <b>Bewegen nach …</b> und <b>Tags …</b> (zum Hinzufügen oder Entfernen). Ein Rechtsklick auf eines davon
    zeigt dasselbe als Menü:
  </p>
  <ul>
    <li>
      <b>Bewegen nach …</b> in einen Ordner für alle, oder ziehen Sie sie auf einen Ordner. Aus dem Fenster gezogen,
      bekommen andere Apps Kopien von allen.
    </li>
    <li>
      <b>Tags hinzufügen …</b> und <b>Tags entfernen …</b>, gespeichert dort, wo jedes Dokument seine Angaben hat, wie unter
      <a href="#tags">Tags verwalten</a>. Reine Online-PDFs, die danach keine Tags mehr hätten, werden nach Rückfrage
      geladen.
    </li>
    <li><b>Mit Stern markieren</b> oder den Stern entfernen.</li>
    <li>
      {#if !linux}<b>Teilen …</b> und {/if}<b>Per E-Mail senden …</b>: {#if !linux}einmal teilen, oder {/if}eine Nachricht mit
      allen als Anhang.
    </li>
    <li><b>Dokumente umbenennen …</b> mit nur diesen angehakt (in einem Ordner, nicht in Suchergebnissen).</li>
    <li><b>{windows ? "Löschen" : "In den Papierkorb legen"}</b>, mit einer Rückfrage für alle.</li>
  </ul>
  <p>
    Längere Stapel zeigen ihren Fortschritt unten im Fenster und danach eine Zusammenfassung, mit allem, was nicht
    geklappt hat.
  </p>
  <h3 id="export">Mehrere Dokumente exportieren</h3>
  <p>
    Um mehrere Dokumente zusammen weiterzugeben (die Steuerunterlagen eines Jahres für die Steuerberatung, alles zu einem
    Auto, das Sie verkaufen), wählen Sie <b>Exportieren …</b>: für die Auswahl (in den Details oder im Kontextmenü), für
    einen Ordner mit allem darin (Rechtsklick darauf) oder für die Suchergebnisse (die Taste darüber, etwa für das Tag
    Steuern und das letzte Jahr).
  </p>
  <p>
    Rupert kopiert die Dokumente in eine <b>ZIP-Datei</b> oder einen <b>Ordner</b>, wohin Sie im Sichern-Dialog wählen,
    und legt eine Liste bei: <b>index.csv</b> für eine Tabellenkalkulation und <b>index.html</b> zum Lesen im Browser,
    mit Titel, Datum, Tags und ursprünglichem Ordner jedes Dokuments. Die Kopien behalten ihre Ordner und Dateinamen,
    und Notizen gehen mit, wenn Sie <b>Notizen mitgeben</b> ankreuzen. Die Originale bleiben, wie sie sind. Dokumente,
    die nur online verfügbar sind, müssen zum Kopieren heruntergeladen werden; der Dialog sagt, wie viele. Danach zeigt
    <b>{reveal}</b> das Ergebnis, und <b>Teilen …</b> sendet die ZIP-Datei.
  </p>
  <h3 id="dragging-out">Dokumente hinausziehen</h3>
  <p>
    Ziehen Sie ein Dokument (oder einen Ordner oder einen Scan im Eingang) aus Ruperts Fenster auf Mail, Nachrichten, den
    Upload-Bereich einer Website, {fileManager} oder den Schreibtisch, und diese App erhält eine <em>Kopie</em> der Datei
    unter ihrem Namen. Ihre Bibliothek behält die Datei. Dateien, die nur online verfügbar sind, lädt die App, auf die Sie
    sie ziehen. Auf einem von Ruperts eigenen Ordnern abgelegt (er wird hervorgehoben, solange
    Sie darüber sind), wird ein Dokument wie bisher dorthin bewegt.
  </p>
  <h3 id="sending">Dokumente senden</h3>
  <p>
    Klicken Sie mit der rechten Maustaste auf ein Dokument und wählen Sie {#if linux}<b>Per E-Mail senden …</b
      >{:else}<b>Teilen …</b> oder <b>Per E-Mail senden …</b>{/if}, oder verwenden Sie die Tasten neben {reveal} in den Details und neben „Öffnen“ im Eingang.
    {#if mac}<b>Teilen …</b> öffnet das Teilen-Menü des Mac: Mail, Nachrichten, AirDrop, Notizen und die Apps, die Sie
      hinzugefügt haben.
    {:else if windows}<b>Teilen …</b> öffnet das Windows-Fenster „Teilen“.{/if}
    <b>Per E-Mail senden …</b> beginnt in Ihrem E-Mail-Programm eine neue Nachricht mit dem Dokument im Anhang und
    seinem Titel als Betreff.
  </p>
  <p>
    Rupert speichert Ihre Notizen in jedem PDF, daher wird ein PDF als Kopie <b>ohne seine Notizen</b> gesendet (Titel,
    Datum und Tags gehen mit). Um sie mitzusenden, schalten Sie unter Einstellungen ▸ Bibliothek <b>Meine Notizen beim
    Senden eines PDFs einschließen</b> ein. Ein Scan aus dem Eingang wird unter dem Namen gesendet, unter dem er abgelegt
    würde, nicht unter dem des Scanners. Ein reines Online-Dokument wird zuerst geladen; das zeigt der untere Fensterrand,
    mit „Abbrechen“.
  </p>
  <h3 id="renaming">Umbenennen</h3>
  <p>
    Klicken Sie mit der rechten Maustaste auf ein Dokument oder einen Ordner und wählen Sie <b>Umbenennen …</b>, oder
    wählen Sie es aus und drücken Sie {mac ? "die Eingabetaste" : "F2"}{mac ? " (⌘O oder ⌘↓ öffnet es)" : ""}. Tippen Sie
    den neuen Namen direkt ein und drücken Sie die Eingabetaste; Escape lässt alles, wie es war. Ausgewählt ist nur der
    Teil vor der Dateiendung, und wenn Sie die Endung weglassen, bleibt die alte. Umbenannt wird sofort auf dem
    Laufwerk, zusammen mit der versteckten Begleitdatei, und Dateien, die nur online verfügbar sind, werden umbenannt,
    ohne sie herunterzuladen.
  </p>
  <p>
    Rupert ersetzt nie etwas: Ein Name, den es im Ordner schon gibt, wird abgelehnt. Ebenso Namen, die manche Computer
    nicht verwenden können, denn Ihre Ordner werden vielleicht zwischen Mac, Windows und Linux synchronisiert: Namen mit
    <code>/ \ : * ? " &lt; &gt; |</code>, Namen, die mit einem Punkt beginnen oder mit einem Punkt oder Leerzeichen enden,
    und Namen, die Windows für sich reserviert, etwa CON oder NUL. Wenn Sie den Eingangsordner (oder einen Ordner, der
    ihn enthält) umbenennen, folgt ihm die Einstellung für den Eingang. Suchergebnisse lassen sich nicht umbenennen:
    Öffnen Sie zuerst den Ordner.
  </p>
  <h3 id="renaming-documents">Viele Dokumente umbenennen</h3>
  <p>
    Klicken Sie mit der rechten Maustaste auf einen Ordner und wählen Sie <b>Dokumente umbenennen …</b>, um seinen
    Dokumenten gemeinsam neue Namen zu geben; von einem Dokument aus zeigt derselbe Befehl seinen Ordner, nur mit diesem
    Dokument markiert. Eine Tabelle zeigt jeden aktuellen Namen und den neuen Namen, Änderungen hervorgehoben, daneben
    die erste Seite, Titel, Datum und Tags des ausgewählten Dokuments (ein Doppelklick auf eine Zeile oder die Seite
    öffnet das Dokument). Entfernen Sie die Markierung bei Dokumenten, die
    bleiben sollen, wie sie sind. Nichts ändert sich, bevor Sie auf <b>Umbenennen</b> klicken.
  </p>
  <p>
    Die neuen Namen ergeben sich aus Datum und Titel jedes Dokuments, nach Ihrem Namensmuster (Einstellungen ▸ Eingang).
    Klicken Sie auf einen neuen Namen, um ihn zu ändern, und Rupert benennt die anderen <b>auf dieselbe Weise</b>: sofort,
    wenn sich die Regel aus Datum und Titel ergibt (Datum am Ende, ein anderes Datumsformat, ein Wort davor), sonst mit
    der lokalen KI, die Ihrem Beispiel folgt. Von Ihnen eingegebene Namen sind mit <b>Ihrer</b> markiert und bleiben, wie
    sie sind. Mit lokaler KI können Sie die Namen auch beschreiben („Versicherer - Police - Jahr“) und auf <b>Mit KI
    vorschlagen</b> klicken; die Vorschläge kommen nacheinander, und <b>Stoppen</b> behält die bisherigen. Die lokale KI
    liest nur, was Rupert schon indexiert hat, daher werden reine Online-Dateien nicht geladen, und ihr Text geht nie an
    einen Cloud-Dienst. <b>Widerrufen</b> im Hinweis kehrt zu den vorherigen Vorschlägen zurück.
  </p>
  <p>
    Rupert zeigt Probleme vor dem Umbenennen: Ein vergebener Name erhält „ (2)“, nicht erlaubte oder unveränderte Namen
    werden ausgelassen. Die Dateiendung und die Angaben jedes Dokuments bleiben erhalten; markieren Sie <b>Auch den Titel
    jedes Dokuments auf den neuen Namen setzen</b>, um auch die Titel zu ändern. Danach gibt <b>Widerrufen</b> unten im
    Fenster ({mac ? "oder Bearbeiten ▸ Widerrufen, ⌘Z" : "oder Strg+Z"}) allen Dokumenten ihre alten Namen (und Titel)
    zurück, bis Sie etwas anderes tun.
  </p>
  <h3 id="moving">Bewegen</h3>
  <p>
    Ziehen Sie ein Dokument oder einen Ordner auf einen Ordner, in der Seitenleiste oder in der Ordneransicht, oder
    klicken Sie mit der rechten Maustaste darauf und wählen Sie <b>Bewegen nach …</b>, um einen Ordner auszuwählen. Es
    wird sofort auf dem Laufwerk bewegt, auch in einen anderen Ihrer Ordner, und die versteckte Begleitdatei eines
    Dokuments wandert mit, sodass Titel, Tags und Notizen bei ihm bleiben. Gibt es dort schon ein Dokument mit diesem
    Namen, hängt Rupert „ (2)“ an, statt etwas zu ersetzen.
  </p>
  <p>
    Beim Bewegen wird nie etwas heruntergeladen. Eine Datei, die nur online verfügbar ist, lässt sich deshalb nur
    innerhalb ihres eigenen Cloud-Ordners bewegen (zum Beispiel von einem OneDrive-Ordner in einen anderen); um sie
    woandershin zu bewegen, öffnen Sie sie einmal, damit sie auf diesem Computer liegt, und bewegen Sie sie dann. Ordner
    lassen sich nur innerhalb desselben Laufwerks bewegen. Der Ordner mit dem <a href="#inbox">Eingang</a> kann erst
    bewegt werden, wenn Sie unter <b>Einstellungen ▸ Eingang</b> einen anderen Eingang wählen.
  </p>
  <h3 id="adding">Dateien hinzufügen</h3>
  <p>
    Ziehen Sie Dateien aus {mac ? "dem Finder" : windows ? "dem Explorer" : "Ihrem Dateimanager"} oder einer anderen
    App auf einen Ordner in Rupert: den geöffneten Ordner oder einen Ordner in der Seitenleiste oder der Ordneransicht.
    Rupert kopiert sie dorthin und öffnet diesen Ordner; die Originale bleiben, wo sie waren. Jede Kopie behält ihren
    Namen und ihr Datum, mit angehängtem „ (2)“, wenn der Name schon vergeben ist. Legen Sie sie stattdessen auf
    <b>Eingang</b> in der Seitenleiste ab, liest Rupert sie und schlägt vor, wo sie abgelegt werden, wie bei einem neuen
    Scan.
  </p>
  <p>
    Abgelegt werden können nur Dateien, keine Ordner. Eine Quelle zeigt nur Dokumente, solange
    <b>Alle Dateitypen zeigen</b> nicht eingeschaltet ist; andere Dateiarten werden daher mit einem Hinweis auf den Grund
    abgelehnt.
  </p>
  <h3 id="deleting">Löschen</h3>
  <p>
    Klicken Sie mit der rechten Maustaste auf ein Dokument oder einen Ordner und wählen Sie
    <b>{windows ? "Löschen" : "In den Papierkorb legen"}</b>, oder wählen Sie es aus und drücken Sie
    <kbd>{deleteKey}</kbd>. Es landet im Papierkorb, aus dem Sie es zurückholen können. Die versteckte Begleitdatei eines
    Dokuments geht mit. Dokumente gehen sofort; bei einem Ordner fragt Rupert zuerst, weil alles darin mitgeht.
  </p>
  <p>
    Rupert öffnet Dateien, die nur online verfügbar sind, zum Löschen nicht; das Löschen wird wie jedes andere
    synchronisiert, und iCloud Drive, OneDrive und Google Drive bewahren gelöschte Dateien außerdem eine Weile auf ihren
    Websites auf. Ordner, die Sie als Bibliotheksordner hinzugefügt haben, lassen sich so nicht löschen; verwenden Sie
    <b>Aus Rupert entfernen …</b> im Menü <b>⋯</b> des Ordners (der Ordner bleibt dabei auf dem Laufwerk).
  </p>
  <h3 id="undo">Widerrufen</h3>
  <p>
    Gleich nachdem Rupert etwas geändert hat, nennt ein Hinweis unten im Fenster die Änderung, mit <b>Widerrufen</b>.
    Dasselbe tut {#if mac}<b>Bearbeiten ▸ Widerrufen</b> (<kbd>⌘Z</kbd>), das die Änderung nennt{:else}<kbd>Ctrl+Z</kbd>{/if}.
    Widerrufen lässt sich die letzte dieser Änderungen: Dokumente oder Ordner bewegen (durch Ziehen oder mit <b>Bewegen
    nach …</b>), eines oder viele umbenennen, einen Scan aus dem Eingang ablegen (er kommt mit seinem alten Namen in den
    Eingang zurück; die Angaben, die er bekam, bleiben darin) und Tags ändern (in der Tag-Verwaltung oder mit <b>Tags
    hinzufügen …</b> / <b>Tags entfernen …</b>). Rupert widerruft nur, was noch so ist, wie es war: Eine inzwischen bewegte
    oder geänderte Datei oder ein wieder vergebener Name bleibt, wie er ist, und der Hinweis sagt es. Widerrufen gilt nur
    für die letzte Änderung, bis Sie Rupert beenden. Was im Papierkorb liegt, holen Sie von dort zurück.
  </p>
  <h3>Optionen für Bibliotheksordner</h3>
  <p>Klicken Sie neben einem Bibliotheksordner auf <b>⋯</b>:</p>
  <ul>
    <li>
      <b>Alle Dateitypen zeigen</b>: Standardmäßig zeigt Rupert nur Dokumente (PDFs, Bilder, Office-Dateien, Text).
      Schalten Sie dies ein, um alle Dateien zu sehen. Finder-Aliasse erscheinen nie: Sie verweisen auf ein Dokument
      und sind selbst keines.
    </li>
    <li>
      <b>Nur-online-Dateien zum Indexieren laden</b> (Ordner in iCloud Drive, OneDrive und Google Drive): siehe
      <a href="#online-only">Dateien, die nur online verfügbar sind</a> weiter unten.
    </li>
    <li><b>Umbenennen …</b> ändert den Namen, der in Rupert gezeigt wird, nicht den Namen des Ordners auf dem Laufwerk.</li>
    <li>
      <b>Aus Rupert entfernen …</b> zeigt den Ordner nicht mehr. Der Ordner und seine Dateien bleiben genau dort, wo sie
      sind.
    </li>
  </ul>
  <h3 id="protected">Geschützte PDFs</h3>
  <p>
    Manche PDFs lassen sich nur mit einem Passwort öffnen, etwa viele Kontoauszüge. Rupert fragt in den Details (oder im
    Eingang) danach und zeigt, liest und durchsucht das Dokument dann wie jedes andere. Das Passwort wird
    {keychain} aufbewahrt und auch bei anderen geschützten PDFs probiert; ein gemeinsames Passwort für alle
    Auszüge geben Sie also nur einmal ein. Die Datei selbst bleibt geschützt; andere Programme fragen weiterhin nach dem
    Passwort. <b>Einstellungen ▸ Bibliothek ▸ Geschützte PDFs</b> vergisst die Passwörter, und der Zustand der Bibliothek
    zeigt die Dokumente, für die noch ein <b>Passwort nötig</b> ist.
  </p>
  <ul>
    <li>
      Titel, Tags und Notizen, die Sie hinzufügen, werden im PDF gespeichert und mit ihm verschlüsselt. Lässt das PDF keine
      Änderungen zu oder ist es signiert, werden sie daneben gespeichert, mit demselben Passwort verschlüsselt. Ohne das
      Passwort lassen sich keine Angaben speichern; ein Scan im Eingang lässt sich trotzdem umbenennen und ablegen.
    </li>
    <li>
      Was in einem geschützten PDF steht, kommt nie lesbar in den gemeinsamen Katalog des Ordners. Andere Geräte kennen
      daher nur den Dateinamen, bis sie die Datei und ihr Passwort haben. Bei Dokumenten, die Sie
      <a href="#encrypting">verschlüsselt</a> haben, steht es verschlüsselt im Katalog: Computer mit Ihrem
      Bibliothekspasswort finden sie auch dann, wenn sie nur online verfügbar sind. Der Suchindex und die Seitenbilder auf
      diesem Computer sind nicht verschlüsselt.
    </li>
    <li>„Rupert fragen“ liest geschützte PDFs nur mit lokaler KI, nie mit einem Cloud-Modell.</li>
    <li>
      Verwenden Sie auf allen Ihren Computern diese oder eine neuere Version von Rupert: Ältere bewahren die Angaben zu
      geschützten PDFs lesbar daneben auf.
    </li>
  </ul>
  <h3 id="encrypting">Dokumente verschlüsseln</h3>
  <p>
    Klicken Sie mit der rechten Maustaste auf ein PDF (oder mehrere ausgewählte) und wählen Sie <b>Verschlüsseln …</b>, damit
    es auf der Festplatte und in der Cloud nicht lesbar ist. In Rupert ändert sich nichts: Sie können es weiterhin ansehen,
    durchsuchen und seine Angaben bearbeiten. Andere PDF-Programme fragen nach Ihrem <b>Bibliothekspasswort</b>.
    <b>Verschlüsselung entfernen …</b> macht es rückgängig.
  </p>
  <p>
    Das Bibliothekspasswort sind sechs Wörter, die Rupert beim ersten Mal erstellt, ein Passwort für alles, was Sie
    verschlüsseln. Es wird {keychain} aufbewahrt. <b>Drucken Sie das Wiederherstellungsblatt</b> und bewahren Sie es sicher
    auf: Ohne diese Wörter lassen sich die Dokumente nicht mehr öffnen, und niemand kann sie wiederherstellen. Einstellungen
    ▸ Bibliothek zeigt es erneut. Geben Sie auf einem anderen Computer die Wörter ein, wenn Rupert nach dem Passwort eines
    verschlüsselten Dokuments fragt.
  </p>
  <p id="kept-encrypted">
    <b>Verschlüsselt gehaltene Ordner:</b> Klicken Sie mit der rechten Maustaste auf einen Ordner und wählen Sie
    <b>Verschlüsselt halten …</b>. Rupert verschlüsselt die PDFs darin und in den Ordnern darin, und von da an jedes PDF, das
    Sie in Rupert dort ablegen, dorthin verschieben oder dort loslassen; der Ordner zeigt ein Schloss. Dokumente, die keine
    PDFs sind, bleiben lesbar. PDFs, die auf anderem Weg ankommen (aus einer anderen App oder von einem anderen Computer),
    PDFs, die nur online sind, und signierte PDFs werden nicht verschlüsselt: <b>Zustand der Bibliothek</b> listet sie unter
    <b>Nicht verschlüsselt</b>, mit <b>Verschlüsseln …</b>. Ein Dokument, das aus dem Ordner verschoben wird, bleibt
    verschlüsselt. Der Eingang kann nicht in einem verschlüsselt gehaltenen Ordner liegen. Auf einem Computer ohne Ihr
    Bibliothekspasswort fragt Rupert nach den sechs Wörtern, bevor dort etwas abgelegt wird. <b>Nicht mehr verschlüsselt
    halten …</b> lässt die Dokumente verschlüsselt.
  </p>
  <ul>
    <li>Ältere Kopien bleiben lesbar: im Versionsverlauf und Papierkorb Ihres Cloud-Dienstes und in Backups.</li>
    <li>Datei- und Ordnernamen, Größen und Daten sind weiterhin zu sehen.</li>
    <li>
      Rupert schreibt eine neue Datei und prüft, ob sie dem Original gleicht, bevor es dieses ersetzt. Signierte,
      eingeschränkte oder beschädigte PDFs bleiben, wie sie sind.
    </li>
    <li>
      <b>Senden:</b> Teilen …, Per E-Mail senden … und Exportieren … fragen, wie die Kopie mitgehen soll: mit einem Passwort
      nur für dieses Mal oder ungeschützt. Ihr Bibliothekspasswort geht nie mit. <b>Mit Passwort teilen …</b> macht dasselbe
      mit jedem PDF. Das Passwort einer Kopie bewahrt Rupert nicht auf. Verschlüsselte Dokumente lassen sich nicht in andere
      Apps ziehen.
    </li>
    <li>In der Liste eines Exports erscheinen geschützt mitgehende Dokumente nur mit Dateiname und Ordner.</li>
  </ul>
  <h3 id="online-only">Dateien, die nur online verfügbar sind</h3>
  <p>
    iCloud Drive, OneDrive und Google Drive können Dateien nur in der Cloud behalten, um Platz zu sparen. Rupert zeigt
    sie mit einem Wolkensymbol <span class="cloud">☁</span> und öffnet sie nie von sich aus, denn Öffnen lädt sie
    herunter. Sie finden sie trotzdem über ihren Namen und die Angaben, die Rupert über sie kennt, und beim Öffnen werden
    sie wie gewohnt heruntergeladen. Klicken Sie auf die Wolke, um nur diese Datei herunterzuladen: Rupert liest dann
    ihren Text, und die Datei bleibt auf dem Computer.
  </p>
  <p>
    Unter Windows teilt Google Drive in der Einstellung <b>Dateien streamen</b> anderen Apps nicht mit, welche Dateien
    auf dem Computer liegen, daher behandelt Rupert jede Datei auf dem Laufwerk <b>Google Drive (G:)</b> als nur online.
    Titel, Tags und Text kommen dann von Rupert auf einem anderen Computer (über den gemeinsamen Katalog) oder von
    <b>Nur-online-Dateien zum Indexieren laden</b>. Mit <b>Dateien spiegeln</b> liegt alles auf dem Computer und wird
    normal gelesen. Haben Sie den Ordner einer Quelle im Explorer <b>Offline verfügbar</b> gemacht, schalten Sie im
    Menü <b>⋯</b> der Quelle (oder unter Einstellungen ▸ Bibliothek) <b>Dateien hier sind offline verfügbar</b> ein:
    Rupert behandelt ihre Dateien dann wie Dateien auf diesem Computer, mit Vorschauen und Text. Der Eingangsordner
    wird ohnehin gelesen.
  </p>
  <p>
    Um den <em>Text</em> von Dokumenten zu durchsuchen, die nur online verfügbar sind, schalten Sie für diesen Ordner
    <b>Nur-online-Dateien zum Indexieren laden</b> ein. Rupert lädt sie dann nach und nach herunter, liest ihren Text, behält ein
    kleines Bild der ersten Seite jedes PDFs und gibt den Platz wieder frei. PDFs, deren Text schon bekannt ist, werden
    ebenfalls einmal geladen, wenn es auf diesem Computer noch kein Bild von ihnen gibt. An den Dateien ändert sich nichts. Bei einem großen Ordner kann das Stunden dauern;
    Dateien über 100 MB werden übersprungen. Was Rupert dabei erfährt, wird im Ordner selbst gespeichert, sodass Ihre
    anderen Computer (und die iPhone-App) diese Dokumente durchsuchen können, ohne sie erneut herunterzuladen.
  </p>
  <p>
    Um einen Ordner sofort vollständig zu aktualisieren, klicken Sie ihn mit der rechten Maustaste an (in der
    Seitenleiste oder in der Ordneransicht, oder im Menü <b>⋯</b> einer Quelle) und wählen <b>Diesen Ordner
    indexieren</b>. Rupert liest alle Dokumente darin und in seinen Unterordnern erneut und lädt die nur online
    verfügbaren herunter, um sie zu lesen und ein Bild zu behalten; danach gibt er den Platz wieder frei. Das geht auch,
    wenn <b>Nur-online-Dateien zum Indexieren laden</b> ausgeschaltet ist.
  </p>
  <p>
    Während Rupert indexiert oder herunterlädt, zeigt die Fensterecke unten rechts den Fortschritt, mit
    <b>Anhalten</b>. Anhalten lässt die aktuelle Datei noch fertig werden und hält dann an; Erledigtes bleibt erhalten.
    <b>Fortsetzen</b> oder der nächste Start von Rupert macht weiter.
  </p>
</section>

<!-- MARK: Zustand der Bibliothek -->
<section id="health">
  <h2>Zustand der Bibliothek</h2>
  <p>
    <b>Zustand der Bibliothek</b> in der Seitenleiste (oder ein Klick auf die Zahlen in der Statuszeile) zeigt, was in
    Ihrer Bibliothek besser sein könnte, und wie es sich beheben lässt. <b>Zeigen</b> listet die Dokumente einer Zeile;
    wählen Sie eines, um rechts seine Angaben zu sehen. <b>Zeigen für</b> beschränkt es auf eine Quelle. Solange es
    offen ist, durchsucht das Suchfeld diese Ansicht: Jede Zeile zählt die passenden Dokumente („3 von 41“), und
    <b>Zeigen</b> und die Korrekturen gelten nur für diese.
  </p>
  <ul>
    <li>
      <b>Doppelte Kopien</b>: <b>Nach Duplikaten suchen …</b> vergleicht Ihre Dokumente; mit <b>Nur PDFs</b> in seinem
      Fenster nur Ihre PDFs (Bilder und andere Dateien bleiben außen vor; Rupert merkt sich die Wahl). <i>Dieselbe Datei</i> heißt
      dieselben Bytes; <i>derselbe Text</i> findet auch eine Kopie, in die Rupert Angaben geschrieben hat, oder ein
      zweimal gescanntes Papier. Rupert markiert die Kopie, die bleibt (die mit den meisten Angaben, im genaueren Ordner,
      mit dem saubereren Namen); ändern Sie das nach Belieben. <b>Vergleichen …</b> (oder ein Klick auf die Seite einer
      Kopie) zeigt bis zu drei Kopien nebeneinander, jeweils dieselbe Seite (<kbd>←</kbd> <kbd>→</kbd> blättern sie
      gemeinsam), mit <b>Diese behalten</b>, <b>Öffnen</b> und <b>{reveal}</b>. Eine Kopie für den Papierkorb hat dort und
      in der Liste einen Papierkorb, um nur sie sofort zu verschieben. Sind Kopien so in Ordnung, legt <b>Alle
      behalten</b> die Gruppe beiseite: Rupert merkt sie sich bei der Bibliothek (im verborgenen Ordner
      <code>.rupert</code> der Quelle, sodass Ihre anderen Computer sie ebenfalls beachten) und zeigt sie nur wieder,
      wenn eine weitere Kopie hinzukommt. <b>Einstellungen ▸ Bibliothek</b> bietet für jede Quelle
      <b>Zurücksetzen</b>. Die anderen kommen in den Papierkorb, nie endgültig
      gelöscht, nachdem die behaltene ihre Tags und Notizen übernommen hat. Nur online verfügbare Kopien mit gleicher
      Größe und gleichem Namen sind nur <i>wahrscheinlich gleich</i>: Rupert zeigt sie und lässt sie in Ruhe.
    </li>
    <li>
      <b>Kein Text</b>: <b>Text erkennen …</b> liest Scans ohne Text, wie der Eingang. PDFs erhalten eine unsichtbare
      Textebene (der Rest der Datei bleibt, wie er ist); bei Bildern bleibt der Text in Ruperts verborgener
      Begleitdatei.
    </li>
    <li>
      <b>Nur online, Text unbekannt</b>: <b>Zum Indexieren laden …</b> lädt sie herunter, um ihren Text zu lesen, und
      gibt den Platz danach wieder frei (wie <a href="#online-only">Diesen Ordner indexieren</a>).
    </li>
    <li>
      <b>Kein Dokumentdatum</b> und <b>Keine Tags</b>: <b>Angaben vorschlagen …</b> lässt die lokale KI aus dem Text,
      den Rupert schon hat, einen Titel, ein Datum und Tags vorschlagen, ohne etwas herunterzuladen, in einer Tabelle,
      die Sie vor dem Sichern prüfen.
    </li>
    <li>
      <b>Scanner-Namen</b> („Scan 2026-11-12 08.31.pdf“): Die Liste ist nach Ordnern geordnet, mit <b>Dokumente in
      diesem Ordner umbenennen …</b> für jeden.
    </li>
    <li><b>Passwort nötig</b>: <a href="#protected">geschützte PDFs</a>, deren Passwort Rupert noch nicht kennt.</li>
    <li><b>Nicht lesbar</b>: beschädigte PDFs.</li>
    <li>
      <b>Nicht verschlüsselt</b> (nur wenn es welche gibt): PDFs in <a href="#kept-encrypted">verschlüsselt gehaltenen
      Ordnern</a>, die nicht verschlüsselt sind, mit <b>Verschlüsseln …</b> für die auf diesem Computer.
    </li>
  </ul>
</section>

<!-- MARK: Finden -->
<section id="finding">
  <h2>Dokumente finden</h2>
  <h3 id="quick-open">Schnell öffnen</h3>
  <p>
    Drücken Sie <kbd>{cmd}K</kbd>{mac ? " (oder wählen Sie Ablage ▸ Schnell öffnen …)" : ""} und tippen Sie ein paar
    Buchstaben eines Namens, um direkt zu einem Ordner, einem Dokument (nach Titel oder Dateiname), einem Tag oder einem
    Befehl wie Eingang, Tags verwalten oder Einstellungen zu gelangen. Bevor Sie tippen, bietet es die zuletzt geöffneten
    oder angesehenen Dokumente und Ihre favorisierten Ordner an. <kbd>↑</kbd> <kbd>↓</kbd> wählen, die Eingabetaste
    führt hin: Ein Ordner öffnet sich, ein Dokument erscheint ausgewählt in seinem Ordner, ein Tag zeigt seine Dokumente.
    <kbd>{mac ? "⌘↩" : "Strg+Eingabe"}</kbd> öffnet ein Dokument stattdessen in seiner App. <kbd>Esc</kbd> schließt es.
  </p>
  <h3>Suchen</h3>
  <p>
    Tippen Sie in das Suchfeld oben ({cmd}F). Rupert sucht in Titeln, Dateinamen, Tags, Notizen und im Text der
    Dokumente, in allen Bibliotheksordnern. Jedes eingegebene Wort muss vorkommen; das letzte darf ein Wortanfang sein,
    sodass <kbd>impel</kbd> „Impeller“ findet. Akzente und Umlaute spielen keine Rolle. Mit <kbd>Esc</kbd> löschen Sie die
    Suche.
  </p>
  <p>
    Unter dem Suchfeld grenzen Sie die Suche ein: nach <b>Datum</b> (dieses Jahr, letztes Jahr oder ein gewählter
    Zeitraum; das Datum auf dem Dokument, sonst das seiner Datei), nach <b>Art</b> (PDF, Bild, Office, Text, E-Mail) und
    nach <b>Ort</b>: überall, in der Quelle des geöffneten Ordners oder im geöffneten Ordner mit seinen Unterordnern. Das
    geht auch ohne Suchwörter: <b>Letztes Jahr</b> und <b>PDF</b> zeigen alle PDFs des letzten Jahres. <b>Beste
    Treffer</b> und <b>Neueste</b> über den Ergebnissen ändern die Reihenfolge. <b>Von</b> und <b>Fälligkeit</b> (ab
    heute oder vor heute) grenzen sie auf den Absender und das Fälligkeitsdatum ein; haben die Ergebnisse Beträge, steht
    ihre Summe darüber (aller Treffer, je Währung). <kbd>Esc</kbd> löscht Suchwörter und Filter.
  </p>
  <p>In den Ergebnissen führt <b>In Rupert zeigen</b> (bei den Angaben) zum Ordner des Dokuments.</p>
  <h3 id="meaning">Suche nach Bedeutung</h3>
  <p>
    Schalten Sie <b>Einstellungen ▸ Suche ▸ Auch inhaltlich ähnliche Dokumente finden</b> ein (oder nehmen Sie das
    Angebot unter Ihren ersten Suchergebnissen an), dann finden Suchen auch Dokumente, die dasselbe mit anderen Worten
    oder in einer anderen Sprache sagen: <kbd>Kfz-Versicherung</kbd> findet die Verlängerung Ihrer Autoversicherung („Car
    insurance renewal“), <kbd>seguro del auto</kbd> ebenso. Sie stehen unter den Treffern mit Ihren Wörtern, als
    <b>Verwandt</b>, und die Filter unter dem Suchfeld gelten auch für sie. Auch die Suchen von „Rupert fragen“ finden
    sie.
  </p>
  <p>
    Dafür lädt Rupert einmalig ein kleines Modell (IBMs Granite Embedding, etwa 210 MB, von Hugging Face) und führt es
    auf diesem Computer aus: Ihre Dokumente verlassen ihn nie. Danach geht er Ihre Dokumente durch, wenn gerade nichts
    anderes zu tun ist, wie die Statuszeile zeigt (<b>Anhalten</b> unterbricht das); später brauchen nur neue und
    geänderte Dokumente einen Moment. In Cloud-Ordnern wird das Ergebnis mit dem Katalog des Ordners aufbewahrt, sodass
    Ihre anderen Computer es nicht noch einmal tun müssen. Dokumente ohne Text (Fotos, noch nicht erkannte Scans) werden
    nur über ihren Namen und ihre Angaben gefunden.
  </p>
  <p>
    Die Apps für iPhone und Android suchen ebenfalls nach Bedeutung, mit dem, was dieser Computer vorbereitet hat:
    siehe <a href="#iphone">Die iPhone-App</a>.
  </p>
  <h3>Tags</h3>
  <p>
    Schalten Sie die Seitenleiste auf <b>Tags</b>. Ohne Eingabe zeigt sie Ihre meistverwendeten Tags; tippen Sie, um die
    Liste einzugrenzen, oder klicken Sie darunter auf <b>Alle … anzeigen</b>. Klicken Sie auf Tags, um mehrere
    auszuwählen, und wählen Sie unter <b>Treffer</b>:
  </p>
  <ul>
    <li><b>Eines</b>: Dokumente mit mindestens einem der ausgewählten Tags.</li>
    <li>
      <b>Alle</b>: Dokumente mit allen ausgewählten Tags. Die Liste bietet dann nur noch Tags an, die dazu passen.
    </li>
  </ul>
  <p>
    Der Tag-Filter lässt sich mit dem Suchtext und den Favoriten kombinieren. Das × eines Tags über der Liste entfernt
    es.
  </p>
  <h3>Favoriten</h3>
  <p>
    Klicken Sie auf den ☆ an einem Dokument, um es zum Favoriten zu machen, oder wählen Sie nach einem Rechtsklick
    <b>Zu Favoriten hinzufügen</b>. In der Liste und in den Suchergebnissen hat jedes Dokument einen blassen ☆; bei den
    Symbolen erscheint er, wenn Sie auf ein Dokument zeigen, und in den Angaben und in der Galerie ist er immer da.
    Favoriten behalten ihren ★: Klicken Sie darauf oder wählen Sie <b>Aus Favoriten entfernen</b>, um ihn zu
    entfernen. Bei einem PDF, das nur online verfügbar ist, lädt das Entfernen des Sterns die Datei herunter, weil der
    Stern in der Datei gespeichert ist. Einen Ordner markieren Sie genauso: mit dem ☆ neben seinem Pfad über der
    Dokumentliste, mit seinem ☆ in der Liste oder mit <b>Zu Favoriten hinzufügen</b> nach einem Rechtsklick auf ihn in
    der Liste oder der Seitenleiste. <b>Favoriten</b> in der Seitenleiste zeigt beides. Favoriten werden mit den
    Dateien gespeichert und erscheinen deshalb auch auf Ihren anderen Computern und auf dem iPhone.
  </p>
  <h3 id="saved-searches">Gespeicherte Suchen</h3>
  <p>
    Eine Suche, die Sie öfter brauchen, kann in der Seitenleiste bleiben: Während Sie suchen, speichert
    <b>Suche speichern …</b> (neben der Anzahl der Ergebnisse) die Wörter, die Tags mit „eines/alle“, Favoriten und die
    Filter unter einem Namen, im Abschnitt <b>Gespeicherte Suchen</b> unter den Favoriten. Ein Klick führt sie erneut
    aus, daher erscheinen auch neue Dokumente; Daten bleiben relativ („dieses Jahr“ ist das aktuelle Jahr). Mit einem
    Rechtsklick können Sie <b>Umbenennen …</b>, <b>Durch aktuelle Suche ersetzen</b> (nachdem Sie die Suche auf dem
    Bildschirm geändert haben) oder <b>Entfernen …</b> (nur die Suche wird vergessen). Eine gespeicherte Suche wird bei
    der Quelle gespeichert, in der sie sucht (eine Suche über alle Quellen bei der ersten), in deren verborgenem
    Ordner <code>.rupert</code>, daher sehen Ihre anderen Computer und die
    Rupert-Apps für Telefone sie auch. Rupert fragen kann sie auflisten und eine
    zeigen: „zeig meine Steuersuche“.
  </p>
</section>

<!-- MARK: Angaben -->
<section id="details">
  <h2>Titel, Tags und Daten</h2>
  <p>Wählen Sie ein Dokument aus, um rechts seine Angaben zu sehen und zu bearbeiten:</p>
  <ul>
    <li><b>Titel</b>: ein lesbarer Name, unabhängig vom Dateinamen.</li>
    <li>
      <b>Dokumentdatum</b>: das Datum auf dem Papier (Rechnungsdatum, Datum eines Briefs), nicht das Datum des Scans.
    </li>
    <li><b>Tags</b>: so viele Sie möchten. Tippen und mit Return oder einem Komma hinzufügen.</li>
    <li><b>Notizen</b>: alles, was Sie sich dazu merken möchten.</li>
    <li><b>Von</b>: wer es geschickt oder ausgestellt hat (eine Firma, ein Amt, eine Person).</li>
    <li><b>Betrag</b> und <b>Währung</b>: die Summe, die zu zahlen ist oder bezahlt wurde.</li>
    <li><b>Fällig am</b>: bis wann es zu zahlen ist oder bis wann es gilt (ein Pass, eine Garantie).</li>
  </ul>
  <p>
    Klicken Sie auf <b>Speichern</b>, um die Änderungen zu behalten, oder auf <b>Zurücksetzen</b>, um sie zu verwerfen.
    Sie werden im PDF selbst gespeichert, an der üblichen Stelle, die auch andere Programme (Acrobat, Vorschau und viele
    mehr) lesen. Dateien, die keine Angaben aufnehmen können, etwa Word-Dokumente oder Fotos, bewahren sie in einer
    kleinen versteckten Datei daneben auf. Die Angaben zeigen, welches von beiden zutrifft.
  </p>
  <p>
    Bei einem PDF, das nur online verfügbar ist, klicken Sie auf <b>Laden und Angaben anzeigen</b>, um zu lesen, was darin
    gespeichert ist. Beim Speichern von Änderungen an einer Datei, die nur online verfügbar ist, wird sie zuerst
    heruntergeladen.
  </p>
  <h3 id="from-amount-due">Von wem, wie viel und bis wann</h3>
  <p>
    Im Eingang schlägt die lokale KI <b>Von</b>, <b>Betrag</b> und <b>Fällig am</b> zusammen mit den anderen Feldern
    vor, aber nur, wenn der Text des Dokuments sie zeigt; so erfindet sie keine Beträge oder Daten. Sind mehrere Dokumente
    ausgewählt, zählt <b>Details</b> ihre Beträge zusammen (je Währung). Die Spalten <b>Von</b>, <b>Betrag</b> und
    <b>Fällig am</b> blenden Sie mit einem Rechtsklick auf die Spaltentitel ein. „Rupert fragen“ findet Dokumente
    danach und zählt Beträge zusammen: „Wie viel habe ich dieses Jahr beim Zahnarzt bezahlt?“, „Was muss ich noch
    zahlen?“.
  </p>
  <p>
    Für Dokumente, die Sie schon haben: Rechtsklick auf einen Ordner (oder das <b>⋯</b> einer Quelle, oder eine
    Auswahl) ▸ <b>Angaben lesen …</b>. Die lokale KI liest sie aus dem Text, den Rupert schon hat, ohne etwas
    herunterzuladen, ein Dokument nach dem anderen (<b>Stoppen</b> beendet es). Prüfen Sie die Tabelle, ändern Sie,
    was Sie möchten, und sichern Sie die angekreuzten Zeilen. Nur online verfügbare Dokumente erhalten die Angaben, wenn
    sie das nächste Mal auf diesem Computer sind. Belege aus ScanSnap Home bringen beim Import Händler und Betrag mit.
  </p>
</section>

<!-- MARK: Demnächst fällig -->
<section id="reminders">
  <h2>Demnächst fällig und Erinnerungen</h2>
  <p>
    <b>Demnächst fällig</b> in der Seitenleiste zeigt Dokumente mit <b>Fälligkeitsdatum</b>, sobald ihre
    Erinnerungszeit beginnt: Rechnungen eine Woche vorher, Pässe, Verträge und Garantien drei Monate vorher (beides
    ändern Sie unter <b>Einstellungen ▸ Erinnerungen</b>). Überfälliges steht oben, dann die nächsten 7 Tage, die
    nächsten 30 Tage und Späteres. Die Zahl daneben zählt, was überfällig oder innerhalb von 7 Tagen fällig ist, und
    wird rot, wenn etwas überfällig ist. <b>Zeigen</b> wechselt zu allem mit Datum oder zu den erledigten Dokumenten.
    Solange „Demnächst fällig“ offen ist, durchsucht das Suchfeld diese Liste: Was Sie eingeben (und die Filter darunter)
    grenzt sie ein, nach Titel, Absender und Text. <kbd>Esc</kbd> zeigt wieder die ganze Liste.
  </p>
  <p>
    <b>Erledigt</b> (bezahlt, verlängert oder erledigt) nimmt ein Dokument von der Liste; es bleibt in seinem Ordner.
    <b>⋯</b> bietet <b>Später erinnern</b> (morgen, in 3 Tagen, nächste Woche), <b>Zum Kalender hinzufügen …</b>
    (ein Termin am Fälligkeitsdatum mit einem Hinweis, wenn die Erinnerung beginnt, für jede Kalender-App) und
    <b>Im Ordner zeigen</b>. Unter <b>Details</b> legt <b>Erinnern</b> fest, wie früh ein Dokument erscheint, und das
    Kästchen <b>Erledigt</b> markiert es als erledigt oder nicht. Das alles wird im Dokument gespeichert, daher zeigen
    Ihre anderen Computer dieselbe Liste.
  </p>
  {#if mac || windows}
    <p>
      Um auch außerhalb von Rupert erinnert zu werden, schalten Sie <b>Einstellungen ▸ Erinnerungen ▸ Mitteilungen
      senden</b> ein: <b>Eine Zusammenfassung pro Tag</b> (an Tagen, an denen etwas fällig ist, zur gewählten Uhrzeit)
      oder <b>Eine für jedes Dokument</b>{#if mac}, mit den Tasten <b>Erledigt</b>, <b>Zeigen</b> und
        <b>Morgen</b>{/if}. Rupert übergibt sie {mac ? "macOS" : "Windows"} im Voraus, daher kommen sie auch, wenn
      Rupert geschlossen ist.
      {#if mac}macOS fragt einmal, ob Rupert Mitteilungen senden darf; Banner, Töne und Fokus stellen Sie unter
        Systemeinstellungen ▸ Mitteilungen ▸ Rupert ein. <b>Anzahl auf Ruperts Symbol im Dock zeigen</b> bringt die
        Zahl aus der Seitenleiste ins Dock.{/if}
    </p>
  {/if}
  <p>
    Brauchen Sie das nicht? Schalten Sie <b>Erinnerungen und „Demnächst fällig“</b> ganz oben unter
    <b>Einstellungen ▸ Erinnerungen</b> aus: „Demnächst fällig“ verschwindet aus der Seitenleiste, und die Details
    zeigen weder <b>Erinnern</b> noch <b>Erledigt</b>. Fälligkeitsdaten bleiben.
  </p>
  <p>
    Die Apps für iPhone und Android zeigen „Demnächst fällig“ ebenfalls, im Tab „Bibliothek“: jedes Dokument mit
    Fälligkeitsdatum, das nicht erledigt ist (die Erinnerungszeiten gehören zu diesem Computer, daher nutzt das Telefon
    sie nicht). Als erledigt markieren Sie Dokumente hier.
  </p>
</section>

<!-- MARK: Tags -->
<section id="tags">
  <h2>Tags verwalten</h2>
  <p>
    Klicken Sie mit der Seitenleiste auf <b>Tags</b> auf <b>Tags verwalten …</b>. Wählen Sie ein Tag, um es
    <b>umzubenennen</b>, mehrere, um sie zu einem <b>zusammenzuführen</b>, oder verwenden Sie <b>Löschen …</b>, um Tags
    aus allen Dokumenten zu entfernen. Rupert zeigt vorher, wie viele Dokumente sich ändern, und ändert jedes Dokument
    dort, wo seine Angaben gespeichert sind.
  </p>
  <p>
    Dokumente, die nur online verfügbar sind, werden dafür nach Möglichkeit nicht heruntergeladen: Die Änderung wird
    neben ihnen vermerkt und kommt ins PDF, wenn es das nächste Mal gespeichert wird. Würde ein PDF, das nur online
    verfügbar ist, durch eine Änderung ganz ohne Tags bleiben, fragt Rupert vor dem Herunterladen.
  </p>
</section>

<!-- MARK: Eingang -->
<section id="inbox">
  <h2>Der Eingang</h2>
  <p>
    Der Eingang ist ein Ordner, in dem neue Scans ankommen: der Ordner, in den Ihre Scannersoftware speichert, oder der,
    in den Scans aus Rupert und vom iPhone gehen. Er muss in einem Ihrer Bibliotheksordner liegen. Wählen Sie ihn unter
    <b>Einstellungen ▸ Eingang</b>. Um Dateien von Ihrem Computer hinzuzufügen, ziehen Sie sie auf <b>Eingang</b> in
    der Seitenleiste oder in den geöffneten Eingang.
    In der Listenansicht sortieren Sie den Eingang mit einem Klick auf eine Spaltenüberschrift (Name, Vorschlag, Ordner
    oder Geändert); ein weiterer Klick kehrt die Reihenfolge um. Rupert merkt sich die Auswahl.
  </p>
  <p>Mit jeder neuen Datei macht Rupert Folgendes:</p>
  <ol>
    <li>
      <b>Es erkennt den Text</b>, wenn es ein Scan ohne Text ist, und fügt dem PDF eine unsichtbare Textebene hinzu, damit
      jede PDF-App es durchsuchen kann. Das geschieht auf diesem Computer ({mac
        ? "mit Apples eingebauter Texterkennung"
        : "mit Tesseract, falls installiert"}). Ein- und ausschalten unter <b>Einstellungen ▸ Texterkennung</b>.
    </li>
    <li>
      <b>Es schlägt Titel, Datum, Tags und Ordner vor</b>, mit <a href="#local-ai">lokaler KI</a> (LM Studio, Ollama oder
      einer ähnlichen App), sofern sie läuft. Rupert schlägt Ordner vor, in denen bereits ähnliche Dokumente liegen.
    </li>
    <li>Es wartet auf Sie. Nichts wird bewegt, bevor Sie es sagen.</li>
  </ol>
  <p>
    Klicken Sie in der Seitenleiste auf <b>Eingang</b>, um zu prüfen. Sehen Sie sich den Vorschlag an, ändern Sie, was
    Sie möchten, und klicken Sie auf <b>Ablegen</b> ({cmd}{mac ? "↩" : "Enter"}). Rupert schreibt die Angaben in die
    Datei, benennt sie um und bewegt sie in den Ordner. Die zwei kreisenden Pfeile neben dem roten Papierkorb (<b>Neu vorschlagen</b>) bitten die lokale KI um einen
    neuen Vorschlag; sie drehen sich, solange sie arbeitet.
  </p>
  <p>
    Die wartenden Scans füllen die Mitte des Fensters, mit den Titeln, die Rupert vorschlägt. Durchsuchen Sie sie (nach
    Name, vorgeschlagenem Titel, Tags, Ordner oder ihrem Text), und wechseln Sie wie in einem Ordner zwischen
    <b>Liste</b>, <b>Große Symbole</b> und <b>Galerie</b>; Rupert merkt sich die Ansicht für den Eingang. Die Seite des
    gewählten Scans steht oben in der rechten Spalte, über dem Formular, in jeder Ansicht: Blättern Sie mit den Pfeilen
    auf der Seite oder mit <kbd>Bild ↑</kbd> und <kbd>Bild ↓</kbd>, und klicken Sie darauf oder drücken Sie die
    <kbd>Leertaste</kbd>, um die <a href="#viewer">Seitenansicht</a> zu öffnen (<kbd>Leertaste</kbd> oder Escape
    schließt sie wieder). In der Galerie ist die Seite außerdem groß in der Mitte.
    Die Seite nimmt den Platz, den <b>Ablegen</b> übrig lässt: Ziehen Sie die Kante dazwischen, um ihre Höhe festzulegen;
    in einem kleinen Fenster wird sie kleiner oder verschwindet, damit das Formular nie gescrollt werden muss (siehe
    <a href="#page-preview">Seitenvorschau</a>).
  </p>
  <p id="file-all">
    Vorschläge lernen daraus, wie Sie ablegen: Die lokale KI sieht auch die zwei oder drei bereits abgelegten
    Dokumente, die dem Scan am ähnlichsten sind, mit dem Titel, Ordner und den Tags, die Sie ihnen gegeben haben, daher
    bleibt eine einmal gemachte Korrektur erhalten. Ein Vorschlag ist <b>Sicher</b>, wenn sein Ordner dort ist, wo die
    meisten dieser ähnlichen Dokumente liegen (mindestens zwei, vom selben Absender, wenn bekannt), sonst <b>Prüfen</b>,
    mit dem Grund unter <b>Ablegen</b>; ein Klick zeigt die Dokumente, aus denen er gelernt hat. <b>Alle sicheren
    ablegen …</b> oben im Eingang listet jeden sicheren Scan mit neuem Namen, Ordner und Tags; entfernen Sie Häkchen,
    um einzelne zu lassen, dann <b>Ablegen</b>. Bearbeiten ▸ Ablegen widerrufen holt alle zurück. Nichts wird ohne
    Ihren Klick abgelegt, und nichts über Sie wird gespeichert: Die Beispiele kommen aus Ihrer Bibliothek.
  </p>
  <p id="inbox-cloud">
    Liegt der Eingangsordner in iCloud Drive, OneDrive, Google Drive oder Dropbox, kann das System Scans nur online
    behalten, um Platz zu sparen. Rupert lädt sie dann von selbst wieder herunter, um sie zu zeigen, zu lesen und
    abzulegen, und zeigt bis dahin das Bild der Seite, das es behalten hat. Damit sie von Anfang an auf diesem Computer
    bleiben, behalten Sie den Ordner geladen: <b>Einstellungen ▸ Eingang</b> zeigt den Schritt für Ihren
    Dienst{windows ? ", und bei OneDrive oder Dropbox eine Taste, die das erledigt" : ""}.
  </p>
  <p>
    <b>Ordner</b> zeigt den ganzen Pfad dorthin, wo das Dokument abgelegt wird, den Ordner selbst fett (der Name der Quelle
    entfällt, wenn Sie nur eine haben). Um einen anderen zu wählen, klicken Sie darauf und tippen einen Teil eines
    Ordnernamens: Zuerst kommen die vorgeschlagenen Ordner, dann alle passenden, jeweils mit ihrem Ort. Wählen Sie mit den
    Pfeiltasten und der Eingabetaste oder per Klick. Die Ordnertaste neben dem Feld oder <b>Alle Ordner durchsuchen …</b>
    am Ende der Liste öffnet alle Ordner als Baum; dort erstellt <b>Neuer Ordner …</b> einen Ordner im ausgewählten und
    wählt ihn. Die Vorschläge unter dem Feld zeigen gerade so viel vom Pfad, dass man sie unterscheiden kann.
  </p>
  <p>
    In der Liste des Eingangs zeigen lange Ordnerpfade die letzten zwei Ordner, etwa „…/Sol y Mar/Purchase“. Zeigen Sie
    auf einen Ordner oder auf ein Feld, das nicht seinen ganzen Text zeigt, um alles zu sehen.
  </p>
  <p>
    Um einen Scan stattdessen loszuwerden, klicken Sie unter dem Formular auf den roten Papierkorb
    (<b>{windows ? "Löschen …" : "In den Papierkorb legen …"}</b>), klicken Sie in der Liste mit der rechten Maustaste
    darauf oder drücken Sie <kbd>{deleteKey}</kbd>. Rupert fragt zuerst, weil ein neuer Scan vielleicht noch nirgends sonst
    gespeichert ist; er landet im Papierkorb, aus dem Sie ihn zurückholen können.
  </p>
  <p>
    Der Dateiname folgt dem Muster unter <b>Einstellungen ▸ Eingang</b>, bei <b>Dateinamen</b>: <code>{"{date}"}</code> (das Datum) und
    <code>{"{title}"}</code> (der Titel) werden ausgefüllt, sodass das Standardmuster <code>{"{date} {title}"}</code>
    Namen wie „2026-04-29 Verlängerung der Kfz-Versicherung.pdf“ ergibt. Gibt es eine Datei mit diesem Namen schon, hängt
    Rupert „(2)“ an; es überschreibt nie.
  </p>
  {#if !mac}
    <div class="note">
      Die Texterkennung unter Windows und Linux verwendet das kostenlose Programm <b>Tesseract</b>. Wenn die
      Einstellungen melden, dass keine Texterkennung gefunden wurde, installieren Sie Tesseract und starten Sie Rupert neu.
      {#if windows}Unter Windows zeigt <b>Einstellungen ▸ Texterkennung</b> einen winget-Befehl zum Kopieren und
        Einfügen in PowerShell; danach findet <b>Erneut prüfen</b> Tesseract ohne Neustart.{/if}
    </div>
  {/if}
</section>

<!-- MARK: Scannen -->
<section id="scanning">
  <h2>Scannen</h2>
  <h3 id="scan-with-phone">Mit dem Telefon</h3>
  {#if mac}
    <p>
      <b>Mit einem iPhone oder iPad in der Nähe</b> (Integrierte Kamera) brauchen Sie keine App: Klicken Sie im Eingang
      auf <b>Scannen …</b> und dann auf <b>Mit dem iPhone scannen …</b>, oder wählen Sie <b>Ablage ▸ Von iPhone oder iPad
      importieren</b>, und wählen Sie unter Ihrem iPhone <b>Dokumente scannen</b>. Scannen Sie die Seiten auf dem iPhone
      und tippen Sie auf <b>Sichern</b>: Das PDF kommt direkt in den Eingang. Das iPhone muss mit demselben Apple Account
      angemeldet sein wie der Mac, mit WLAN und Bluetooth eingeschaltet. Öffnet sich die Kamera des iPhones, zeigt aber
      kein Bild, starten Sie das iPhone neu.
    </p>
  {/if}
  <p>
    <b>Mit der Rupert-App</b> auf dem iPhone oder auf Android scannt die Kamera Papier in denselben Eingang. Klicken Sie
    im Eingang auf <b>Scannen …</b> und richten Sie die Kamera des Telefons auf den Code: Er öffnet den Tab Scannen von
    Rupert oder zeigt, wo Sie Rupert bekommen, falls es noch nicht auf dem Telefon ist. Wählen Sie im Tab Scannen den
    Eingangsordner, den das Fenster nennt. Das Telefon erreicht nur einen Eingang in iCloud Drive (iPhone), OneDrive
    oder Google Drive, nicht einen Ordner auf diesem Computer. Siehe <a href="#iphone">Die iPhone-App</a> und
    <a href="#android">Die Android-App</a>.
  </p>
  <h3>ScanSnap und andere Scannersoftware</h3>
  <p>
    Jede Scanner-App, die in einen Ordner speichert, funktioniert mit Rupert. Legen Sie für einen ScanSnap ein ScanSnap
    Home-Profil an, das PDFs in Ruperts Eingangsordner speichert. Rupert holt jeden neuen Scan von dort ab. Ein
    Netzwerkscanner ohne eigene Software funktioniert genauso: {#if mac}Wählen Sie in <b>Digitale Bilder</b> unter
      <b>Scannen nach</b> den Eingangsordner{:else if windows}Wählen Sie in der App <b>Windows-Scan</b> den Eingangsordner als
      Speicherort für Scans{/if}.
  </p>
  <h3 id="import-into-inbox">Viele Dateien importieren</h3>
  <p>
    Um viele vorhandene Dateien zu übernehmen (alte Scans, einen Ordner mit Kontoauszügen), klicken Sie im Eingang auf
    <b>Importieren …</b>{#if mac} oder wählen Sie <b>Ablage ▸ In den Eingang importieren …</b> (⇧⌘I){/if}. Ziehen Sie
    Dateien oder Ordner auf das Fenster oder verwenden Sie <b>Dateien hinzufügen …</b> und <b>Ordner hinzufügen …</b>;
    Ordner kommen mit allem, was darin ist. Das Fenster zeigt, wie viele Dokumente jeweils dazukommen; klicken Sie auf
    <b>Importieren</b>. Rupert kopiert sie in den Eingang (die Originale bleiben, wo sie sind, mit Namen und Datum) und zeigt
    den Fortschritt oben im Eingang, mit <b>Abbrechen</b>; jedes Dokument erscheint, sobald es da ist, und Rupert liest es
    und schlägt wie bei einem Scan einen Ablageort vor. Ein Dokument, dessen Inhalt schon in Ihrer Bibliothek ist, wird
    nicht noch einmal kopiert: Die Zusammenfassung nennt die Anzahl, und <b>Zeigen</b> listet sie mit ihrem Ablageort auf
    (ein Klick zeigt es dort). Dateien, die keine Dokumente sind, werden ausgelassen.
  </p>
  <h3 id="print-to-rupert">In Rupert drucken</h3>
  <p>
    Viele Dokumente kommen nie an einem Scanner vorbei: eine Rechnung im Browser, eine Kontoauszugsseite, eine
    Buchungsbestätigung.
    {#if mac}
      Schalten Sie unter <b>Einstellungen ▸ Eingang</b> <b>„In Rupert sichern“ zum PDF-Menü des Druckdialogs
      hinzufügen</b> ein. Wählen Sie dann in einer beliebigen App <b>Ablage ▸ Drucken</b>, öffnen Sie unten das Menü
      <b>PDF</b> und wählen Sie <b>In Rupert sichern</b>: Das PDF kommt in den Eingang, wo Rupert es liest und wie bei einem
      Scan einen Ablageort vorschlägt. (In der Mac App Store-Ausgabe fragt Rupert beim Einschalten, wo der Eintrag
      gesichert wird: im Ordner <b>PDF Services</b> in Ihrem Ordner „Library“; legen Sie ihn an, falls er fehlt.)
    {:else if windows}
      Schalten Sie unter <b>Einstellungen ▸ Eingang</b> <b>„Rupert-Eingang“ zum Menü „Senden an“ des Explorers
      hinzufügen</b> ein. Klicken Sie dann im Explorer mit der rechten Maustaste auf Dateien und wählen Sie <b>Senden an ▸
      Rupert-Eingang</b>, um sie in den Eingang zu legen. Um Gedrucktes zu übernehmen, wählen Sie den Drucker
      <b>Microsoft Print to PDF</b> und sichern Sie in den Eingangsordner.
    {:else}
      Drucken Sie in eine PDF-Datei und sichern Sie sie im Eingangsordner: Rupert liest sie und schlägt wie bei einem Scan
      einen Ablageort vor.
    {/if}
  </p>
</section>

<!-- MARK: ScanSnap Home -->
<section id="scansnap">
  <h2>Umstieg von ScanSnap Home</h2>
  <p>
    Wenn Sie Ihre Scans mit ScanSnap Home organisiert haben, kann Rupert übernehmen, was es weiß und nicht in den
    Dateien steht: Dokumentdaten, Favoriten, Angaben zu Belegen und den erkannten Text. Wählen Sie
    <b>Aus ScanSnap Home importieren …</b> unten in der Seitenleiste{mac ? " oder im Menü Ablage" : ""}.
  </p>
  <p>
    Rupert zeigt zuerst, was es gefunden hat und was es ändern wird, einschließlich ScanSnap-Ordnern, die noch nicht in
    Ihrer Bibliothek sind (<b>Als Bibliotheksordner hinzufügen</b>). Nichts, was Sie in Rupert festgelegt haben, wird
    überschrieben, Dateien, die nur online verfügbar sind, werden nicht heruntergeladen, und ein erneuter Import ändert
    nichts.
  </p>
</section>

<!-- MARK: Assistent -->
<section id="assistant">
  <h2>Rupert fragen</h2>
  <p>
    Klicken Sie auf die Chat-Taste unten rechts ({cmd}J), um Rupert in eigenen Worten nach Dokumenten zu fragen. Er sucht,
    liest und zeigt, was er findet, im Hauptfenster. Zum Beispiel:
  </p>
  <ul>
    <li>„Finde die Rechnung für den Impeller vom letzten Frühjahr“</li>
    <li>„Wie hoch ist die Selbstbeteiligung der Bootsversicherung?“</li>
    <li>„Zeig alles mit den Tags Taxes und 2025“</li>
    <li>„Öffne den Ordner Boat“</li>
  </ul>
  <p>
    Die Eule zeigt, was er gerade tut: nachdenken, suchen, ein Dokument lesen oder etwas öffnen. Eine Zeile unter dem
    Gespräch nennt den aktuellen Schritt. Fragen Sie in jeder Sprache: Rupert antwortet in derselben.
  </p>
  <ul>
    <li>
      <b>Stoppen</b> (die Taste ■ oder <kbd>Esc</kbd>) beendet eine Antwort sofort. Ihre Frage kommt zurück ins
      Eingabefeld, damit Sie sie ändern können.
    </li>
    <li><b>Neues Gespräch</b> (der kreisförmige Pfeil) beginnt von vorn.</li>
    <li>Das Zahnrad öffnet die Einstellungen des Assistenten.</li>
  </ul>
  <p>
    Rupert kann Ihre Bibliothek ansehen, <b>ändert aber nie</b> etwas: kein Umbenennen, Bewegen, Taggen oder Löschen. Er
    liest nur den Text, den Rupert bereits kennt, und lädt daher nie Dateien herunter, die nur online verfügbar sind.
  </p>
  <p>
    Stammt eine Antwort aus einem Dokument, nennt Rupert die Seite, etwa <b>Mietvertrag 2024, S. 3</b>. Ein Klick darauf
    zeigt diese Seite in der Seitenansicht, mit der Stelle markiert. Dokumente, die vor Rupert 0.9 erfasst wurden,
    bekommen ihre Seiten, sobald Rupert sie erneut gelesen hat; das geschieht nach dem Update von selbst.
  </p>
  <p>
    Standardmäßig läuft er mit lokaler KI auf diesem Computer. Stattdessen können Sie Claude oder einen anderen
    Cloud-Dienst wählen: siehe <a href="#ai-models">KI-Modelle einrichten</a>.
  </p>
  <p class="tip">Wenn Rupert Deutsch spricht, trägt die Eule Lederhosen.</p>
</section>

<!-- MARK: KI-Modelle -->
<section id="ai-models">
  <h2>KI-Modelle einrichten</h2>
  <p>Rupert verwendet KI an zwei Stellen, die getrennt eingerichtet werden:</p>
  <table>
    <thead><tr><th>Funktion</th><th>Wo sie läuft</th><th>Einstellungen</th></tr></thead>
    <tbody>
      <tr>
        <td>Vorschläge im Eingang (Titel, Datum, Tags, Ordner)</td>
        <td>Lokale KI, immer (auf diesem Computer oder in Ihrem lokalen Netzwerk)</td>
        <td><b>Einstellungen ▸ Lokale KI</b>, und <b>Vorschläge</b> unter <b>Einstellungen ▸ Eingang</b></td>
      </tr>
      <tr>
        <td>Rupert fragen (der Chat)</td>
        <td>Standardmäßig lokale KI, oder ein Cloud-Modell Ihrer Wahl</td>
        <td><b>Einstellungen ▸ Assistent</b></td>
      </tr>
    </tbody>
  </table>
  <p>
    Die Texterkennung verwendet überhaupt keine KI-Dienste: Sie läuft auf diesem Computer. Unter
    <b>Einstellungen ▸ Assistent</b> wählt das Menü <b>Modell</b> eine Art von Verbindung:
  </p>
  <ul>
    <li>
      <a href="#local-ai"><b>Lokale KI</b></a> (LM Studio, Ollama oder eine ähnliche App): privat und kostenlos, braucht
      einen leistungsfähigen Computer.
    </li>
    <li>
      <a href="#claude"><b>Claude (Anthropic, Cloud)</b></a>: mit einem API-Schlüssel oder Ihrem Anthropic-Konto (die
      monatlichen Guthaben eines Max-, Ultra- oder Team-Abos können es bezahlen).
    </li>
    <li>
      <a href="#chatgpt-plan"><b>ChatGPT mit Ihrem Abo (Cloud)</b></a>: Anmeldung mit ChatGPT; kein API-Schlüssel, nutzt
      Ihr ChatGPT-Abo.
    </li>
    <li>
      <a href="#openai"><b>OpenAI-kompatibler Dienst (Cloud)</b></a>: OpenAI oder ein anderer Dienst, der genauso
      funktioniert.
    </li>
  </ul>
  <div class="note cloud-note">
    <b>☁ Zum Datenschutz.</b> Mit einem Cloud-Modell werden Ihre Fragen und das, was der Assistent ansieht (Titel, Tags,
    Ordnernamen und der Text gelesener Dokumente), an diesen Dienst gesendet. Sobald ein Cloud-Modell verwendet wird, zeigt
    der Chat <span class="cloud">☁</span> und den Namen des Modells unter „Rupert fragen“. Vorschläge im Eingang und die
    Texterkennung verwenden nie einen Cloud-Dienst.
  </div>
</section>

<!-- MARK: Lokale KI -->
<section id="local-ai">
  <h3 class="sub-h">Lokale KI (auf diesem Computer)</h3>
  <p>
    Lokale KI führt ein Modell auf Ihrem eigenen Computer aus, sodass nichts ins Internet geht. Rupert funktioniert mit
    jeder App, die einen OpenAI-kompatiblen Server anbietet. Getestet ist er mit
    <a href="https://lmstudio.ai">LM Studio</a> und <a href="https://ollama.com">Ollama</a>; andere, etwa
    <code>llama-server</code> von llama.cpp oder Jan, sollten ebenfalls funktionieren. Lokale KI läuft am besten auf einem
    Mac mit Apple-Chip und viel Arbeitsspeicher oder auf einem PC mit einer aktuellen Grafikkarte.
  </p>
  {#if mac}
    <p>
      <b>Mit Apple Intelligence</b> (ein Mac mit Apple-Chip und macOS 26 oder neuer): Es gibt nichts zu installieren.
      Schalten Sie Apple Intelligence unter <b>Systemeinstellungen ▸ Apple Intelligence &amp; Siri</b> ein und wählen
      Sie in Rupert unter <b>Einstellungen ▸ Lokale KI ▸ Server</b> die Option <b>Apple Intelligence</b> (auf einem solchen Mac beginnt Rupert damit). Es antwortet in
      Sekunden, und nichts verlässt den Mac. Es ist allerdings ein kleines Modell: Ein größeres in LM Studio oder Ollama
      legt besser ab und antwortet besser.
    </p>
  {/if}
  <p><b>Mit LM Studio:</b></p>
  <ol>
    <li>Installieren Sie LM Studio von <a href="https://lmstudio.ai">lmstudio.ai</a> und öffnen Sie es.</li>
    <li>
      Laden Sie über die Suche in LM Studio ein Modell. Wählen Sie für den Assistenten eines, das <b>Werkzeuge</b>
      unterstützt (LM Studio kennzeichnet diese), zum Beispiel ein aktuelles Qwen-Modell. Größere Modelle antworten
      besser, sind aber langsamer.
    </li>
    <li>
      Starten Sie den lokalen Server: Schalten Sie ihn im Bereich <b>Developer</b> von LM Studio ein. Laden Sie dort
      auch Ihr Modell.
    </li>
  </ol>
  <p><b>Mit Ollama:</b></p>
  <ol>
    <li>
      Installieren Sie Ollama von <a href="https://ollama.com">ollama.com</a> und öffnen Sie es. Es läuft im Hintergrund.
    </li>
    <li>
      Laden Sie ein Modell, das <b>Werkzeuge</b> unterstützt (die Modellbibliothek von Ollama kennzeichnet diese), zum
      Beispiel in einem Terminal: <code>ollama pull qwen3:4b</code>.
    </li>
  </ol>
  <p><b>Dann in Rupert:</b></p>
  <ol>
    <li>
      Öffnen Sie <b>Einstellungen ▸ Lokale KI</b>. Wählen Sie unter <b>Server</b> LM Studio oder Ollama; damit wird die
      <b>Adresse</b> ausgefüllt (<code>http://localhost:1234</code> oder <code>http://localhost:11434</code>). Für einen
      anderen Server geben Sie seine Adresse ein. Dort sollte <span class="ok">Verbunden</span> stehen.
    </li>
    <li>
      Wählen Sie unter <b>Modell</b> Ihr Modell. „Automatisch“ nimmt das erste Modell, das der Server auflistet: Bei LM
      Studio ist das das geladene Modell, Ollama listet dagegen alle heruntergeladenen Modelle auf. Wählen Sie dort also
      eines aus.
    </li>
    <li>
      Wählen Sie unter <b>Einstellungen ▸ Assistent</b> die Option <b>Lokale KI</b>. Der Assistent verwendet denselben
      Server und dasselbe Modell wie die Vorschläge im Eingang. Änderungen in den Einstellungen gelten sofort; klicken Sie
      auf <b>Fertig</b>, wenn Sie fertig sind.
    </li>
  </ol>
  <p class="tip">
    Lokale Modelle brauchen Zeit: Eine Frage kann ein bis zwei Minuten dauern, meist zum Nachdenken. Sie können Rupert
    währenddessen weiter verwenden und die Antwort jederzeit abbrechen.
  </p>
  <p class="tip">
    Wenn Antworten abbrechen oder der Assistent den Überblick über Gelesenes verliert, geben Sie dem Modell mehr Platz
    (seine Kontextlänge): in den Einstellungen von Ollama oder beim Laden des Modells in LM Studio.
  </p>
  <p class="tip">
    Der Server kann auch auf einem anderen Computer bei Ihnen zu Hause laufen: Lassen Sie ihn im lokalen Netzwerk
    bereitstellen (die entsprechende Option in LM Studio oder „Expose Ollama to the network“ in Ollama) und geben Sie die
    Adresse dieses Computers ein, zum Beispiel <code>http://192.168.1.20:11434</code>. Tun Sie das nur in einem Netzwerk,
    dem Sie vertrauen; diese Server haben kein Passwort. Die Einstellungen zeigen, wohin der Text von Dokumenten geht. Eine
    Adresse außerhalb Ihres Heimnetzwerks gilt als Cloud-Dienst: „Rupert fragen“ zeigt <span class="cloud">☁</span>, und
    Vorschläge im Eingang verwenden sie nicht.
  </p>
</section>

<!-- MARK: Claude -->
<section id="claude">
  <h3 class="sub-h">Claude</h3>
  <p>
    Claude von Anthropic antwortet schnell und gut. Es ist ein kostenpflichtiger Cloud-Dienst, abgerechnet nach Nutzung
    über ein Entwicklerkonto bei Anthropic (die Claude Console). Dieses Konto ist von einem claude.ai-Abo getrennt:
    Anthropic erlaubt anderen Apps nicht, das Kontingent eines Abos zu nutzen, daher kann Rupert nicht direkt mit Ihrem
    Claude-Abo laufen.
  </p>
  <div class="note" id="claude-credits">
    <b>Haben Sie ein Max-, Ultra- oder Team-Abo?</b> Es enthält monatliche Guthaben für die Claude Console (100 USD im
    Monat mit Max, 200 USD mit Ultra, bis zu 500 USD gemeinsam mit Team), die Rupert verbrauchen kann:
    <ol>
      <li>
        Öffnen Sie auf <a href="https://claude.ai">claude.ai</a> <b>Settings ▸ Billing</b> (Team:
        <b>Organization settings ▸ Billing</b>) und verknüpfen Sie unter <b>API credits</b> eine Organisation der Claude
        Console. Sie können dort eine anlegen. Wählen Sie sorgfältig: Die Verknüpfung lässt sich später nur mit Hilfe des
        Anthropic-Supports ändern.
      </li>
      <li>Melden Sie sich unten mit dieser Organisation bei Claude an (Option 1 oder 2).</li>
    </ol>
    Die Guthaben werden zuerst verbraucht, verfallen am Monatsende und werden nicht übertragen. Sind sie aufgebraucht,
    werden Anfragen bis zum nächsten Monat abgelehnt (sofern Sie nicht zusätzlich Guthaben gekauft haben); Ihrem Abo wird
    nie etwas berechnet. Free- und Pro-Abos enthalten sie nicht. Neue Abonnenten können sie nach 7 Tagen anfordern.
  </div>
  <p>Wählen Sie unter <b>Einstellungen ▸ Assistent</b> <b>Claude (Anthropic, Cloud)</b>. Wählen Sie dann die Anmeldung.</p>

  <h4>Option 1: API-Schlüssel</h4>
  <ol>
    <li>
      Melden Sie sich auf <a href="https://platform.claude.com">platform.claude.com</a> an oder legen Sie ein Konto an und
      laden Sie unter Billing Guthaben auf.
    </li>
    <li>
      Erstellen Sie einen Schlüssel unter
      <a href="https://platform.claude.com/settings/keys">platform.claude.com/settings/keys</a> und kopieren Sie ihn.
    </li>
    <li>
      Wählen Sie in Rupert unter Anmeldung <b>API-Schlüssel</b>, fügen Sie den Schlüssel ein und klicken Sie auf
      <b>Schlüssel speichern</b>.
    </li>
  </ol>
  <p>
    Der Schlüssel wird {keychain} gespeichert, nie in Ruperts Einstellungsdatei. <b>Entfernen</b> löscht ihn dort. Sie
    können den Schlüssel jederzeit in der Claude Console widerrufen.
  </p>

  <h4>Option 2: Ihr Anthropic-Konto, ohne Schlüssel</h4>
  <p>
    Rupert kann Ihr Anthropic-Konto über Anthropics Befehlszeilenwerkzeug <code>ant</code> nutzen, sodass Sie gar keinen
    Schlüssel verwalten.
  </p>
  <ol>
    <li>
      Installieren Sie <code>ant</code>:
      {#if mac}
        Führen Sie im Terminal <code>brew install anthropics/tap/ant</code> aus (dafür ist
        <a href="https://brew.sh">Homebrew</a> nötig).
      {:else if windows}
        Laden Sie es von <a href="https://github.com/anthropics/anthropic-cli/releases">seiner Release-Seite</a> und legen
        Sie <code>ant.exe</code> in einen Ordner in Ihrem PATH.
      {:else}
        Folgen Sie den Schritten im
        <a href="https://platform.claude.com/docs/en/cli-sdks-libraries/cli/quickstart">Schnellstart zur Anthropic-CLI</a>.
      {/if}
    </li>
    <li>
      Wählen Sie in Rupert unter Anmeldung <b>Anthropic-Konto, über den Befehl <code>ant</code></b> und klicken Sie dann
      auf <b>Anmelden …</b>. Ihr Browser öffnet sich; melden Sie sich an und bestätigen Sie. Die Kontozeile zeigt dann
      „Angemeldet“.
    </li>
  </ol>
  <p>
    Die Nutzung wird der Console-Organisation berechnet, die Sie bei der Anmeldung gewählt haben. Die Anmeldung hält
    einige Wochen; läuft sie ab, meldet der Assistent das, und <b>Erneut anmelden …</b> erneuert sie.
  </p>

  <h4>Welches Claude-Modell</h4>
  <p>
    Lassen Sie <b>Claude-Modell</b> leer, um <code>claude-opus-5-5</code> zu verwenden, das leistungsfähigste. Für
    schnellere, günstigere Antworten tragen Sie <code>claude-sonnet-5-5</code> oder <code>claude-haiku-5-5</code> ein.
  </p>
</section>

<!-- MARK: ChatGPT-Abo -->
<section id="chatgpt-plan">
  <h3 class="sub-h">ChatGPT mit Ihrem Abo</h3>
  <p>
    Wenn Sie für ChatGPT bezahlen, kann Rupert Ihr Abo statt eines API-Schlüssels nutzen: Sie melden sich mit Ihrem
    ChatGPT-Konto an, und Ruperts Fragen zählen zu den Limits Ihres Abos. OpenAI nennt das „Sign in with ChatGPT“. Es ist
    eine Vorschau, daher kann OpenAI noch ändern, wie es funktioniert und welche Abos es umfasst.
  </p>
  <ol>
    <li>Wählen Sie unter <b>Einstellungen ▸ Assistent</b> <b>ChatGPT mit Ihrem Abo (Cloud)</b>.</li>
    <li>
      Klicken Sie auf <b>Mit ChatGPT anmelden …</b>. Ihr Browser öffnet die Anmeldeseite von OpenAI; melden Sie sich an
      und erlauben Sie Rupert, Ihr ChatGPT-Abo zu nutzen. Die Seite sagt dann, dass Sie sie schließen können, und die
      Einstellungen zeigen Ihr Konto.
    </li>
    <li>Wählen Sie ein <b>Modell</b>: Die Liste zeigt, was Ihr Abo anderen Apps anbietet.</li>
  </ol>
  <p>
    Rupert speichert die Anmeldung {keychain}. Es sieht Ihre ChatGPT-Unterhaltungen nicht, und nichts, was es sendet,
    wird bei OpenAI für später gespeichert. In den ChatGPT-Einstellungen sehen Sie Rupert unter den Apps, die Ihr Abo
    nutzen, können begrenzen, wie viel es pro Woche verbrauchen darf, oder es entfernen. <b>Abmelden</b> in Rupert
    vergisst die Anmeldung auf diesem Computer.
  </p>
  <p class="tip">
    Ist Ruperts Anteil an Ihrem Abo aufgebraucht, meldet der Assistent das; er funktioniert wieder, sobald Ihr Limit
    zurückgesetzt wird. Über Ihr Abo hinaus wird nichts berechnet.
  </p>
</section>

<!-- MARK: OpenAI-kompatibel -->
<section id="openai">
  <h3 class="sub-h">OpenAI-kompatible Dienste</h3>
  <p>
    Viele KI-Dienste nehmen Anfragen so entgegen wie OpenAI: OpenAI selbst und andere wie OpenRouter, Groq oder Mistral.
    Wählen Sie unter <b>Einstellungen ▸ Assistent</b> <b>OpenAI-kompatibler Dienst (Cloud)</b> und füllen Sie aus:
  </p>
  <dl>
    <dt>Dienst</dt>
    <dd>
      Die API-Adresse des Dienstes. Für OpenAI leer lassen (<code>https://api.openai.com/v1</code>). Andere
      veröffentlichen ihre eigene, zum Beispiel <code>https://openrouter.ai/api/v1</code>,
      <code>https://api.groq.com/openai/v1</code> oder <code>https://api.mistral.ai/v1</code>.
    </dd>
    <dt>Modell</dt>
    <dd>
      Der Name des Modells genau so, wie der Dienst ihn nennt. Wählen Sie eines, das Werkzeuge unterstützt (auch „function
      calling“ genannt).
    </dd>
    <dt>API-Schlüssel</dt>
    <dd>
      Erstellen Sie einen auf der Website des Dienstes (für OpenAI:
      <a href="https://platform.openai.com/api-keys">platform.openai.com/api-keys</a>), fügen Sie ihn ein und klicken Sie
      auf <b>Schlüssel speichern</b>. Er wird {keychain} gespeichert.
    </dd>
  </dl>
  <p>Öffnen Sie den Chat: Seine Kopfzeile zeigt das Modell mit <span class="cloud">☁</span>.</p>
</section>

<!-- MARK: Probleme -->
<section id="ai-trouble">
  <h3 class="sub-h">Wenn der Assistent nicht funktioniert</h3>
  <table>
    <thead><tr><th>Meldung oder Anzeichen</th><th>Was zu tun ist</th></tr></thead>
    <tbody>
      <tr>
        <td>„Die lokale KI läuft nicht oder hat kein Modell.“</td>
        <td>
          Öffnen Sie LM Studio oder Ollama, starten Sie den Server und sorgen Sie dafür, dass er ein Modell hat. Unter
          Einstellungen ▸ Lokale KI sollte Verbunden stehen.
        </td>
      </tr>
      <tr>
        <td>„Dem Modell ging vor der Antwort der Platz aus …“</td>
        <td>
          Ein Modell, das nachdenkt, hat seinen Platz mit Nachdenken verbraucht. Wählen Sie ein Modell, das nicht oder
          weniger nachdenkt.
        </td>
      </tr>
      <tr>
        <td>„Fügen Sie … einen API-Schlüssel von Anthropic hinzu“ oder „… einen API-Schlüssel hinzu“</td>
        <td>Fügen Sie unter Einstellungen ▸ Assistent einen Schlüssel ein und klicken Sie auf Schlüssel speichern.</td>
      </tr>
      <tr>
        <td>„Der Befehl ant ist nicht installiert.“</td>
        <td>
          Installieren Sie ihn (siehe <a href="#claude">Claude</a>) und öffnen Sie die Einstellungen erneut. Rupert sucht
          ihn in Ihrem PATH und in den üblichen Installationsordnern.
        </td>
      </tr>
      <tr>
        <td>„Nicht bei Anthropic angemeldet“</td>
        <td>Klicken Sie unter Einstellungen ▸ Assistent auf Anmelden ….</td>
      </tr>
      <tr>
        <td>„Das Limit Ihres ChatGPT-Abos für Rupert ist vorerst aufgebraucht“</td>
        <td>Warten Sie, bis das Limit zurückgesetzt wird, oder erhöhen Sie Ruperts Limit in den ChatGPT-Einstellungen.</td>
      </tr>
      <tr>
        <td>„Dieses ChatGPT-Konto oder -Abo kann nicht von anderen Apps genutzt werden“</td>
        <td>Ihr Abo oder Arbeitsbereich erlaubt es nicht. Wählen Sie unter Einstellungen ▸ Assistent ein anderes Modell.</td>
      </tr>
      <tr>
        <td>„Die ChatGPT-Anmeldung ist abgelaufen“</td>
        <td>Klicken Sie unter Einstellungen ▸ Assistent auf Erneut anmelden ….</td>
      </tr>
      <tr>
        <td>„Nicht angemeldet oder kein Zugriff“</td>
        <td>
          Der Schlüssel wurde widerrufen oder falsch eingegeben, oder die Anmeldung ist abgelaufen. Speichern Sie einen neuen
          Schlüssel oder melden Sie sich erneut an.
        </td>
      </tr>
      <tr>
        <td>Eine Meldung zu Ihrem Guthaben</td>
        <td>
          Laden Sie auf der Website des Dienstes Guthaben auf. Prüfen Sie bei einem Claude-Abo Max, Ultra oder Team, ob
          seine monatlichen Guthaben mit der Organisation verknüpft sind, mit der Sie sich angemeldet haben (siehe
          <a href="#claude-credits">Claude</a>).
        </td>
      </tr>
      <tr>
        <td>„Zu viele Anfragen; versuchen Sie es gleich noch einmal“</td>
        <td>Der Dienst ist ausgelastet oder Sie haben sein Limit erreicht. Warten Sie eine Minute und fragen Sie erneut.</td>
      </tr>
      <tr>
        <td>Antworten ohne Nachschlagen, oder „Das konnte ich nicht … erledigen“</td>
        <td>
          Das Modell kommt vielleicht nicht gut mit Werkzeugen zurecht. Versuchen Sie ein größeres Modell oder eines, das für
          Werkzeuge gekennzeichnet ist.
        </td>
      </tr>
      <tr>
        <td>Sehr langsame Antworten</td>
        <td>Bei großen lokalen Modellen normal. Wählen Sie unter Einstellungen ▸ Lokale KI ein kleineres Modell oder ein Cloud-Modell.</td>
      </tr>
    </tbody>
  </table>
</section>

<!-- MARK: iPhone -->
<section id="iphone">
  <h2>Die iPhone-App</h2>
  <p>Rupert auf dem iPhone zeigt dieselbe Bibliothek, damit Sie auch unterwegs etwas nachsehen können.</p>
  <ul>
    <li>
      <b>Fügen Sie Ordner</b> aus iCloud Drive oder „Auf meinem iPhone“ mit der Auswahl von Dateien hinzu: dieselben Ordner,
      die Rupert auf dem Computer verwendet. Für <b>OneDrive</b> melden Sie sich stattdessen in der App mit Ihrem
      Microsoft-Konto an (die Auswahl von Dateien kann OneDrive-Ordner nicht mit anderen Apps teilen). <b>Google Drive</b>
      funktioniert genauso (als Vorschau): Auch die Google Drive-App teilt ihre Ordner nicht mit anderen Apps, daher melden
      Sie sich unter <b>Einstellungen ▸ Google Drive</b> mit Ihrem Google-Konto an. Google hat Rupert nicht geprüft, daher
      warnt die Anmeldeseite, dass die App nicht überprüft ist; tippen Sie auf <b>Erweitert</b> und dann auf
      <b>Weiter zu Rupert</b>.
    </li>
    <li>
      <b>Suchen und stöbern</b> Sie in Titeln, Tags und Text. Der Text stammt aus dem, was Rupert auf Ihrem Computer gelesen
      hat; lassen Sie den ersten Durchgang dort also zu Ende laufen.
    </li>
    <li>
      <b>Die Suche nach Bedeutung</b> (unter <b>Einstellungen ▸ Suche nach Bedeutung</b> oder über das Angebot unter
      den Suchergebnissen) findet Dokumente, die dasselbe mit anderen Worten oder in einer anderen Sprache sagen, unter
      den Wort-Treffern als <b>Verwandt</b>, wie auf dem Computer. Das iPhone lädt das Modell einmal (etwa 210 MB; über
      Mobilfunk fragt es vorher oder wartet auf WLAN) und führt es auf dem iPhone aus. Es geht Ihre Dokumente nicht
      selbst durch, sondern nutzt, was Rupert auf Ihrem Computer vorbereitet hat; schalten Sie sie also auch dort ein.
      Die Einstellungen zeigen, wie viele Dokumente bereit sind.
    </li>
    <li>
      <b>„Demnächst fällig“ und gespeicherte Suchen</b> finden Sie im Tab „Bibliothek“: „Demnächst fällig“ unter dem
      Eingang listet jedes Dokument mit Fälligkeitsdatum, das nicht erledigt ist, das nächste zuerst, und Ihre
      <b>Gespeicherten Suchen</b> (unter den Favoriten) öffnen sich mit allen Filtern. Beides lässt sich nur ansehen:
      Dokumente als erledigt markieren und Suchen speichern Sie mit Rupert auf dem Computer.
    </li>
    <li><b>Öffnen</b> Sie ein Dokument, um es zu laden und anzusehen, und teilen oder drucken Sie es dann.</li>
    <li>
      <b>Geschützte PDFs</b>, mit einem Schloss markiert, öffnen Sie mit ihrem Passwort: bei Dokumenten, die Sie
      <a href="#encrypting">verschlüsselt</a> haben, mit den sechs Wörtern Ihres Bibliothekspassworts. Rupert bewahrt die
      Passwörter im Schlüsselbund des iPhones auf und probiert sie auch bei anderen geschützten PDFs; unter
      <b>Einstellungen ▸ Geschützte PDFs</b> lassen sie sich löschen (am besten, bevor Sie die App entfernen, denn das
      iPhone behält den Schlüsselbund einer App). Das iPhone findet diese Dokumente nur über den Dateinamen und zeigt sie
      ohne Teilen und Drucken. Dokumente mit Ihrem Bibliothekspasswort senden Sie vom Computer aus.
    </li>
    <li>
      <b>Teilen</b> Sie ein Dokument (neben „Öffnen“), um es mit Mail, Nachrichten, AirDrop oder einer anderen App zu
      senden. Wie am Computer geht ein PDF als Kopie ohne Ihre Notizen, außer Einstellungen ▸ Teilen schließt sie ein.
    </li>
    <li>
      <b>Ansichten</b>: Oben in einem Ordner wechseln Sie zwischen Liste, großen Symbolen und Galerie (ein Dokument
      groß, die anderen in einem Streifen darunter; wischen Sie, um sie durchzugehen). Rupert merkt sich die Ansicht für
      jeden Ordner. Die Bilder kommen von OneDrive oder Google Drive, die sie erstellen, ohne das Dokument zu laden; in
      Ordnern aus Dateien erstellt sie das iPhone für Dokumente, die darauf liegen. Nur online verfügbare Dokumente
      zeigen dort ihr Symbol.
    </li>
    <li>
      <b>Scannen</b> Sie mit der Kamera. Farbe, Graustufen oder Schwarzweiß und die Auflösung wählen Sie im Bereich
      Scannen. Scans werden im Eingangsordner Ihrer Wahl gespeichert, der der Eingang des Computers sein sollte, damit
      Rupert dort sie erkennen und ablegen kann. Der <b>Eingang</b> steht immer oben in der Bibliothek, damit Sie Ihre
      Scans sehen, bis sie abgelegt sind, auch wenn der Eingangsordner keiner Ihrer Bibliotheksordner ist.
    </li>
    <li>
      <b>Senden Sie Dokumente an den Eingang</b> aus anderen Apps: Tippen Sie in Mail, Dateien, Fotos oder Safari auf
      Teilen und wählen Sie <b>Rupert</b>. Das Dokument wird sofort unter seinem eigenen Namen im Eingang gespeichert,
      ohne dass Rupert sich öffnet. Klappt das gerade nicht (etwa ohne Verbindung), sendet Rupert es, sobald Sie die App
      das nächste Mal öffnen. Rupert nimmt nur Dokumente an: PDFs, Bilder, Office-Dateien, Text und E-Mails. Steht Rupert
      nicht in der Reihe der Apps, finden Sie es unter <b>Mehr</b>.
    </li>
    <li><b>Markieren Sie Ordner mit dem Stern</b>, um sie auf allen Geräten zu den Favoriten hinzuzufügen.</li>
    <li>
      <b>Rupert fragen</b> im Bereich <b>Fragen</b>, auf einem iPhone mit Apple Intelligence (iOS 26 oder neuer, mit
      eingeschaltetem Apple Intelligence in den iOS-Einstellungen). Es läuft auf dem iPhone, und nichts verlässt es. Es
      sucht und liest wie auf dem Computer; die gefundenen Dokumente, Ordner und Ergebnisse erscheinen als Tasten unter
      seiner Antwort. Auf anderen
      iPhones gibt es diesen Bereich nicht.
    </li>
    <li>
      <b>Sprache</b>: Die App verwendet die Sprache des iPhone oder die unter <b>Einstellungen ▸ Sprache</b> gewählte
      (oder in den iOS-Einstellungen für Rupert).
    </li>
  </ul>
  <p>
    Version und Build-Nummer stehen unten in ihren <b>Einstellungen</b> unter <b>Über</b>, zusammen mit einem Link
    zur Datenschutzerklärung.
  </p>
  <p>
    Die iPhone-App ändert Ihre Dokumente nicht: Nur Rupert auf dem Computer bearbeitet Angaben und legt Scans ab.
  </p>
</section>

<!-- MARK: Android -->
<section id="android">
  <h2>Die Android-App</h2>
  <p>Rupert für Android (in Arbeit) zeigt dieselbe Bibliothek auf einem Android-Telefon, wie die iPhone-App.</p>
  <ul>
    <li>
      <b>Fügen Sie Ordner</b> aus <b>Google Drive</b> oder <b>OneDrive</b> hinzu: Melden Sie sich in den
      <b>Einstellungen</b> an und fügen Sie dann dieselben Ordner hinzu, die Rupert auf Ihrem Computer verwendet. iCloud
      Drive gibt es unter Android nicht, und Ordner auf dem Telefon selbst werden noch nicht unterstützt.
    </li>
    <li>
      <b>Suchen, stöbern und öffnen</b> Sie Dokumente. Ein geöffnetes Dokument wird geladen und in einer anderen App
      angezeigt, etwa in Ihrem PDF-Betrachter.
    </li>
    <li>
      <b><a href="#protected">Geschützte PDFs</a></b>, mit einem Schloss markiert, öffnen sich in Rupert selbst mit ihrem
      Passwort: bei Dokumenten, die Sie <a href="#encrypting">verschlüsselt</a> haben, die sechs Wörter Ihres
      Bibliothekspassworts. Rupert bewahrt die Passwörter auf dem Telefon auf, verschlüsselt mit einem Schlüssel, der es nie
      verlässt, probiert sie auch bei anderen geschützten PDFs, und <b>Einstellungen ▸ Geschützte PDFs</b> vergisst sie.
      Dafür ist Android 15 nötig, oder Android 12 bis 14 mit aktuellen Systemupdates; auf anderen Telefonen fragt der
      PDF-Betrachter selbst nach dem Passwort (geben Sie die sechs Wörter so ein, wie das Wiederherstellungsblatt sie für
      andere PDF-Programme zeigt). Dokumente mit Ihrem Bibliothekspasswort werden vom Computer aus gesendet.
    </li>
    <li><b>„Demnächst fällig“ und gespeicherte Suchen</b> finden Sie im Tab „Bibliothek“, wie auf dem iPhone.</li>
    <li>
      <b>Suche nach Bedeutung</b> in den Einstellungen, wie auf dem iPhone; sie nutzt, was Rupert auf Ihrem Computer
      vorbereitet hat. Nicht auf älteren 32-Bit-Telefonen.
    </li>
    <li>
      <b>Ansichten</b>: Liste, große Symbole oder Galerie, wie auf dem iPhone, mit Bildern aus Google Drive oder OneDrive.
    </li>
    <li>
      <b>Teilen</b> Sie ein Dokument (neben „Öffnen“), um es mit Gmail, Nachrichten oder einer anderen App zu senden; ein
      PDF geht ohne Ihre Notizen, außer Einstellungen ▸ Teilen schließt sie ein.
    </li>
    <li>
      <b>Scannen</b> Sie mit dem Dokumentscanner von Google: Wählen Sie im Bereich Scannen den Eingangsordner in Google
      Drive oder OneDrive. Die Seiten werden dort als ein PDF gespeichert.
    </li>
    <li>
      <b>Senden Sie Dokumente an den Eingang</b> aus anderen Apps: Tippen Sie auf Teilen und wählen Sie <b>Rupert</b>.
      Rupert öffnet sich und sendet das Dokument unter seinem eigenen Namen an den Eingang in Google Drive oder OneDrive.
    </li>
    <li>
      <b>Markieren Sie Ordner mit dem Stern</b> und wählen Sie die <b>Sprache</b> in den Einstellungen, wie auf dem iPhone.
    </li>
    <li>
      Die Zurück-Geste schließt, was geöffnet ist, und geht dann einen Ordner nach oben. „Rupert fragen“ gibt es unter
      Android noch nicht.
    </li>
  </ul>
  <p>Die Android-App ändert Ihre Dokumente nicht: Nur Rupert auf dem Computer bearbeitet Angaben und legt Scans ab.</p>
</section>

<!-- MARK: Speicherorte -->
<section id="storage">
  <h2>Wo Rupert was speichert</h2>
  <ul>
    <li>
      <b>Ihre Dokumente</b> bleiben in Ihren Ordnern. Rupert benennt eine Datei nur um oder bewegt sie, wenn Sie es
      möchten: wenn Sie sie aus dem Eingang ablegen oder in einen anderen Ordner bewegen.
    </li>
    <li>
      <b>Titel, Tags, Daten, Notizen und Favoriten</b> werden in PDFs gespeichert oder in einem versteckten Ordner
      <code>.rupert</code> neben Dateien, die sie nicht aufnehmen können. Sie wandern mit den Dateien auf Ihre anderen
      Computer.
    </li>
    <li>
      <b>Der Suchindex</b> ist ein Zwischenspeicher auf diesem Computer. Rupert baut ihn bei Bedarf aus Ihren Dateien neu
      auf, daher geht nichts verloren, wenn er gelöscht wird.
    </li>
    <li>
      <b>Der gemeinsame Katalog</b>: In Ordnern in iCloud Drive, OneDrive und Google Drive enthält ein versteckter Ordner
      <code>.rupert/catalog</code> den Text, den Rupert gelesen hat, damit Ihre anderen Geräte Dokumente durchsuchen können,
      die nur online verfügbar sind.
    </li>
    <li>
      <b>API-Schlüssel</b> und die Passwörter <a href="#protected">geschützter PDFs</a> werden {keychain} gespeichert.
    </li>
    <li>
      <b>Die Sprache</b> ändert nichts auf dem Laufwerk: Ordner und Dateien, die Rupert anlegt (wie <code>.rupert</code>),
      heißen in jeder Sprache gleich, weil Geräte mit unterschiedlichen Sprachen sie gemeinsam nutzen.
    </li>
  </ul>
</section>

<!-- MARK: Tastenkürzel -->
<section id="keys">
  <h2>Tastenkürzel</h2>
  <table class="keys">
    <tbody>
      <tr><td><kbd>{cmd}K</kbd></td><td>Schnell öffnen: zu einem Ordner, Dokument, Tag oder Befehl</td></tr>
      <tr><td><kbd>{cmd}F</kbd></td><td>Suchen; in der Seitenansicht im Dokument suchen ({cmd}G: nächster Treffer)</td></tr>
      <tr><td><kbd>Leertaste</kbd></td><td>Das ausgewählte Dokument in der Seitenansicht zeigen, auch im Eingang; dort wechseln <kbd>↑</kbd> <kbd>↓</kbd> zum vorherigen oder nächsten</td></tr>
      <tr><td><kbd>{deleteKey}</kbd></td><td>Das Ausgewählte in den Papierkorb legen</td></tr>
      <tr><td><kbd>{cmd}A</kbd></td><td>Alles im Ordner oder in den Suchergebnissen auswählen</td></tr>
      <tr><td><kbd>←</kbd> <kbd>→</kbd></td><td>Große Symbole und Galerie: vorheriges oder nächstes Dokument</td></tr>
      <tr><td><kbd>↑</kbd> <kbd>↓</kbd></td><td>Galerie: vorherige oder nächste Seite. Liste und Suchergebnisse: vorheriges oder nächstes Dokument (mit Umschalt auch auswählen)</td></tr>
      <tr><td><kbd>Esc</kbd></td><td>Suche löschen; im Chat die Antwort stoppen oder den Bereich schließen</td></tr>
      <tr><td><kbd>{cmd}J</kbd></td><td>Rupert fragen öffnen oder schließen</td></tr>
      <tr><td><kbd>Return</kbd></td><td>Im Chat: senden (<kbd>Umschalt+Return</kbd> beginnt eine neue Zeile)</td></tr>
      <tr><td><kbd>{cmd}{mac ? "↩" : "Enter"}</kbd></td><td>Im Eingang: das Dokument ablegen</td></tr>
      {#if mac}<tr><td><kbd>⌘,</kbd></td><td>Einstellungen</td></tr>{/if}
      <tr><td><kbd>F1</kbd>{#if mac} oder <kbd>⇧⌘/</kbd>{/if}</td><td>Diese Hilfe</td></tr>
    </tbody>
  </table>
</section>
<!-- MARK: Über -->
<section id="about">
  <h2>Über Rupert</h2>
  <p>
    Rupert{version ? ` ${version}` : ""}, der Bibliothekar für Ihre gescannten Dokumente. Frei und quelloffen unter der
    <a href="{REPO}/blob/main/LICENSE">MIT-Lizenz</a>, © 2026 Micki Braun.
  </p>
  <ul>
    <li>
      <b>Sprache:</b> Rupert verwendet die Sprache Ihres Computers oder die unter <b>Einstellungen ▸ Allgemein</b> gewählte.
      Er spricht Englisch, rioplatensisches Spanisch und Deutsch.
    </li>
    <li>
      <b>Updates:</b> Rupert sucht einmal am Tag nach einer neuen Version (abschaltbar unter
      <b>Einstellungen ▸ Allgemein</b>). Gibt es eine, erscheint <b>Auf … aktualisieren</b> in der Statusleiste; ein Klick
      installiert sie, und Rupert startet neu.{#if mac}
        Oder wählen Sie <b>Rupert ▸ Nach Updates suchen …</b>.{/if}
    </li>
    <li>
      <b>Hilfe anfragen:</b> Nennen Sie die Version und Edition, die unten links im Fenster stehen (zum Beispiel „Rupert
      0.3.0 · GitHub“). <b>GitHub</b> heißt von GitHub installiert (aktualisiert sich selbst); <b>App Store</b> heißt die
      Edition aus dem Mac App Store (der App Store aktualisiert sie).
    </li>
    <li><a href={REPO}>Quellcode, Versionen und Problemmeldungen</a> auf GitHub</li>
    <li>
      <a href="{REPO}/blob/main/PRIVACY.md">Datenschutzerklärung</a> (auf Englisch): Rupert sammelt nichts über Sie;
      optionale Cloud-Funktionen sind dort mit genau dem aufgeführt, was sie senden.
    </li>
    <li>
      <a href="{REPO}/blob/main/THIRD_PARTY_NOTICES.md">Hinweise zu Drittanbietern</a> (auf Englisch): die
      Open-Source-Komponenten, aus denen Rupert gebaut ist, und ihre Lizenzen (auch der App beigelegt).
    </li>
  </ul>
</section>
