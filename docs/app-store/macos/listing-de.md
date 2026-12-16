# App Store listing (Mac), German

The macOS version's texts for the **German** localization that the iPhone app already has. Name and subtitle are shared with the iPhone (`../ios/listing-de.md`); previews and screenshots are in `previews/de/` and `screenshots/de/` (see `listing.md`). Formal "Sie", with ß, like the app. Character limits in brackets.

## Promotional text [170]

Durchsuchen Sie den Text jedes Scans, lassen Sie neue Scans sich selbst benennen und ablegen, behalten Sie fällige Rechnungen im Blick und fragen Sie Rupert.

## Description [4000]

Rupert ist der Bibliothekar für Ihre gescannten Dokumente. Er arbeitet direkt mit den Ordnern, die Sie schon auf Ihrem Mac, in iCloud Drive, OneDrive oder Google Drive haben: Es gibt nichts zu importieren und nichts, das Sie bindet. Ihre Ordner bleiben Ihre Bibliothek.

ALLES FINDEN
- Durchsuchen Sie Titel, Tags, Notizen und den Text in jedem PDF, mit den Treffern auf der Seite markiert.
- Grenzen Sie eine Suche nach Datum, Art, Absender, Fälligkeit und Ordner ein, und speichern Sie sie in der Seitenleiste, um sie mit einem Klick erneut auszuführen.
- Sehen Sie Ordner als Liste, als große Symbole oder in einer Galerie, die durch die Seiten blättert. Die Leertaste zeigt eine Vorschau, Befehl-K führt überallhin.
- Behalten Sie Lieblingsdokumente und -ordner in der Seitenleiste.

EIN EINGANG, DER SICH SELBST ABLEGT
- Scannen Sie in den Eingang mit Ihrem Scanner oder ScanSnap, mit Ihrem iPhone, oder drucken Sie aus jeder App an Rupert.
- Rupert erkennt den Text auf Ihrem Mac und schlägt Titel, Datum, Tags, Absender, Betrag, Fälligkeit und Ordner vor.
- Er lernt daraus, wie Sie ähnliche Dokumente abgelegt haben, und "Alle sicheren ablegen" legt die eindeutigen auf einmal ab.
- Prüfen Sie einen Vorschlag und legen Sie das Dokument mit einem Klick ab: Das PDF wird umbenannt, in seinen Ordner verschoben, und die Angaben werden in der Datei gespeichert.

WISSEN, WAS FÄLLIG IST
- "Demnächst fällig" listet Rechnungen und andere Dokumente, die bald fällig sind, mit "Erledigt", "Später erinnern" und "Zum Kalender hinzufügen".
- Auf Wunsch Mitteilungen, auch wenn Rupert geschlossen ist, und eine Zahl am Dock-Symbol.
- Zählen Sie die Beträge einer Auswahl oder einer Suche zusammen.

ORDNUNG HALTEN
- Wählen Sie mehrere Dokumente aus, um sie gemeinsam zu verschieben, zu taggen, mit einem Stern zu markieren, zu teilen oder zu exportieren. "Widerrufen" nimmt die letzte Änderung zurück.
- Benennen Sie die Dokumente eines Ordners auf einmal um, nach Datum und Titel.
- "Zustand der Bibliothek" findet doppelte Kopien, Scans ohne Text und Dokumente ohne Datum oder Tags, mit einer Lösung für jedes.

RUPERT FRAGEN
- Fragen Sie in Ihren eigenen Worten: "Was hat der Klempner im April berechnet?" oder "Zeig mir die Autoversicherung."
- Rupert durchsucht Ihre Bibliothek, antwortet aus Ihren eigenen Dokumenten und nennt die Seite; ein Klick zeigt die Stelle.
- Nutzt standardmäßig Apple Intelligence auf Ihrem Mac oder eine kostenlose App wie LM Studio oder Ollama. Sie können auch Claude oder ChatGPT wählen; Rupert zeigt immer, wenn ein Cloud-Dienst genutzt wird.

IHRE DOKUMENTE BLEIBEN IHRE
- Titel, Tags, Daten und Fälligkeiten werden in den PDFs gespeichert (bei anderen Dateiarten in einer kleinen versteckten Datei daneben), gehen also mit der Datei mit und erscheinen auch auf Ihrem iPhone.
- Texterkennung und Ablagevorschläge verlassen Ihren Mac nie.
- Dateien, die nur online in iCloud Drive, OneDrive und Google Drive liegen, werden angezeigt, ohne sie zu laden.
- Kein Konto bei uns, kein Tracking, keine Werbung.

IN IHRER SPRACHE
Rupert spricht Deutsch, Englisch und Spanisch und folgt der Sprache Ihres Macs. Auf Deutsch trägt die Eule Lederhosen, auf Spanisch das himmelblau-weiß gestreifte Trikot.

Rupert ist kostenlos und quelloffen.

## Keywords [100]

`scanner,dokumente,pdf,suche,ocr,belege,rechnungen,papierlos,ablage,tags,archiv,ki,lm studio,ollama`

## What's new in 0.13.0 [4000]

Verschlüsselt gehaltene Ordner.

- Verschlüsselt gehaltene Ordner: Klicken Sie mit der rechten Maustaste auf einen Ordner und wählen Sie "Verschlüsselt halten ...". Rupert verschlüsselt die PDFs darin und in seinen Unterordnern mit Ihrem Bibliothekspasswort, und von da an wird jedes PDF, das Sie in Rupert dort ablegen, hinverschieben oder hineinkopieren, ebenfalls verschlüsselt. Ein kleines Schloss kennzeichnet den Ordner in der Seitenleiste. PDFs, die auf anderem Weg ankommen, etwa mit dem Finder hineinkopiert oder von einem anderen Computer synchronisiert, listet "Zustand der Bibliothek > Nicht verschlüsselt" auf, mit "Verschlüsseln ...". Ein Dokument, das den Ordner verlässt, bleibt verschlüsselt, und "Nicht mehr verschlüsselt halten ..." lässt die Dokumente, wie sie sind. Auf einem Mac ohne Ihr Bibliothekspasswort fragt Rupert beim ersten Ablegen eines PDFs dort nach den sechs Wörtern.
- Doppelte Kopien: Ein Feld "Nur PDFs" lässt Bilder und andere Dateien bei der Suche weg. Rupert merkt sich die Wahl.
- Eingang: Klicken Sie auf Name, Vorschlag, Ordner oder Geändert über der Liste, um nach dieser Spalte zu sortieren, und noch einmal, um die Reihenfolge umzukehren. Rupert merkt sich die Wahl, und die Symbol- und die Galerieansicht folgen derselben Reihenfolge.
- Eingang: Die Überschrift zeigt den Eingangsordner als Pfad, mit dem Dienst, in dem er liegt (iCloud Drive, OneDrive, Google Drive, Dropbox oder Ihr Mac). Zeigen Sie darauf, sehen Sie den vollständigen Ort des Ordners.

## What's new in 0.12.1 [4000]

Geschützte und verschlüsselte PDFs.

- Geschützte PDFs: PDFs, die ein Passwort brauchen, etwa Kontoauszüge, öffnen sich in Rupert. Sie geben das Passwort einmal ein, in den Details oder im Eingang; Rupert bewahrt es im Schlüsselbund Ihres Macs auf und probiert es bei Ihren anderen geschützten PDFs. Seiten, Text und Suche funktionieren dann wie bei jedem anderen Dokument, und die Dateien bleiben geschützt. Ein kleines Schloss kennzeichnet sie, und "Zustand der Bibliothek" listet die, für die noch ein Passwort fehlt.
- Was geschützte PDFs enthalten, bleibt privat: Titel, Tags und Notizen, die Sie hinzufügen, werden im PDF gespeichert und mit ihm verschlüsselt, nicht mehr lesbar in Dateien daneben oder im gemeinsamen Katalog eines Cloud-Ordners. "Rupert fragen" zeigt sie nur der lokalen KI, nie einem Cloud-Modell.
- Dokumente verschlüsseln: "Verschlüsseln ..." im Kontextmenü eines PDFs macht es auf dem Datenträger und in der Cloud unlesbar, während sich in Rupert nichts ändert. Ein einziges Bibliothekspasswort aus sechs Wörtern öffnet sie alle, auch in jeder PDF-App; Rupert bewahrt es im Schlüsselbund auf und druckt ein Wiederherstellungsblatt. "Verschlüsselung entfernen ..." macht es rückgängig. Ihre anderen Computer mit dem Passwort finden verschlüsselte Dokumente in Cloud-Ordnern, ohne sie herunterzuladen.
- Mit Passwort senden: Beim Senden oder Exportieren eines verschlüsselten Dokuments fragt Rupert, ob die Kopie mit einem Passwort nur für dieses Mal oder ungeschützt geht; Ihr Bibliothekspasswort geht nie mit. "Mit Passwort teilen ..." tut dasselbe für jedes PDF.
- Favoriten sind leichter zu finden: Der Stern neben dem Pfad eines Ordners ist immer zu sehen, jeder Ordner und jedes Dokument in der Liste hat einen blassen Stern, und ein Rechtsklick auf einen Ordner oder ein Dokument bietet "Zu Favoriten hinzufügen".
- Die Ordnerliste zeigt den Pfeil zum Aufklappen nur bei Ordnern, die weitere Ordner enthalten.
- Neue Scans, die über einen Cloud-Ordner ankommen, erscheinen von selbst im Eingang, ohne Rupert neu zu starten.
- Eingang: Haben zwei Ordner Ihrer Bibliothek denselben Namen, etwa Documents in iCloud Drive und in OneDrive, hält die Ordnersuche beim Ablegen das Fenster nicht mehr an, und jeder wird nach seinem Ort benannt: Documents (iCloud Drive), Documents (OneDrive).
- Eingang: Die Leertaste zeigt den ausgewählten Scan in der Seitenansicht, wie in der Bibliothek.

Aktualisieren Sie Rupert auf allen Ihren Computern: Ältere Versionen legen noch lesbare Kopien dessen an, was Sie geschützten PDFs hinzufügen.

## What's new in 0.11.0 [4000]

Suche nach Bedeutung.

- Suche nach Bedeutung: Suchen finden auch Dokumente, die dasselbe mit anderen Worten oder in einer anderen Sprache sagen ("car insurance" findet Ihre Kfz-Versicherung). Sie stehen als "Verwandt" unter den Treffern mit Ihren Wörtern. Schalten Sie sie unter Einstellungen > Suche ein: Rupert lädt einmalig ein kleines Modell und führt es auf Ihrem Mac aus; Ihre Dokumente verlassen ihn nie.
- "Rupert fragen" findet Dokumente auch nach Bedeutung.
- Solange "Demnächst fällig" oder "Zustand der Bibliothek" offen ist, durchsucht das Suchfeld diese Ansicht.
- Ein "x" neben einem Fälligkeitsdatum entfernt es, im Eingang und in den Details.
- Einstellungen und Hilfe unten links im Fenster sind jetzt Symbole.

## What's new in 0.10.2 [4000]

Kleine Korrekturen.

- Ein "x" neben einem Fälligkeitsdatum entfernt es, im Eingang und in den Details.
- Einstellungen und Hilfe unten links im Fenster sind jetzt Symbole.
- Das Menü "Anzeigen" in "Demnächst fällig" sieht aus wie die Suchfilter darüber.
- "Demnächst fällig" und gespeicherte Suchen gibt es jetzt auch auf dem iPhone.

## What's new in 0.10.1 [4000]

Kleine Korrekturen.

- Ein "x" neben einem Fälligkeitsdatum entfernt es, im Eingang und in den Details.
- Einstellungen und Hilfe unten links im Fenster sind jetzt Symbole.

## What's new in 0.10.0 [4000]

Eine klügere Bibliothek: Fälligkeiten und Erinnerungen, gespeicherte Suchen, ein Zustandsbericht und ein Eingang, der dazulernt.

- Von, Betrag und Fälligkeit: Rupert schlägt vor, von wem ein Dokument ist, seinen Betrag und wann es fällig ist, und zählt Beträge einer Auswahl oder Suche zusammen.
- Demnächst fällig: Dokumente, die bald fällig sind, mit Erledigt, Später erinnern und Zum Kalender hinzufügen. Wahlweise Mitteilungen und eine Zahl auf dem Dock-Symbol.
- Gespeicherte Suchen in der Seitenleiste: Ein Klick wiederholt eine Suche.
- Zustand der Bibliothek: doppelte Kopien finden und nebeneinander vergleichen, Text in alten Scans erkennen und fehlende Daten und Tags ergänzen.
- Der Eingang lernt daraus, wie Sie ähnliche Dokumente abgelegt haben, und "Alle sicheren ablegen" legt die eindeutigen auf einmal ab.
- Ein Eingang in iCloud Drive oder OneDrive funktioniert mit Nur-online-Scans.
- Fehlerbehebungen.

## What's new in 0.9.0 [4000]

Mit vielen Dokumenten auf einmal arbeiten.

- Mehrere auswählen: Befehl-Klick oder Umschalt-Klick, dann gemeinsam bewegen, verschlagworten, mit Stern markieren, teilen, exportieren oder in den Papierkorb legen.
- Die Liste nach jeder Spalte sortieren und Suchen nach Datum, Art und Ort eingrenzen.
- Widerrufen: Bearbeiten > Widerrufen (Befehl-Z) nimmt das letzte Bewegen, Ablegen, Umbenennen oder die letzte Tag-Änderung zurück.
- Schnell öffnen: Befehl-K führt zu jedem Ordner, Dokument, Tag oder Befehl. Mit der Leertaste sehen Sie das ausgewählte Dokument an.
- Suchwörter sind auf der Seite markiert, Befehl-F sucht Wörter in einem Dokument, und "Rupert fragen" nennt die Seite, aus der eine Antwort stammt; ein Klick zeigt die Stelle.
- Exportieren ...: Kopien von Dokumenten in einer ZIP-Datei oder einem Ordner, mit einer Liste für eine Tabellenkalkulation.
- Eine Seitenvorschau in den Details beim Durchsehen und eine größenverstellbare Vorschau im Eingang.
- Listenspalten, die Sie verbreitern, verschieben, ein- und ausblenden können, mit Sternen auch für Ordner.
- Schnellere Suche in langen Dokumenten und Fehlerbehebungen.

## What's new in 0.8.0 [4000]

Dokumente einfacher in den Eingang bringen: mit dem iPhone scannen, in Rupert drucken oder viele Dateien auf einmal importieren.

- Mit dem iPhone scannen: Klicken Sie im Eingang auf "Scannen ...", dann auf "Mit dem iPhone scannen ...", und wählen Sie "Dokumente scannen" unter einem iPhone oder iPad in der Nähe. Das PDF kommt direkt in den Eingang. Oder scannen Sie mit der Rupert-App auf Ihrem iPhone oder Android-Telefon: Richten Sie die Kamera auf den Code im selben Fenster.
- In Rupert drucken: Schalten Sie es unter Einstellungen > Eingang ein und wählen Sie dann in jeder App Ablage > Drucken > PDF > In Rupert sichern.
- In den Eingang importieren ...: Bringen Sie viele Dateien und Ordner auf einmal herein. Dokumente, die schon in Ihrer Bibliothek sind, werden nicht noch einmal kopiert.
- Rupert scannt nicht mehr selbst von Netzwerkscannern. Scannersoftware, die in den Eingangsordner speichert, funktioniert weiterhin.

## What's new in 0.7.0 [4000]

Viele Dokumente auf einmal umbenennen und Dokumente per Mail, Nachrichten oder AirDrop senden.

- Dokumente umbenennen: Rechtsklick auf einen Ordner > Dokumente umbenennen ... Die neuen Namen ergeben sich aus Datum und Titel jedes Dokuments. Ändern Sie einen, und Rupert benennt die anderen auf dieselbe Weise, bei Bedarf mit lokaler KI. Prüfen Sie die Liste vorher und nachher, dann umbenennen; "Widerrufen" stellt die alten Namen wieder her.
- Teilen ... und Per E-Mail senden ...: Rechtsklick auf ein Dokument oder die Tasten in den Details und im Eingang. Ein PDF geht ohne Ihre Notizen, außer Sie schließen sie unter Einstellungen > Bibliothek ein.
- Die Taste "Rupert fragen" verdeckt in einem kleinen Fenster nicht mehr die Tasten des Eingangs.
- Ein Dokument hinaus- und zurückzuziehen hinterlässt keine Kopie mehr.

## What's new in 0.6.1 [4000]

<!-- The stores never got 0.6.0 (only GitHub did); this is its text. -->

Ein geräumigerer Eingang, Einstellungen im eigenen Fenster sowie Umbenennen, Hinausziehen und eine Seitenansicht.

- Eingang: Die wartenden Scans füllen die Mitte des Fensters, mit einem Suchfeld und den Ansichten Liste, Große Symbole und Galerie. Die Seite des gewählten Scans bleibt über "Ablegen".
- Ordner wählen: "Ablegen" zeigt den ganzen Pfad. Tippen Sie, um alle Ordner zu durchsuchen, oder blättern Sie sie als Baum durch und legen Sie dort einen neuen Ordner an.
- Seitenansicht: Klicken Sie auf eine Seite, um sie groß zu sehen. Zoomen, darin bewegen und blättern.
- Dokumente und Ordner in Rupert umbenennen: Rechtsklick > Umbenennen ..., oder auswählen und die Eingabetaste drücken.
- Ziehen Sie Dokumente aus Rupert in Mail, Nachrichten oder den Finder; dort kommt eine Kopie an.
- Die Einstellungen öffnen sich in einem eigenen Fenster, mit den Bereichen in einer Seitenleiste und einem Suchfeld.
- Ziehen Sie den Rand zwischen den Spalten, um Seitenleiste, Angaben oder das Formular des Eingangs breiter oder schmaler zu machen.
- Dokumente, die in iCloud Drive, OneDrive und Google Drive nur online liegen, zeigen ein Bild ihrer ersten Seite.
- Indexieren in der Statusleiste anhalten und fortsetzen, und Rechtsklick auf einen Ordner > Diesen Ordner indexieren.

## What's new in 0.5.2 [4000]

"Rupert fragen" findet mehr und erfindet weniger, und Eingangsvorschläge begründen sich in Ihrer Sprache.

- "Rupert fragen": Findet eine Suche nichts, versucht Rupert es mit weniger Wörtern erneut und bei einer Frage auf Spanisch oder Deutsch mit den Wörtern auf Englisch, denn Dokumente sind oft in einer anderen Sprache als die Frage.
- Mit Apple Intelligence liest Rupert ein Dokument, bevor er sagt, was etwas gekostet hat, antwortet in der Sprache Ihrer Frage und sucht, statt zu fragen, welches Dokument Sie meinen.
- Eingangsvorschläge: Die kurze Begründung unter dem vorgeschlagenen Ordner steht jetzt in Ruperts Sprache. Der vorgeschlagene Titel bleibt in der Sprache des Dokuments, da er zum Dateinamen wird.

## What's new in 0.5.1 [4000]

Rupert spricht jetzt Spanisch und Deutsch, arbeitet mit Apple Intelligence und lässt Sie Dokumente verschieben und neue hineinziehen.

APPLE INTELLIGENCE UND LOKALE KI
- Auf einem Mac mit Apple Intelligence (macOS 26 oder neuer) nutzen Eingangsvorschläge und "Rupert fragen" Apples eingebautes Modell: nichts zu installieren, und nichts verlässt Ihren Mac. Auf einem solchen Mac beginnt Rupert damit.
- Oder nutzen Sie eine App, die KI-Modelle auf Ihrem Mac ausführt, etwa LM Studio oder Ollama: Einstellungen > Lokale KI hat Voreinstellungen für beide.
- Rupert zeigt, wo die lokale KI läuft: auf diesem Mac, auf einem anderen Computer in Ihrem Netzwerk oder anderswo. Eine Adresse außerhalb Ihres Netzwerks gilt als Cloud-Dienst: "Rupert fragen" zeigt ein Wolkensymbol, und Eingangsvorschläge nutzen sie nicht.
- Denkende Modelle haben mehr Raum für Eingangsvorschläge und eine klare Meldung, falls er trotzdem nicht reicht.

SPANISCH UND DEUTSCH
- Bildschirme, Menüs, Meldungen und Hilfe auf Spanisch (wie in Argentinien) und Deutsch. Rupert folgt der Sprache Ihres Macs; unter Einstellungen > Sprache können Sie eine andere wählen. "Rupert fragen" antwortet in der Sprache, in der Sie schreiben.
- Auf Spanisch trägt die Eule das Albiceleste-Trikot, auf Deutsch Lederhosen.

VERSCHIEBEN UND HINEINZIEHEN
- Verschieben Sie Dokumente und Ordner, indem Sie sie auf einen Ordner ziehen, oder per Rechtsklick > Bewegen nach .... Ihre Angaben gehen mit, und nichts wird je ersetzt.
- Ziehen Sie Dateien aus dem Finder oder einer anderen App auf einen Ordner, um sie dorthin zu kopieren, mit Namen und Datum. Ziehen Sie sie auf "Eingang", liest Rupert sie und schlägt vor, wo sie hingehören, wie bei einem neuen Scan.

AUSSERDEM NEU
- Google-Drive-Ordner (Google Drive für Desktop) funktionieren wie iCloud Drive und OneDrive: Dateien, die nur online liegen, werden angezeigt, ohne sie zu laden.
- Ein Stern an jedem Dokument: in der Liste, den Symbolen, der Galerie und den Suchergebnissen macht ein Klick es zum Favoriten.
- Klicken Sie auf das Wolkensymbol eines Dokuments, das nur online liegt, um genau diese Datei zu laden; Rupert liest dann ihren Text.

BEHOBEN
- Öffnen, Im Finder zeigen und In Rupert zeigen im Kontextmenü funktionieren wieder.
- Das ...-Menü eines Ordners ragt bei langen Pfaden nicht mehr aus dem Fenster.
- "Rupert fragen" zeigt ein unter Einstellungen > Assistent gewähltes Modell sofort an.
