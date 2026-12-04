//! German messages (Germany, formal "Sie"): English → German. Words shared
//! with the screens' catalog (`src/lib/i18n/de.ts`): Ordner, Bibliothek,
//! Bibliotheksordner, Eingang, Tag, nur online, Begleitdatei, anmelden,
//! Einstellungen ▸ Assistent, Rupert fragen. The macOS menu uses macOS's
//! own German names (Ablage, Bearbeiten, Darstellung, Fenster).

pub(super) static MESSAGES: &[(&str, &str)] = &[
    // MARK: - Errors (error.rs)
    (
        "couldn't read or write settings: {0}",
        "Die Einstellungen konnten nicht gelesen oder gespeichert werden: {0}",
    ),
    (
        "file watching failed: {0}",
        "Die Überwachung der Dateien ist fehlgeschlagen: {0}",
    ),
    ("not a folder: {0}", "Kein Ordner: {0}"),
    (
        "this folder is already a source",
        "Dieser Ordner ist bereits in der Bibliothek",
    ),
    (
        "this folder overlaps the source \"{0}\"; sources can't be nested",
        "Dieser Ordner überschneidet sich mit „{0}“; Bibliotheksordner können nicht ineinander liegen",
    ),
    ("unknown source", "Unbekannter Bibliotheksordner"),
    ("invalid path: {0}", "Ungültiger Pfad: {0}"),
    ("search index: {0}", "Suchindex: {0}"),
    ("search by meaning: {0}", "Suche nach Bedeutung: {0}"),
    (
        "couldn't download the model: {0}",
        "Modell konnte nicht geladen werden: {0}",
    ),
    ("PDF problem: {0}", "Problem mit dem PDF: {0}"),
    ("stopped", "Gestoppt"),
    // MARK: - Sources (source.rs)
    ("this computer", "dieser Computer"),
    // MARK: - Documents and their details
    (
        "the PDF is encrypted, so details are kept in a sidecar file",
        "Das PDF ist verschlüsselt, daher werden die Angaben in einer Begleitdatei gespeichert",
    ),
    (
        "the PDF has signature permissions, so details are kept in a sidecar file",
        "Das PDF hat Signaturberechtigungen, daher werden die Angaben in einer Begleitdatei gespeichert",
    ),
    (
        "the PDF is digitally signed, so details are kept in a sidecar file",
        "Das PDF ist digital signiert, daher werden die Angaben in einer Begleitdatei gespeichert",
    ),
    (
        "the PDF is encrypted, so Rupert won't add a text layer to it",
        "Das PDF ist verschlüsselt, daher fügt Rupert keine Textebene hinzu",
    ),
    (
        "the PDF has signature permissions, so Rupert won't add a text layer to it",
        "Das PDF hat Signaturberechtigungen, daher fügt Rupert keine Textebene hinzu",
    ),
    (
        "the PDF is digitally signed, so Rupert won't add a text layer to it",
        "Das PDF ist digital signiert, daher fügt Rupert keine Textebene hinzu",
    ),
    (
        "the file changed while saving; please try again",
        "Die Datei hat sich beim Speichern geändert; bitte versuchen Sie es erneut",
    ),
    (
        "the file changed while recognizing its text; please try again",
        "Die Datei hat sich während der Texterkennung geändert; bitte versuchen Sie es erneut",
    ),
    (
        "Some details are kept beside the file until it's next saved in Rupert",
        "Einige Angaben liegen neben der Datei, bis sie das nächste Mal in Rupert gespeichert wird",
    ),
    (
        "couldn't read the PDF ({0}); details are kept in a sidecar",
        "Das PDF konnte nicht gelesen werden ({0}); die Angaben werden in einer Begleitdatei gespeichert",
    ),
    (
        "document date must be YYYY-MM-DD, got \"{0}\"",
        "Das Dokumentdatum muss JJJJ-MM-TT lauten, nicht „{0}“",
    ),
    (
        "due date must be YYYY-MM-DD, got \"{0}\"",
        "das Fälligkeitsdatum muss JJJJ-MM-TT sein, nicht „{0}“",
    ),
    ("\"{0}\" isn't an amount", "„{0}“ ist kein Betrag"),
    (
        "\"{0}\" isn't a currency code like EUR or USD",
        "„{0}“ ist kein Währungscode wie EUR oder USD",
    ),
    (
        "choose at least one tag",
        "Wählen Sie mindestens ein Tag aus",
    ),
    ("the new tag name is empty", "Der neue Name des Tags fehlt"),
    // MARK: - Moving and deleting
    ("the file name is empty", "Der Dateiname fehlt"),
    (
        "its details file couldn't be moved ({0}), so it was left where it was",
        "Die Begleitdatei konnte nicht bewegt werden ({0}), daher bleibt das Dokument, wo es war",
    ),
    (
        "its details file couldn't be moved ({0}), and moving the document back failed too ({1}): it is at {2}, its details file still in {3}",
        "Die Begleitdatei konnte nicht bewegt werden ({0}), und das Zurückbewegen des Dokuments ist ebenfalls fehlgeschlagen ({1}): Es liegt in {2}, seine Begleitdatei noch in {3}",
    ),
    (
        "copying the file failed",
        "Das Kopieren der Datei ist fehlgeschlagen",
    ),
    (
        "it's online-only, and moving it out of its cloud folder would download it. Download it first (open it once), then move it",
        "Es ist nur online verfügbar, und es aus seinem Cloud-Ordner zu bewegen, würde es herunterladen. Laden Sie es zuerst herunter (einmal öffnen) und bewegen Sie es dann",
    ),
    (
        "a source itself can't be moved",
        "Ein Bibliotheksordner selbst kann nicht bewegt werden",
    ),
    (
        "“{0}” can't be moved into itself",
        "„{0}“ kann nicht in sich selbst bewegt werden",
    ),
    (
        "it's a hidden or system file",
        "es ist eine versteckte Datei oder Systemdatei",
    ),
    (
        "it isn't a kind of document Rupert shows in this source. To add it, turn on \
             “Show all file types” for the source first",
        "es ist keine Dokumentart, die Rupert in dieser Quelle zeigt. Um sie hinzuzufügen, \
             schalten Sie zuerst „Alle Dateitypen zeigen“ für die Quelle ein",
    ),
    (
        "Can't move “{0}”: {1}.",
        "„{0}“ kann nicht bewegt werden: {1}.",
    ),
    (
        "“{0}” is a folder on another disk. Folders can be moved only within the same disk; move it in the Finder or File Explorer instead",
        "„{0}“ ist ein Ordner auf einem anderen Laufwerk. Ordner lassen sich nur innerhalb desselben Laufwerks bewegen; bewegen Sie ihn stattdessen im Finder oder Explorer",
    ),
    (
        "couldn't move it to the trash: {0}",
        "Konnte nicht in den Papierkorb gelegt werden: {0}",
    ),
    (
        "a source itself can't be moved to the trash",
        "Ein Bibliotheksordner selbst kann nicht in den Papierkorb gelegt werden",
    ),
    // MARK: - Folders
    (
        "Rupert can't open “{0}”: {1}",
        "Rupert kann „{0}“ nicht öffnen: {1}",
    ),
    (
        "folder bookmarks exist only on macOS",
        "Ordner-Lesezeichen gibt es nur unter macOS",
    ),
    (
        "couldn't remember access to the folder",
        "Der Zugriff auf den Ordner konnte nicht gespeichert werden",
    ),
    (
        "the folder's bookmark is damaged",
        "Das Lesezeichen des Ordners ist beschädigt",
    ),
    (
        "the folder can't be found",
        "Der Ordner wurde nicht gefunden",
    ),
    (
        "the folder's bookmark has no path",
        "Das Lesezeichen des Ordners hat keinen Pfad",
    ),
    // MARK: - Scanning and text recognition
    ("the scan has no pages", "Der Scan hat keine Seiten"),
    (
        "a scanned page is unreadable: {0}",
        "Eine gescannte Seite ist nicht lesbar: {0}",
    ),
    (
        "OCR failed: {0}",
        "Die Texterkennung ist fehlgeschlagen: {0}",
    ),
    ("tesseract failed", "Tesseract ist fehlgeschlagen"),
    (
        "no ScanSnap Home library in {0} ({1} is missing)",
        "Keine ScanSnap Home-Bibliothek in {0} ({1} fehlt)",
    ),
    (
        "this doesn't look like a ScanSnap Home library this version of Rupert can read ({0})",
        "Das scheint keine ScanSnap Home-Bibliothek zu sein, die diese Version von Rupert lesen kann ({0})",
    ),
    ("{0} is missing", "{0} fehlt"),
    // MARK: - Inbox
    (
        "Online-only: open it once to download it, then Rupert will read it.",
        "Nur online: Öffnen Sie es einmal, um es herunterzuladen; dann liest Rupert es.",
    ),
    (
        "Online-only, and it couldn't be downloaded: {0}",
        "Nur online, und es ließ sich nicht herunterladen: {0}",
    ),
    (
        "Online-only: downloading it…",
        "Nur online: wird heruntergeladen …",
    ),
    ("Downloading…", "Wird heruntergeladen …"),
    (
        "Text recognized on {0} of {1} pages ({2})",
        "Text auf {0} von {1} Seiten erkannt ({2})",
    ),
    (
        "The text couldn't be added to the PDF itself ({0}); Rupert keeps it beside the file, so it can still be searched.",
        "Der Text konnte nicht in das PDF selbst eingefügt werden ({0}); Rupert legt ihn neben die Datei, damit sie trotzdem durchsuchbar ist.",
    ),
    (
        "Text recognition worked, but the text couldn't be saved: {0}; {1}",
        "Die Texterkennung hat funktioniert, aber der Text konnte nicht gespeichert werden: {0}; {1}",
    ),
    (
        "Text recognition failed: {0}",
        "Die Texterkennung ist fehlgeschlagen: {0}",
    ),
    (
        "Couldn't save the recognized text: {0}",
        "Der erkannte Text konnte nicht gespeichert werden: {0}",
    ),
    ("Text recognized ({0})", "Text erkannt ({0})"),
    ("File name", "Dateiname"),
    ("Title", "Titel"),
    ("Date", "Datum"),
    ("Tags", "Tags"),
    ("From", "Von"),
    ("Amount", "Betrag"),
    ("Currency", "Währung"),
    ("Due date", "Fällig am"),
    ("Notes", "Notizen"),
    ("Original folder", "Ursprünglicher Ordner"),
    ("Original name", "Ursprünglicher Name"),
    (
        "There's already something called “{0}” there.",
        "Dort gibt es bereits etwas namens „{0}“.",
    ),
    ("Quick Open…", "Schnell öffnen …"),
    ("Import into Inbox…", "In den Eingang importieren …"),
    (
        "Import from iPhone or iPad",
        "Von iPhone oder iPad importieren",
    ),
    // MARK: - Camera scans (camera.rs)
    ("a page isn't a JPEG", "eine Seite ist kein JPEG"),
    (
        "unsupported JPEG with {0} color components",
        "nicht unterstütztes JPEG mit {0} Farbkomponenten",
    ),
    // MARK: - Print to Rupert (print_entry.rs)
    ("{0} documents", "{0} Dokumente"),
    (
        "“{0}” isn't where Rupert put it any more",
        "„{0}“ ist nicht mehr dort, wo Rupert es abgelegt hat",
    ),
    (
        "something else is called “{0}” there now",
        "dort heißt jetzt etwas anderes „{0}“",
    ),
    ("Save to Rupert", "In Rupert sichern"),
    ("Rupert inbox", "Rupert-Eingang"),
    (
        "Something with the entry's name is already there; rename or remove it first.",
        "Dort gibt es bereits etwas mit dem Namen des Eintrags; benennen Sie es um oder entfernen Sie es zuerst.",
    ),
    (
        "couldn't make the Print dialog's entry",
        "der Eintrag im Druckdialog konnte nicht erstellt werden",
    ),
    (
        "couldn't make the Send to entry",
        "der Eintrag in „Senden an“ konnte nicht erstellt werden",
    ),
    (
        "there's no such entry on Linux",
        "unter Linux gibt es diesen Eintrag nicht",
    ),
    (
        "Save the entry in the PDF Services folder (in your Library folder; make it if it isn't there). The Print dialog's PDF menu then offers it.",
        "Sichern Sie den Eintrag im Ordner „PDF Services“ (in Ihrem Ordner „Library“; legen Sie ihn an, falls er fehlt). Das PDF-Menü des Druckdialogs bietet ihn dann an.",
    ),
    // MARK: - Sending documents (share.rs)
    (
        "Rupert can't take the notes out of this PDF. To send it anyway, include notes in Settings ▸ Library.",
        "Rupert kann die Notizen nicht aus diesem PDF entfernen. Um es trotzdem zu senden, schließen Sie Notizen unter Einstellungen ▸ Bibliothek ein.",
    ),
    (
        "No mail app is set up to send it. Use Share… instead.",
        "Es ist keine Mail-App eingerichtet, um es zu senden. Verwenden Sie stattdessen „Teilen …“.",
    ),
    (
        "Sharing isn't available on Linux; use Email….",
        "Teilen ist unter Linux nicht verfügbar; verwenden Sie „Per E-Mail senden …“.",
    ),
    (
        "Rupert can't open your mail program: xdg-email isn't installed.",
        "Rupert kann Ihr E-Mail-Programm nicht öffnen: xdg-email ist nicht installiert.",
    ),
    // MARK: - Renaming documents (rename.rs)
    (
        "Local AI isn't set up: choose it in Settings ▸ Local AI.",
        "Lokale KI ist nicht eingerichtet: Wählen Sie sie unter Einstellungen ▸ Lokale KI.",
    ),
    (
        "No text to name it from.",
        "Kein Text, aus dem sich ein Name ableiten lässt.",
    ),
    (
        "The model didn't propose a name.",
        "Das Modell hat keinen Namen vorgeschlagen.",
    ),
    (
        "Couldn't rename “{0}”.",
        "„{0}“ konnte nicht umbenannt werden.",
    ),
    (
        "No text to suggest from.",
        "Kein Text für Vorschläge vorhanden.",
    ),
    (
        "nothing to import; review the import first",
        "Nichts zu importieren; prüfen Sie zuerst den Import",
    ),
    // MARK: - Local AI and Ask Rupert
    (
        "This iPhone can't run Apple Intelligence.",
        "Dieses iPhone kann Apple Intelligence nicht ausführen.",
    ),
    (
        "Apple Intelligence is turned off. Turn it on in Settings ▸ Apple Intelligence & Siri.",
        "Apple Intelligence ist ausgeschaltet. Schalten Sie es unter Einstellungen ▸ Apple Intelligence & Siri ein.",
    ),
    (
        "Apple Intelligence needs iOS 26 or later.",
        "Apple Intelligence erfordert iOS 26 oder neuer.",
    ),
    (
        "This Mac can't run Apple Intelligence.",
        "Dieser Mac kann Apple Intelligence nicht ausführen.",
    ),
    (
        "Apple Intelligence is turned off. Turn it on in System Settings ▸ Apple Intelligence & Siri.",
        "Apple Intelligence ist ausgeschaltet. Schalten Sie es unter Systemeinstellungen ▸ Apple Intelligence & Siri ein.",
    ),
    (
        "Apple Intelligence is still getting ready (downloading its model).",
        "Apple Intelligence wird noch vorbereitet (das Modell wird geladen).",
    ),
    (
        "Apple Intelligence needs macOS 26 or later.",
        "Apple Intelligence erfordert macOS 26 oder neuer.",
    ),
    (
        "Apple Intelligence isn't available here.",
        "Apple Intelligence ist hier nicht verfügbar.",
    ),
    (
        "Apple Intelligence couldn't answer: {0}",
        "Apple Intelligence konnte nicht antworten: {0}",
    ),
    (
        "The document is too long for Apple Intelligence.",
        "Das Dokument ist zu lang für Apple Intelligence.",
    ),
    (
        "Apple Intelligence declined to answer for this document.",
        "Apple Intelligence hat eine Antwort zu diesem Dokument abgelehnt.",
    ),
    (
        "Apple Intelligence doesn't support this document's language.",
        "Apple Intelligence unterstützt die Sprache dieses Dokuments nicht.",
    ),
    (
        "Apple Intelligence is busy. Try again in a moment.",
        "Apple Intelligence ist beschäftigt. Versuchen Sie es gleich noch einmal.",
    ),
    (
        "The Local AI server has no chat model",
        "Der Server für lokale KI hat kein Chat-Modell",
    ),
    (
        "The Local AI server answered oddly: {0}",
        "Der Server für lokale KI hat unerwartet geantwortet: {0}",
    ),
    (
        "The Local AI server isn't reachable ({0})",
        "Der Server für lokale KI ist nicht erreichbar ({0})",
    ),
    (
        "the model didn't answer with JSON",
        "Das Modell hat nicht mit JSON geantwortet",
    ),
    (
        "the model's answer didn't parse: {0}",
        "Die Antwort des Modells war nicht lesbar: {0}",
    ),
    ("assistant: {0}", "Assistent: {0}"),
    (
        "not signed in or no access ({0})",
        "Nicht angemeldet oder kein Zugriff ({0})",
    ),
    (
        "rate limited, try again shortly ({0})",
        "Zu viele Anfragen; versuchen Sie es gleich noch einmal ({0})",
    ),
    (
        "the request ended unexpectedly",
        "Die Anfrage wurde unerwartet beendet",
    ),
    (
        "The model declined to answer that.",
        "Das Modell hat diese Antwort abgelehnt.",
    ),
    (
        "\n\n(The answer was cut off.)",
        "\n\n(Die Antwort wurde abgeschnitten.)",
    ),
    (
        "the model sent no answer",
        "Das Modell hat keine Antwort gesendet",
    ),
    (
        "the answer stopped early ({0})",
        "Die Antwort endete vorzeitig ({0})",
    ),
    (
        "the ChatGPT sign-in has expired; sign in again in Settings ▸ Assistant",
        "Die ChatGPT-Anmeldung ist abgelaufen; melden Sie sich unter Einstellungen ▸ Assistent erneut an",
    ),
    ("Searching documents", "Dokumente werden durchsucht"),
    ("Searching for “{0}”", "Suche nach „{0}“"),
    ("Looking up tags {0}", "Tags {0} werden nachgeschlagen"),
    (
        "Searching for “{0}” tagged {1}",
        "Suche nach „{0}“ mit dem Tag {1}",
    ),
    ("Looking at tags", "Tags werden angesehen"),
    (
        "It's online-only: download it first.",
        "Es ist nur online verfügbar: Laden Sie es zuerst herunter.",
    ),
    (
        "Text recognition isn't available on this computer.",
        "Texterkennung ist auf diesem Computer nicht verfügbar.",
    ),
    ("Adding up amounts", "Beträge werden addiert"),
    (
        "Looking at who documents are from",
        "Absender der Dokumente werden angesehen",
    ),
    ("Looking at the library", "Die Bibliothek wird angesehen"),
    ("Opening {0}", "{0} wird geöffnet"),
    ("Reading {0}", "{0} wird gelesen"),
    ("Showing folder {0}", "Ordner {0} wird angezeigt"),
    ("Showing {0}", "{0} wird angezeigt"),
    ("Showing results", "Ergebnisse werden angezeigt"),
    (
        "This provider needs no key.",
        "Dieser Anbieter braucht keinen Schlüssel.",
    ),
    (
        "The ant command isn't installed (see Settings ▸ Assistant).",
        "Der Befehl ant ist nicht installiert (siehe Einstellungen ▸ Assistent).",
    ),
    (
        "Not signed in to Anthropic: use Sign in… in Settings ▸ Assistant.",
        "Nicht bei Anthropic angemeldet: Verwenden Sie „Anmelden …“ unter Einstellungen ▸ Assistent.",
    ),
    (
        "The ant command isn't installed.",
        "Der Befehl ant ist nicht installiert.",
    ),
    (
        "Signing in didn't finish.",
        "Die Anmeldung wurde nicht abgeschlossen.",
    ),
    (
        "Sign in with ChatGPT in Settings ▸ Assistant.",
        "Melden Sie sich unter Einstellungen ▸ Assistent mit ChatGPT an.",
    ),
    (
        "Signing in took too long; please try again.",
        "Die Anmeldung hat zu lange gedauert; bitte versuchen Sie es erneut.",
    ),
    ("Signed in", "Angemeldet"),
    (
        "Rupert can now use your ChatGPT plan. You can close this tab.",
        "Rupert kann jetzt Ihr ChatGPT-Abo nutzen. Sie können diesen Tab schließen.",
    ),
    ("Not signed in", "Nicht angemeldet"),
    (
        "Local AI isn't running, or has no model.",
        "Die lokale KI läuft nicht oder hat kein Modell.",
    ),
    (
        "The Local AI server has no model.",
        "Der Server für lokale KI hat kein Modell.",
    ),
    (
        "Add an Anthropic API key in Settings ▸ Assistant.",
        "Fügen Sie unter Einstellungen ▸ Assistent einen API-Schlüssel von Anthropic hinzu.",
    ),
    (
        "Your ChatGPT plan lists no models for other apps.",
        "Ihr ChatGPT-Abo bietet keine Modelle für andere Apps an.",
    ),
    (
        "Choose a model in Settings ▸ Assistant.",
        "Wählen Sie unter Einstellungen ▸ Assistent ein Modell aus.",
    ),
    (
        "Add an API key in Settings ▸ Assistant.",
        "Fügen Sie unter Einstellungen ▸ Assistent einen API-Schlüssel hinzu.",
    ),
    ("ChatGPT plan · {0}", "ChatGPT-Abo · {0}"),
    ("ChatGPT plan", "ChatGPT-Abo"),
    ("Cloud · {0}", "Cloud · {0}"),
    ("Local AI", "Lokale KI"),
    ("Local AI on {0}", "Lokale KI auf {0}"),
    ("AI at {0}", "KI bei {0}"),
    (
        "The model ran out of room before answering (thinking models can). Choose a model that doesn't think, or thinks less.",
        "Dem Modell ging vor der Antwort der Platz aus (das kann bei Modellen passieren, die nachdenken). Wählen Sie ein Modell, das nicht oder weniger nachdenkt.",
    ),
    (
        "Suggestions only use a Local AI server on this computer or your local network.",
        "Vorschläge verwenden nur einen Server für lokale KI auf diesem Computer oder in Ihrem lokalen Netzwerk.",
    ),
    ("Cloud (no model chosen)", "Cloud (kein Modell gewählt)"),
    (
        "I couldn't finish that in a reasonable number of steps.",
        "Das konnte ich nicht in einer vernünftigen Anzahl von Schritten erledigen.",
    ),
    (
        "your ChatGPT plan's limit for Rupert is used up for now; try again later, or raise Rupert's limit in ChatGPT's settings",
        "Das Limit Ihres ChatGPT-Abos für Rupert ist vorerst aufgebraucht; versuchen Sie es später erneut oder erhöhen Sie Ruperts Limit in den ChatGPT-Einstellungen",
    ),
    (
        "ChatGPT plan usage isn't available right now; try again later",
        "Die Nutzung des ChatGPT-Abos ist gerade nicht verfügbar; versuchen Sie es später erneut",
    ),
    (
        "this ChatGPT account or plan can't be used by other apps (signing in again won't change that)",
        "Dieses ChatGPT-Konto oder -Abo kann nicht von anderen Apps genutzt werden (eine erneute Anmeldung ändert daran nichts)",
    ),
    // MARK: - Signing in (ChatGPT, OneDrive, Google Drive)
    (
        "the sign-in answer didn't match; please try again",
        "Die Antwort der Anmeldung passt nicht; bitte versuchen Sie es erneut",
    ),
    (
        "the sign-in page returned no code",
        "Die Anmeldeseite hat keinen Code zurückgegeben",
    ),
    (
        "the sign-in returned another app registration",
        "Die Anmeldung hat die Registrierung einer anderen App zurückgegeben",
    ),
    (
        "registering Rupert with ChatGPT didn't finish",
        "Die Registrierung von Rupert bei ChatGPT wurde nicht abgeschlossen",
    ),
    (
        "the sign-in returned no ID token",
        "Die Anmeldung hat kein ID-Token zurückgegeben",
    ),
    (
        "the sign-in came from an unexpected issuer",
        "Die Anmeldung kam von einem unerwarteten Aussteller",
    ),
    (
        "the sign-in was meant for another app",
        "Die Anmeldung war für eine andere App bestimmt",
    ),
    (
        "the sign-in has expired; please try again",
        "Die Anmeldung ist abgelaufen; bitte versuchen Sie es erneut",
    ),
    (
        "the sign-in named no account",
        "Die Anmeldung hat kein Konto genannt",
    ),
    (
        "the refreshed sign-in belongs to another account",
        "Die erneuerte Anmeldung gehört zu einem anderen Konto",
    ),
    (
        "the sign-in returned no refresh token",
        "Die Anmeldung hat kein Aktualisierungstoken zurückgegeben",
    ),
    ("the ID token is malformed", "Das ID-Token ist fehlerhaft"),
    (
        "listing models failed (HTTP {0})",
        "Die Modelle konnten nicht abgerufen werden (HTTP {0})",
    ),
    (
        "signed out, please sign in again",
        "Abgemeldet; bitte melden Sie sich erneut an",
    ),
    ("OneDrive: {0}", "OneDrive: {0}"),
    (
        "OneDrive isn't set up in this build of Rupert.",
        "OneDrive ist in dieser Version von Rupert nicht eingerichtet.",
    ),
    (
        "Sign in to OneDrive first (Settings).",
        "Melden Sie sich zuerst bei OneDrive an (Einstellungen).",
    ),
    (
        "Microsoft didn't allow staying signed in.",
        "Microsoft hat das Angemeldetbleiben nicht erlaubt.",
    ),
    (
        "Google Drive isn't set up in this build of Rupert.",
        "Google Drive ist in dieser Version von Rupert nicht eingerichtet.",
    ),
    (
        "Sign in to Google Drive first (Settings).",
        "Melden Sie sich zuerst bei Google Drive an (Einstellungen).",
    ),
    (
        "Google didn't allow staying signed in.",
        "Google hat das Angemeldetbleiben nicht erlaubt.",
    ),
    (
        "Google doesn't recognize this copy of Rupert, so it can't sign in. Please tell us at contact@rupertlibrarian.com.",
        "Google erkennt diese Kopie von Rupert nicht, daher ist keine Anmeldung möglich. Bitte melden Sie es an contact@rupertlibrarian.com.",
    ),
    (
        "Couldn't reach Google. Check the internet connection and try again.",
        "Google ist nicht erreichbar. Prüfen Sie die Internetverbindung und versuchen Sie es erneut.",
    ),
    (
        "Google didn't let Rupert sign in: {0} (code {1}).",
        "Google hat die Anmeldung von Rupert abgelehnt: {0} (Code {1}).",
    ),
    (
        "“{0}” is already in the library.",
        "„{0}“ ist bereits in der Bibliothek.",
    ),
    (
        "“{0}” isn't in Google Drive any more.",
        "„{0}“ ist nicht mehr in Google Drive.",
    ),
    // MARK: - iPhone
    (
        "That's the inbox; choose another inbox in Settings instead.",
        "Das ist der Eingang; wählen Sie stattdessen in den Einstellungen einen anderen Eingang.",
    ),
    (
        "Choose the inbox folder first.",
        "Wählen Sie zuerst den Ordner für den Eingang.",
    ),
    // MARK: - Desktop
    ("Not a Markdown file.", "Keine Markdown-Datei."),
    ("Rupert Help", "Rupert-Hilfe"),
    // MARK: - macOS menu
    ("About {0}", "Über {0}"),
    ("Check for Updates…", "Nach Updates suchen …"),
    ("Settings…", "Einstellungen …"),
    ("Settings", "Einstellungen"),
    ("The name is empty.", "Der Name ist leer."),
    (
        "Names can't contain “{0}”: it isn't allowed in file names on every computer (/ \\ : * ? \" < > | aren't).",
        "Namen dürfen kein „{0}“ enthalten: Es ist nicht auf jedem Computer in Dateinamen erlaubt (/ \\ : * ? \" < > | sind es nicht).",
    ),
    (
        "Names can't start with a dot: the file would be hidden.",
        "Namen dürfen nicht mit einem Punkt beginnen: Die Datei wäre dann ausgeblendet.",
    ),
    (
        "Names can't start or end with a space, or end with a dot.",
        "Namen dürfen nicht mit einem Leerzeichen beginnen oder enden und nicht mit einem Punkt enden.",
    ),
    (
        "“{0}” is a name Windows keeps for itself.",
        "„{0}“ ist ein Name, den Windows für sich reserviert.",
    ),
    ("The name is too long.", "Der Name ist zu lang."),
    (
        "“{0}” is a name Rupert keeps for itself.",
        "„{0}“ ist ein Name, den Rupert für sich reserviert.",
    ),
    (
        "a source itself can't be renamed here",
        "eine Quelle selbst kann hier nicht umbenannt werden",
    ),
    (
        "“{0}” is already taken in this folder. Choose another name.",
        "„{0}“ gibt es in diesem Ordner schon. Wählen Sie einen anderen Namen.",
    ),
    ("Services", "Dienste"),
    ("Hide {0}", "{0} ausblenden"),
    ("Hide Others", "Andere ausblenden"),
    ("Show All", "Alle einblenden"),
    ("Quit {0}", "{0} beenden"),
    ("File", "Ablage"),
    (
        "Import from ScanSnap Home…",
        "Aus ScanSnap Home importieren …",
    ),
    ("Close Window", "Fenster schließen"),
    ("Edit", "Bearbeiten"),
    ("Undo", "Widerrufen"),
    ("Redo", "Wiederholen"),
    ("Cut", "Ausschneiden"),
    ("Copy", "Kopieren"),
    ("Paste", "Einsetzen"),
    ("Select All", "Alles auswählen"),
    ("View", "Darstellung"),
    ("Hide Page Preview", "Seitenvorschau ausblenden"),
    ("Show Page Preview", "Seitenvorschau einblenden"),
    ("Enter Full Screen", "Vollbildmodus aktivieren"),
    ("Window", "Fenster"),
    ("Minimize", "Im Dock ablegen"),
    ("Zoom", "Zoomen"),
    ("Help", "Hilfe"),
    // Reminders (#109).
    (
        "This document has no due date.",
        "Dieses Dokument hat kein Fälligkeitsdatum.",
    ),
    ("Not available here.", "Hier nicht verfügbar."),
    ("Mark done", "Erledigt"),
    ("Show", "Zeigen"),
    ("Tomorrow", "Morgen"),
    ("Overdue by {0} days", "Seit {0} Tagen überfällig"),
    ("Overdue since yesterday", "Seit gestern überfällig"),
    ("Due today", "Heute fällig"),
    ("Due tomorrow", "Morgen fällig"),
    ("Due in {0} days", "In {0} Tagen fällig"),
    ("Overdue: {0}", "Überfällig: {0}"),
    (
        "Due within a week: {0}",
        "Innerhalb einer Woche fällig: {0}",
    ),
    ("{0} more", "{0} weitere"),
    ("Coming up", "Demnächst fällig"),
    (
        "\"{0}\" isn't a reminder time",
        "„{0}“ ist keine Erinnerungszeit",
    ),
    // Saved searches (#110).
    (
        "Showing saved search {0}",
        "Gespeicherte Suche {0} wird gezeigt",
    ),
    (
        "A saved search needs a name.",
        "Eine gespeicherte Suche braucht einen Namen.",
    ),
    // Inbox suggestions that learn (#112).
    (
        "Nothing like it filed yet.",
        "Noch nichts Ähnliches abgelegt.",
    ),
    (
        "Like {0} others from {1} in {2}.",
        "Wie {0} andere von {1} in {2}.",
    ),
    ("Like {0} others in {1}.", "Wie {0} andere in {1}."),
    (
        "Similar documents are in two places: {0} in {1} and {2} in {3}.",
        "Ähnliche Dokumente liegen an zwei Orten: {0} in {1} und {2} in {3}.",
    ),
    (
        "Similar documents are in {0}.",
        "Ähnliche Dokumente liegen in {0}.",
    ),
    (
        "Only one document like it filed so far.",
        "Bisher ist erst ein ähnliches Dokument abgelegt.",
    ),
    // Protected PDFs (#183).
    (
        "the PDF doesn't allow changes, so details are kept beside it, encrypted with its password",
        "Das PDF lässt keine Änderungen zu, daher werden die Angaben daneben gespeichert, mit seinem Passwort verschlüsselt",
    ),
    (
        "the PDF is digitally signed, so details are kept beside it, encrypted with its password",
        "Das PDF ist digital signiert, daher werden die Angaben daneben gespeichert, mit seinem Passwort verschlüsselt",
    ),
    (
        "the PDF doesn't allow changes, so Rupert won't add a text layer to it",
        "Das PDF lässt keine Änderungen zu, daher fügt Rupert keine Textebene hinzu",
    ),
    (
        "This PDF is protected with a password. Enter it to open the document in Rupert.",
        "Dieses PDF ist mit einem Passwort geschützt. Geben Sie es ein, um das Dokument in Rupert zu öffnen.",
    ),
    (
        "The details beside this PDF are encrypted with another password. Enter that one too.",
        "Die Angaben neben diesem PDF sind mit einem anderen Passwort verschlüsselt. Geben Sie auch dieses ein.",
    ),
    (
        "This PDF is protected with a password. Download it first, so its details can be saved inside it.",
        "Dieses PDF ist mit einem Passwort geschützt. Laden Sie es zuerst herunter, damit seine Angaben darin gespeichert werden können.",
    ),
    ("Close", "Schließen"),
    (
        "This password doesn't open the PDF.",
        "Dieses Passwort öffnet das PDF nicht.",
    ),
    // Encrypting (#183).
    (
        "This PDF is already protected with a password.",
        "Dieses PDF ist bereits mit einem Passwort geschützt.",
    ),
    (
        "This PDF is digitally signed. Encrypting it would break the signature.",
        "Dieses PDF ist digital signiert. Beim Verschlüsseln würde die Signatur ungültig.",
    ),
    (
        "This PDF doesn't allow changes.",
        "Dieses PDF lässt keine Änderungen zu.",
    ),
    (
        "This PDF isn't protected with a password.",
        "Dieses PDF ist nicht mit einem Passwort geschützt.",
    ),
    (
        "This PDF is digitally signed. Removing its encryption would break the signature.",
        "Dieses PDF ist digital signiert. Beim Entfernen der Verschlüsselung würde die Signatur ungültig.",
    ),
    (
        "Only PDFs can be encrypted.",
        "Nur PDFs können verschlüsselt werden.",
    ),
    (
        "Parts of this PDF are damaged, so Rupert won't rewrite it.",
        "Teile dieses PDFs sind beschädigt, daher schreibt Rupert es nicht neu.",
    ),
    (
        "The rewritten PDF wasn't the same as the original, so nothing was changed.",
        "Das neu geschriebene PDF war nicht gleich dem Original, daher wurde nichts geändert.",
    ),
    (
        "This document is encrypted with your library password, so it isn't sent as it is.",
        "Dieses Dokument ist mit Ihrem Bibliothekspasswort verschlüsselt und wird daher nicht unverändert gesendet.",
    ),
    (
        "The password couldn't be kept in this computer's keychain.",
        "Das Passwort konnte nicht im Schlüsselbund dieses Computers gespeichert werden.",
    ),
    (
        "That isn't a library password: it's six words from the recovery sheet.",
        "Das ist kein Bibliothekspasswort: Es besteht aus sechs Wörtern vom Wiederherstellungsblatt.",
    ),
    (
        "This computer already has another library password.",
        "Dieser Computer hat bereits ein anderes Bibliothekspasswort.",
    ),
    (
        "The inbox can't be in a folder kept encrypted.",
        "Der Eingang kann nicht in einem Ordner liegen, der verschlüsselt bleibt.",
    ),
    (
        "This computer has no library password yet.",
        "Dieser Computer hat noch kein Bibliothekspasswort.",
    ),
    (
        "Use at least six characters, without accents or other special letters.",
        "Verwenden Sie mindestens sechs Zeichen, ohne Umlaute oder andere Sonderbuchstaben.",
    ),
    (
        "This PDF is digitally signed, so its protection can't be changed for sending.",
        "Dieses PDF ist digital signiert, daher lässt sich sein Schutz zum Senden nicht ändern.",
    ),
    (
        "This PDF doesn't allow changes, so its protection can't be changed for sending.",
        "Dieses PDF lässt keine Änderungen zu, daher lässt sich sein Schutz zum Senden nicht ändern.",
    ),
    (
        "This document is encrypted with your library password. Send it from your computer.",
        "Dieses Dokument ist mit Ihrem Bibliothekspasswort verschlüsselt. Senden Sie es von Ihrem Computer.",
    ),
];
