# Rustium Downloader: every word the PC app shows, in English. Each language has its own copy
# of this file in locales/<code>/main.ftl with the same message ids; a message missing there
# comes from here. Rules for every language: Send is not Share (Share is only for posting the
# speed test picture); no em or en dashes; keep every { $value } exactly;
# numbers come from the app; keep each line about as long as the English.


## Numbers, sizes, speeds and times. Code puts the number in; only the words and the
## decimal mark change per language.

# The mark between whole numbers and decimals: "12.4 MB". A comma in many languages.
format-decimal = ,
# Sizes. { $value } is the number, already with its decimal mark.
unit-b = { $value } B
unit-kb = { $value } KB
unit-mb = { $value } MB
unit-gb = { $value } GB
unit-tb = { $value } TB
# A speed: { $size } is a size from above, such as "12.4 MB".
unit-per-second = { $size }/s
# Megabits per second, as speed tests count.
unit-mbps = Mbit/s
# Milliseconds, for ping.
unit-ms = ms
# Short times.
time-seconds = { $s } Sek.
time-minutes = { $m } Min.
time-minutes-seconds = { $m } Min. { $s } Sek.
time-hours = { $h } Std.
time-hours-minutes = { $h } Std. { $m } Min.
# "12.4 MB of 340 MB"
format-progress = { $done } von { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value } %

## Days and months, short, for charts and dates.

weekday-sun = So
weekday-mon = Mo
weekday-tue = Di
weekday-wed = Mi
weekday-thu = Do
weekday-fri = Fr
weekday-sat = Sa
month-1 = Jan
month-2 = Feb
month-3 = Mär
month-4 = Apr
month-5 = Mai
month-6 = Jun
month-7 = Jul
month-8 = Aug
month-9 = Sep
month-10 = Okt
month-11 = Nov
month-12 = Dez
# A short date: "18 Dec".
date-day-month = { $day }. { $month }

## Key names in shortcuts on Windows (a Mac shows symbols). Use the names printed on keyboards
## in your language, for example Strg and Entf in German.

key-ctrl = Strg
key-alt = Alt
key-shift = Umschalt
key-win = Win
key-esc = Esc
key-enter = Eingabe
key-delete = Entf
key-backspace = Rücktaste
key-left = Pfeil links
key-right = Pfeil rechts
key-space = Leertaste

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Wie auf dem Computer ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Tempolimits
status-speed-limits-tip = Begrenzen, wie schnell alles herunter- und hochlädt
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Limit ↓ { $down }
status-limit-up = Limit ↑ { $up }
status-limit-both = Limit ↓ { $down }  ↑ { $up }
status-no-network = Keine Internetverbindung gefunden

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Link hinzufügen
shortcut-paste-link = Link einfügen
shortcut-open-torrent = .torrent-Datei öffnen
shortcut-pause-all = Alle pausieren
shortcut-resume-all = Alle fortsetzen
shortcut-speed-limits = Tempolimits
shortcut-stream-mode = Auf Fernseher oder Handy ansehen
# Opens the command bar where you type or say what you want.
shortcut-ask = Einfach fragen
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Pausieren oder fortsetzen
shortcut-open = Öffnen
shortcut-reveal = Im Ordner anzeigen
shortcut-remove = Aus Liste entfernen
shortcut-stream = Auf Fernseher oder Handy streamen
# Tabs of the details panel.
shortcut-tab-overview = Details: Überblick
shortcut-tab-flow = Details: Datenfluss
shortcut-tab-files = Details: Dateien
shortcut-tab-trackers = Details: Tracker
shortcut-dashboard = Übersicht
shortcut-speed-test = Speedtest
shortcut-all = Alle Downloads
shortcut-active = Aktiv
shortcut-completed = Fertig
shortcut-videos = Videos
shortcut-music = Musik
shortcut-documents = Dokumente
shortcut-archives = Archive
shortcut-programs = Programme
shortcut-images = Bilder
shortcut-search = Suchen
# The time range of the dashboard's charts.
shortcut-range-24h = Übersicht: letzte 24 Stunden
shortcut-range-7d = Übersicht: letzte 7 Tage
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Netzwerk 1 ein- oder ausschalten
shortcut-network-2 = Netzwerk 2 ein- oder ausschalten
shortcut-network-3 = Netzwerk 3 ein- oder ausschalten
shortcut-network-4 = Netzwerk 4 ein- oder ausschalten
shortcut-network-5 = Netzwerk 5 ein- oder ausschalten
# The Esc key.
shortcut-back = Details schließen, Streammodus oder Tour verlassen
# Switches between the light and the dark look.
shortcut-theme = Hell oder dunkel
shortcut-settings = Einstellungen
shortcut-shortcuts = Tastenkürzel
shortcut-tour = Tour starten
shortcut-close-settings = Einstellungen schließen
shortcut-mac-hide = Rustium Downloader ausblenden (Mac)
shortcut-mac-quit = Rustium Downloader beenden (Mac)
shortcut-win-minimise = Fenster minimieren
shortcut-win-maximise = Fenster maximieren
shortcut-win-close = Fenster schließen
shortcut-confirm = Dialog bestätigen
shortcut-cancel = Dialog abbrechen
shortcut-tour-next = Tour: weiter
shortcut-tour-back = Tour: zurück
shortcut-start-stream = Streammodus: Streamen starten

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = Downloads
# Shortcuts that act on one download.
shortcut-group-selected = Der Download unter dem Zeiger oder der ausgewählte
shortcut-group-view = Navigation
shortcut-group-window = Fenster und App
shortcut-group-dialogs = Dialoge, Tour und Streammodus

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Tastenkürzel
# Placeholder in the sheet's search field.
sheet-search-placeholder = Tastenkürzel suchen
# Shown when the search finds nothing.
sheet-no-match = Kein Tastenkürzel passt dazu
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Alle Tasten an einem Ort. Zeige auf eine Schaltfläche, um ihre Taste zu sehen
# The same line on a Mac.
sheet-page-note-mac = Alle Tasten an einem Ort. ⌘ ist die Befehlstaste
# Button that opens the sheet over the main window.
sheet-page-open = Liste öffnen
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Zeigt diese Liste über dem Hauptfenster  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Nach Updates suchen …
menu-hide-app = Rustium Downloader ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-quit = Rustium Downloader beenden

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = Downloads durchsuchen
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Web- oder Magnet-Link einfügen
# Notification title; the reason comes below it.
app-link-failed-title = Dieser Link kann nicht heruntergeladen werden
# Notification when the last network that is on is switched off.
app-only-network-title = Das ist dein einziges Netzwerk
app-only-network = Rustium Downloader braucht mindestens ein Netzwerk zum Herunterladen.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = Kein Link in der Zwischenablage
app-no-link = Kopiere einen Download-Link und drücke dann hier Strg+V.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Hier gibt es nichts zu streamen
app-cannot-stream = Nur fertige Videos, Songs und Fotos lassen sich streamen.

## Sidebar rows and the list's title for each view.

filter-all = Alle Downloads
filter-active = Aktiv
filter-completed = Fertig

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Videos
kind-music = Musik
kind-documents = Dokumente
kind-archives = Archive
kind-programs = Programme
kind-images = Bilder
kind-other = Sonstige

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Helles Design
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Dunkles Design
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Auswahl zum Streamen beenden
toolbar-tv-sharing = Freigabe in deinem WLAN aktiv. Klicke für die Adresse
toolbar-tv-choose = Auswählen, was du auf Fernseher oder Handy ansiehst
toolbar-stream = Streamen

## Sidebar.

# Group headings.
sidebar-library = Bibliothek
sidebar-kinds = Dateitypen
sidebar-networks = Netzwerke
sidebar-dashboard = Übersicht
sidebar-speed-test = Speedtest
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = { $name } für Downloads nutzen

## The download list.

# Title of the list in stream mode.
list-stream-title = Zum Streamen auswählen
# Line under the title in stream mode.
list-stream-order-hint = Klicke in der gewünschten Reihenfolge an, was auf deinem Fernseher oder Handy laufen soll. Ein weiterer Klick nimmt es wieder heraus.
# Line under the title before anything was added.
list-ready = Bereit, wenn du es bist
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $count } lädt mit { $speed }
       *[other] { $count } laden mit { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = Noch keine Downloads
list-empty = Kopiere irgendwo einen Link und drücke Strg+V oder füge einen von Hand hinzu.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Nichts hier
list-empty-filtered = Downloads, die zu dieser Ansicht passen, erscheinen hier.
# Empty list in stream mode.
list-empty-stream-title = Hier gibt es nichts zu streamen
list-empty-stream = Fertige Videos, Songs und Fotos lassen sich streamen. Sie erscheinen hier.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Link einfügen
list-add-link = Link hinzufügen
list-open-torrent = .torrent öffnen
# Tooltip of the Open .torrent button.
list-open-torrent-tip = .torrent-Datei öffnen

## One download in the list.

# Badges next to the name.
row-paused = Pausiert
row-queued = Wartet
row-failed = Fehlgeschlagen
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] über { $count } Netzwerk
       *[other] über { $count } Netzwerke
    }
row-torrent-details = Torrent-Details werden geladen
row-video-details = Video-Details werden geladen
row-video-needs-sign-in = Anmeldung nötig: Wähle unter Anmeldung in Download hinzufügen deinen Browser und versuche es erneut
row-connecting = Verbindet
row-checking = Dateien auf dem Datenträger werden geprüft
row-finding-peers = Sucht nach Peers
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } Peer
       *[other] { $count } Peers
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = Noch { $time }
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = Limit { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Öffnen
# Tooltips of the row's small buttons.
row-reveal-tip = Im Ordner anzeigen
row-resume-tip = Fortsetzen
row-retry-tip = Erneut versuchen
row-pause-tip = Pausieren
row-remove-tip = Aus Liste entfernen (Datei bleibt erhalten)

## A download's right-click menu.

rowmenu-open = Öffnen
rowmenu-pause = Pausieren
rowmenu-resume = Fortsetzen
# Resume for a download that failed.
rowmenu-retry = Erneut versuchen
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Start erzwingen
rowmenu-reconnect = Neu mit Peers verbinden
# Checks a torrent's files on disk again.
rowmenu-recheck = Erneute Prüfung erzwingen
# Submenus for this download's own speed limits.
rowmenu-download-limit = Download-Limit
rowmenu-upload-limit = Upload-Limit
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = Download-Limit: { $limit }
rowmenu-upload-limit-set = Upload-Limit: { $limit }
rowmenu-no-limit = Kein Limit
# Opens the speed limits dialog for this download.
rowmenu-set-number = Zahl festlegen …
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Verbindungen
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Verbindungen: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] Automatisch ({ $count } pro Netzwerk)
       *[other] Automatisch ({ $count } pro Netzwerk)
    }
rowmenu-reveal = Im Ordner anzeigen
rowmenu-copy-link = Link kopieren
rowmenu-copy-magnet = Magnet-Link kopieren
# Opens the details panel.
rowmenu-details = Details
rowmenu-remove-from-list = Aus Liste entfernen
rowmenu-remove-delete = Entfernen und Datei löschen
# Takes an unfinished download off the list.
rowmenu-remove = Entfernen
# Notification after Copy link.
rowmenu-link-copied = Der Link ist in der Zwischenablage.

## The dialog that asks before a finished file is deleted.

remove-title = Diese Datei löschen?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = „{ $name }“ wird von diesem Computer gelöscht und aus der Liste entfernt. Das lässt sich nicht rückgängig machen.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Datei behalten
# Button that deletes the file.
remove-delete = Löschen
remove-delete-tip = Datei löschen

## The Add link dialog.

add-title = Download hinzufügen
# Note under the link field.
add-help = Web-Links werden auf alle Netzwerke aufgeteilt, mit denen du verbunden bist. Magnet-Links und .torrent-Dateien laden als Torrents. Du kannst .torrent-Dateien auch auf das Fenster ziehen.
# The same note in editions that download from video sites.
add-help-video = Web-Links werden auf alle Netzwerke aufgeteilt, mit denen du verbunden bist. Bei Links von YouTube, Instagram, TikTok und anderen Videoseiten erscheinen hier die Optionen. Magnet-Links und .torrent-Dateien laden als Torrents.
# Button.
add-open-torrent = .torrent-Datei öffnen
add-open-torrent-tip = .torrent-Dateien auf diesem Computer auswählen
# Buttons (each tooltip says the same).
add-cancel = Abbrechen
add-download = Herunterladen

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Öffnen
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name } kann nicht heruntergeladen werden
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] Das ist keine .torrent-Datei
       *[other] Einige Dateien sind keine .torrent-Dateien
    }
torrent-not-torrent = Hier lassen sich nur .torrent-Dateien öffnen. Für einen Web- oder Magnet-Link nutze Link hinzufügen.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Minimieren
window-maximise = Maximieren
window-restore = Verkleinern
window-close = Schließen

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } von { $total }
tour-welcome-title = Willkommen bei Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Hier ist eine kurze Tour. Sie dauert etwa eine Minute, und du kannst sie jederzeit über die Schaltfläche ? wiederholen.
tour-add-title = Download hinzufügen
tour-add = Füge hier einen Web- oder Magnet-Link ein oder öffne darüber eine .torrent-Datei. Die Tastenkürzel sind Strg+N und Strg+O, und du kannst .torrent-Dateien auch auf das Fenster ziehen.
tour-pause-title = Alles pausieren oder fortsetzen
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = Orange pausiert alle Downloads. Grün setzt sie dort fort, wo sie aufgehört haben.
tour-tv-title = Auf Fernseher oder Handy ansehen
tour-tv = Klicke auf TV, hake in der Liste ein Video oder bis zu 20 Fotos an und scanne dann den QR-Code mit deinem Handy oder öffne die Adresse im Browser deines Fernsehers.
tour-search-title = Download finden
tour-search = Gib einen Teil eines Namens ein, um die Liste zu filtern. Mit Strg+F springst du hierher.
tour-sidebar-title = Durch deine Downloads blättern
tour-sidebar = Hier siehst du, was gerade lädt oder fertig ist, oder nur deine Videos, Musik, Fotos und mehr. Unten stehen deine Netzwerke: Rustium Downloader kann einen Web-Download auf alle aufteilen, und du kannst einzelne ausschalten.
tour-details-title = Download-Details
tour-details = Klicke auf einen Download, um seine Teilekarte, sein Tempo, seine Peers und Dateien zu sehen.
tour-replay-title = Tour wiederholen
tour-replay = Drücke jederzeit ?, um diese Tour noch einmal zu sehen. Viel Spaß mit Rustium Downloader!
# Buttons on the cards (each tooltip says the same).
tour-start = Tour starten
tour-finish = Fertig
tour-next = Weiter
tour-not-now = Nicht jetzt
tour-skip = Tour überspringen
tour-back = Zurück

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Übersicht
# Under the title while nothing downloads.
dash-summary-idle = Gerade wird nichts heruntergeladen
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $count } lädt mit { $speed }
       *[other] { $count } laden mit { $speed }
    }
# Button that opens the speed test.
dash-speed-test = Speedtest

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Gesamtfortschritt
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = Noch { $time }
dash-progress-working-out-size = Größe wird berechnet
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = Wartet auf Daten
dash-progress-all-finished = Alles ist fertig
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = Nichts mehr herunterzuladen
dash-progress-nothing-running = Nichts läuft
# "it" is the glass ball.
dash-progress-start-hint = Starte einen Download

## Dashboard card: live speed.

dash-speed-title = Geschwindigkeit
# Under the title: what the chart covers.
dash-speed-span = Letzte 3 Minuten
# Above the live download and upload speeds.
dash-speed-download = Download
dash-speed-upload = Upload

## Dashboard card: downloaded over time.

dash-history-title = Heruntergeladen im Verlauf
# Buttons that pick what the chart covers.
dash-range-24h = 24 Stunden
dash-range-7d = 7 Tage
# Tooltips on those buttons.
dash-range-24h-tip = Letzte 24 Stunden
dash-range-7d-tip = Letzte 7 Tage
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = { $size } in 24 Stunden
dash-history-total-7d = { $size } in 7 Tagen

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Ergebnisse
# Under the number of finished downloads.
dash-results-finished = Fertig
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = Probleme
dash-results-none-finished = Noch nichts fertig
dash-results-none-stuck = Nichts blockiert
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } braucht Aufmerksamkeit
       *[other] { $count } brauchen Aufmerksamkeit
    }

## Dashboard card: downloaded and left.

dash-left-title = Heruntergeladen und offen
# Under the amount on disk.
dash-left-downloaded = Geladen
# Under the amount still to come.
dash-left-to-go = Noch offen
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = Noch { $time }
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } pausiert
       *[other] { $count } pausiert
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Pro Tag hinzugefügt
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Torrents

## Dashboard card: the hours grid.

dash-busy-title = Wann du herunterlädst
dash-busy-note = Hellere Stunden: mehr Daten

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Tempo der letzten 10 Minuten
dash-ridges-empty = Die Kurven entstehen, während etwas lädt
dash-ridges-note = Höher heißt mehr Zeit bei diesem Tempo

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = Herkunft
dash-sources-empty = Websites erscheinen hier
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Torrent-Peers
dash-networks-title = Nach Netzwerk
dash-networks-empty = Kein Netzwerk gefunden
dash-biggest-title = Größte Downloads

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Heute
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = In { $time }
tile-week = Letzte 7 Tage
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] An { $count } Tag
       *[other] An { $count } Tagen
    }
tile-average = Durchschnitt
tile-average-note = Nur aktive Zeit
tile-peak = Spitzentempo
tile-peak-note = Bestwert heute
tile-time-left = Restzeit
# Stands in for the number when there is none.
tile-none = Keine
tile-left-idle = Nichts läuft
# { $count } downloads are running.
tile-left-running =
    { $count ->
        [one] { $count } läuft
       *[other] { $count } laufen
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } läuft
       *[other] { $running } laufen
    }, { $waiting ->
        [one] { $waiting } wartet
       *[other] { $waiting } warten
    }
# Time saved by downloading each file over several connections at once.
tile-saved = Max. gespart
tile-saved-note = Durch Aufteilen
tile-connections = Verbindungen
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = Je { $speed }
tile-connections-none = Keine offen
tile-peers = Torrent-Peers
tile-peers-none = Kein Torrent aktiv
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] In { $count } Torrent
       *[other] In { $count } Torrents
    }
tile-uploaded = Upload heute
tile-uploaded-note = An Torrent-Peers
# Uploaded against downloaded, such as "0.25".
tile-ratio = Rückgabe
tile-ratio-note = Je 1 geladen
# The number is a time of day, such as "14:00".
tile-busiest = Spitzenstunde
# Under "None" when nothing was downloaded.
tile-busiest-none = In 24 Stunden
tile-added = Heute neu
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] { $count } in der Liste
       *[other] { $count } in der Liste
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Jetzt
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = Vor { $time }
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Nichts hinzugefügt
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } Download
       *[other] { $count } Downloads
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Start
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $speed }  bei { $time }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = Tempoverlauf
history-hint = Klicken für Diagramm
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = Bis zu { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = Spitze
# { $time } such as "4 min".
history-ran = Dauer { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Streamen
details-stream-photos = Fotos streamen
details-stream-tip = Über WLAN auf Fernseher oder Handy ansehen
details-close-tip = Details schließen
# Tabs.
details-tab-overview = Überblick
details-tab-flow = Datenfluss
details-tab-files = Dateien
details-tab-trackers = Tracker
# The download's state, beside its name.
details-state-queued = In der Warteschlange
details-state-connecting = Verbindet
details-state-downloading = Lädt herunter
details-state-paused = Pausiert
details-state-finished = Fertig
details-state-failed = Mit Fehler gestoppt
# Key under the strip that shows which parts of the file are done.
details-legend-done = Fertig
details-legend-arriving = Lädt gerade
details-legend-missing = Fehlt
details-legend-not-yet = Noch nicht
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $count } Teil zu je { $size }
       *[other] { $count } Teile zu je { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] Aufgeteilt auf { $count } Verbindung
       *[other] Aufgeteilt auf { $count } Verbindungen
    }
details-map-resumable = Lässt sich pausieren und fortsetzen
# Said in place of the strip.
details-map-no-size = Der Server hat die Dateigröße nicht genannt, daher gibt es keine Teilekarte.
details-map-waiting = Die Teilekarte erscheint, sobald Daten ankommen.
details-map-idle = Die Teilekarte erscheint, sobald dieser Download läuft.
# Labels over the numbers under the strip.
details-downloaded = Heruntergeladen
details-download-speed = Download-Tempo
details-upload-speed = Upload-Tempo
details-speed = Tempo
details-time-left = Restzeit
details-peers = Peers
details-seeds = Seeds
details-peers-found = Gefundene Peers
details-uploaded = Hochgeladen
details-connections = Verbindungen
details-networks = Netzwerke
# The web server the file comes from.
details-server = Server
details-resume = Pausieren und fortsetzen
# When the download was added.
details-added = Hinzugefügt
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (Limit { $limit })
details-checking = Dateien werden geprüft
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } verbunden
       *[other] { $count } verbunden
    }
# Under "Pause and resume".
details-supported = Unterstützt
details-not-supported = Nicht unterstützt
# Under "Added".
details-added-now = Gerade eben
details-added-minutes =
    { $count ->
        [one] Vor { $count } Minute
       *[other] Vor { $count } Minuten
    }
details-added-hours =
    { $count ->
        [one] Vor { $count } Stunde
       *[other] Vor { $count } Stunden
    }
details-added-days =
    { $count ->
        [one] Vor { $count } Tag
       *[other] Vor { $count } Tagen
    }
details-files-empty = Die Dateiliste kommt mit den Torrent-Details von anderen Peers.
details-trackers-empty = Dieser Torrent nennt keine Tracker, daher findet Rustium Downloader Peers stattdessen über das DHT-Netzwerk.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Netzwerke
flow-caption-connections = Verbindungen
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] offen
       *[other] offen
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] genutzt
       *[other] genutzt
    }
flow-caption-file = Datei
flow-caption-files = Dateien
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = von { $size }
flow-caption-peers = Peers
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] verbunden
       *[other] verbunden
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] hat Daten gesendet
       *[other] haben Daten gesendet
    }
flow-caption-pieces = Teile
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = von { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Verbindung { $number }
flow-earlier-connections = Frühere Verbindungen
flow-other-connections = Weitere Verbindungen
# Peers grouped together after the busiest few.
flow-other-peers = Weitere Peers
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] { $count } weitere Datei
       *[other] { $count } weitere Dateien
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Teile
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Sendet
flow-sent = Gesendet
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } Peer
       *[other] { $figure } · { $count } Peers
    }
flow-nothing-received = Noch nichts von Peers empfangen
flow-nothing-sent = Noch nichts an andere Peers gesendet
# Said in place of the picture.
flow-empty-torrent = Der Datenfluss erscheint, sobald Peers Daten senden.
flow-empty-web = Der Datenfluss erscheint, sobald Daten ankommen.
flow-empty-video = Video-Downloads nutzen ein Netzwerk, daher gibt es keine Aufteilung zu zeigen.
flow-empty-idle = Der Datenfluss erscheint, während dieser Download läuft.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Einstellungen für Rustium Downloader
# The title at the top of the Settings window.
settings-title = Einstellungen
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Version { $version }
settings-section-general = Allgemein
settings-section-downloads = Downloads
settings-section-networks = Netzwerke
settings-section-browser = Browser
settings-section-video-sites = Videoseiten
settings-section-torrents = Torrents
settings-section-sharing = Fernseher und Handy
settings-section-shortcuts = Tastenkürzel
settings-section-help = Hilfe und Tour
settings-section-updates = Updates
settings-section-about = Über
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Tastenkürzel suchen
# Row title, shared by the torrent port and the home sharing port.
settings-port = Port

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Ändern
# Tooltip of the Change button.
settings-folder-change-tip = Anderen Ordner wählen
# Tooltip of the folder icon button.
settings-folder-open-tip = Diesen Ordner öffnen
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Wieder den Hauptordner nutzen
# Button in the system's folder picker.
settings-folder-pick = Diesen Ordner nutzen

## Settings > General

settings-general-line = Wie Rustium Downloader startet, schließt und dich auf dem Laufenden hält
# Card title.
settings-general-starting = Starten und Beenden
# Switch on a Mac.
settings-general-start-mac = Mit dem Mac starten
# Switch on Windows.
settings-general-start-computer = Mit dem Computer starten
settings-general-start-note = Startet beim Anmelden still im Hintergrund, damit Downloads weiterlaufen
settings-general-tray = Im Infobereich bleiben
settings-general-tray-note = Wenn du das Fenster schließt, laufen die App und ihre Downloads weiter
# Card title.
settings-general-notifications = Benachrichtigungen
settings-general-notify = Benachrichtigen, wenn ein Download fertig ist
settings-general-notify-note = Ein kurzer Hinweis in der Ecke des Fensters
settings-general-language = Sprache
settings-general-language-note = Die Texte in der App

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] Download abgeschlossen
       *[other] { $count } Downloads abgeschlossen
    }

## Settings > Downloads

settings-downloads-line = Wo fertige Dateien gespeichert werden und wie intensiv Rustium lädt
# Card title.
settings-downloads-where = Speicherort
settings-downloads-main = Hauptordner
settings-downloads-main-note = Alles landet hier, außer Dateitypen mit eigenem Ordner
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Wie der Hauptordner
# Card title.
settings-downloads-speed = Tempo und Ausdauer
# How many downloads run at the same time.
settings-downloads-at-once = Gleichzeitige Downloads
settings-downloads-at-once-note = Die übrigen warten in der Warteschlange, bis sie dran sind
settings-downloads-connections = Verbindungen pro Netzwerk
settings-downloads-connections-note = So viele öffnet jeder Web-Download auf jedem eingeschalteten Netzwerk
settings-downloads-retries = Wiederholungen
settings-downloads-retries-note = Wie oft eine abgebrochene Verbindung es erneut versucht, bevor sie aufgibt
settings-downloads-apply-note = Änderungen gelten sofort. Laufende Downloads übernehmen neue Verbindungszahlen innerhalb weniger Sekunden.

## Settings > Video sites (only in editions with video sites)

settings-video-line = Für Links von YouTube, Instagram, Facebook, TikTok und X
# Card title.
settings-video-saving = Videos speichern
settings-video-folder = Ordner
settings-video-folder-own = Videos von Websites landen hier
settings-video-folder-same = Wie der Ordner für Videos
settings-video-quality = Qualität
settings-video-quality-note = Gilt, wenn ein Link mehrere anbietet. Für einzelne Videos kannst du trotzdem eine andere wählen
settings-video-rights = Lade nur herunter, was du behalten darfst. Manche Websites erlauben in ihren Nutzungsbedingungen keine Downloads.

## Settings > Networks

settings-networks-line = Rustium kann eine Datei über alle deine Verbindungen gleichzeitig laden
# Card title.
settings-networks-all = Alle Netzwerke gleichzeitig
# Switch.
settings-networks-combine = Netzwerke kombinieren
settings-networks-combine-note = Teilt jeden Web-Download gleichzeitig auf WLAN, Ethernet und ein verbundenes Handy auf
# Row title, before a choice of networks.
settings-networks-only = Nur nutzen
settings-networks-only-note = Downloads laufen nur über dieses Netzwerk
# Card title.
settings-networks-yours = Deine Netzwerke
settings-networks-none = Noch keine Netzwerke gefunden. Downloads nutzen die übliche Verbindung dieses Computers.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } übertragen
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count } Download läuft
       *[other] { $ip }  ·  { $count } Downloads laufen
    }
settings-networks-last-on = Das letzte eingeschaltete Netzwerk bleibt immer an, damit Downloads einen Weg nach draußen haben. Torrents nutzen die übliche Route des Computers.

## Settings > Browser

settings-browser-line = Klicke mit der rechten Maustaste auf einen Link und wähle „Mit Rustium Downloader herunterladen“
# Card title.
settings-browser-card = Erweiterung in jedem Browser
# A browser's state.
settings-browser-connected = Verbunden
settings-browser-not-connected = Nicht verbunden
settings-browser-not-installed = Nicht auf diesem Computer
# The extension worked in this browser before and something broke since.
settings-browser-broken = Funktioniert nicht
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } erreicht Rustium Downloader nicht mehr.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Demnächst
settings-browser-firefox-note = Firefox nimmt nur Add-ons auf, die Mozilla geprüft hat. Unseres ist unterwegs.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Verbinden
settings-browser-connect-tip = { $browser } einrichten und die Erweiterung hinzufügen
settings-browser-reinstall = Neu installieren
settings-browser-reinstall-tip = { $browser } neu einrichten und die Erweiterung erneut hinzufügen
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Ein anderer Browser auf Chromium-Basis
settings-browser-other-note = Füge die Erweiterung von Hand hinzu. Das klappt in den meisten.
settings-browser-get-file = Erweiterungsdatei holen
settings-browser-get-file-tip = Die Erweiterung speichern und sehen, wie du sie hinzufügst
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Rechtsklick auf Dateien
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Erneut hinzufügen
settings-browser-privacy = Die Erweiterung gibt Links direkt an die App auf diesem Computer weiter. Sie öffnet keinen Netzwerkport und sendet nichts woandershin.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Erweiterung zu { $browser } hinzufügen
ext-steps-title-other = Erweiterung zu deinem Browser hinzufügen
ext-steps-open = Öffne in { $browser } die Seite { $page }.
ext-steps-open-other = Öffne die Erweiterungsseite deines Browsers. In den meisten Browsern ist das { $page }.
ext-steps-open-button = Seite öffnen
ext-steps-open-tip = { $page } in { $browser } öffnen
ext-steps-developer = Schalte den Entwicklermodus ein.
ext-steps-load = Wähle „Entpackte Erweiterung laden“ und dann diesen Ordner:
ext-steps-show-folder = Ordner anzeigen
ext-steps-show-folder-tip = Den Ordner mit der Erweiterung öffnen
ext-steps-done = Komm dann hierher zurück: { $browser } zeigt „Verbunden“, sobald die Erweiterung drin ist.
ext-steps-done-other = Klicke dann in deinem Browser auf die Schaltfläche der Erweiterung: Sie zeigt „Verbunden“, sobald sie Rustium Downloader erreicht.
ext-steps-github = Dieselbe Erweiterung liegt jedem Release auf GitHub bei, mit ihrer SHA-256-Prüfsumme.
ext-steps-github-button = Release-Seite
ext-steps-github-tip = Die Release-Seite auf GitHub öffnen
# { $error } is the computer's own reason, in English.
ext-save-failed = Die Erweiterung konnte nicht gespeichert werden: { $error }
ext-open-failed = { $browser } konnte nicht geöffnet werden: { $error }

## Settings > Torrents

settings-torrents-line = Magnet-Links und .torrent-Dateien
# Card title.
settings-torrents-peers = Peers finden
# Switch.
settings-torrents-incoming = Eingehende Verbindungen erlauben
settings-torrents-incoming-note = Hilft Torrents mit wenigen Peers. Dein Computer fragt eventuell, ob du das im Netzwerk erlauben willst
# Note under the port.
settings-torrents-later = Gilt beim nächsten Start von Rustium Downloader
settings-torrents-dht = DHT
settings-torrents-dht-note = Findet Peers ohne Tracker. Gilt beim nächsten Start von Rustium Downloader
# Card title.
settings-torrents-seeding = Hochladen nach dem Download
settings-torrents-seeding-note = Rustium verlässt den Schwarm, sobald ein Torrent fertig ist. Diese Limits werden jetzt gespeichert und greifen, sobald das Hochladen nach dem Download eingebaut ist.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Weiter hochladen, bis zurückgegeben wurde
settings-torrents-ratio-none = Sofort aufhören
settings-torrents-ratio-half = Die Hälfte
settings-torrents-ratio-all = Alles
settings-torrents-ratio-twice = Das Doppelte
# Row title; the choices below are times.
settings-torrents-time = Oder höchstens
settings-torrents-time-none = Kein Limit
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } Stunde
       *[other] { $count } Stunden
    }

## Settings > TV and phone

settings-sharing-line = Sieh dir deine Downloads in jedem Browser im selben WLAN an
# Card title.
settings-sharing-home = Freigabe im Heimnetz
settings-sharing-name = Name auf Fernsehern und Handys
settings-sharing-name-note = Leer lassen, um den Namen dieses Computers zu nutzen
settings-sharing-port-note = Ist er belegt, probiert Rustium die nächsten
settings-sharing-apply = Änderungen gelten, wenn du die Freigabe das nächste Mal startest.
# Card title.
settings-sharing-privacy = Datenschutz im WLAN
settings-sharing-privacy-note = Solange die Freigabe an ist, kann jeder im selben WLAN die Dateien öffnen, die du freigegeben hast, und nur diese. Gib zu Hause oder bei der Arbeit frei und beende die Freigabe in öffentlichen WLANs. Nichts verlässt dein Netzwerk.

## Settings > Help and tour

settings-help-line = Kurze Anleitungen zu jedem Teil von Rustium Downloader
settings-help-tour = Die geführte Tour
settings-help-tour-note = Zeigt dir nacheinander jeden Teil des Hauptfensters
# Button.
settings-help-tour-button = Tour starten
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = Ein einminütiger Rundgang durch das Hauptfenster  { $key }
# Button above a guide.
settings-help-back = Alle Anleitungen
settings-help-back-tip = Zurück zur Liste der Anleitungen
# Settings > Help: a card for when something goes wrong.
settings-help-report = Etwas schiefgelaufen?
settings-help-report-note = Kopiere einen Bericht darüber, was die App zuletzt gemacht hat, und füge ihn in eine E-Mail oder Nachricht ein. Er enthält Seiten und Geschwindigkeiten, nie vollständige Links, Dateinamen oder Ordner.
# Button.
settings-help-report-button = Bericht kopieren
# The button's label for a moment after it is pressed.
settings-help-report-copied = Kopiert
# Tooltip of the button.
settings-help-report-tip = Legt den Bericht in die Zwischenablage. Von selbst wird nichts gesendet.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = Download hinzufügen
help-add-line = Links, eingefügte Links und hineingezogene Dateien
help-add-step-1 = Kopiere irgendwo einen Download-Link und drücke dann in der App Ctrl+V. Der Download startet sofort.
help-add-step-2 = Oder klicke auf die Kachel + (Ctrl+N), füge den Link ein und klicke auf Herunterladen.
help-add-step-3 = Ziehe .torrent-Dateien auf das Fenster oder öffne sie mit Ctrl+O.
help-add-step-4 = Fertige Dateien landen in deinem Download-Ordner. Unter Einstellungen > Downloads kannst du jedem Dateityp einen eigenen Ordner geben.
help-pause-title = Pausieren, fortsetzen und erneut versuchen
help-pause-line = Downloads machen dort weiter, wo sie aufgehört haben
help-pause-step-1 = Pausiere einen Download mit seiner Pause-Schaltfläche oder drücke Ctrl+P, während der Zeiger darauf steht.
help-pause-step-2 = Alle pausieren (Ctrl+Shift+P) und Alle fortsetzen (Ctrl+Shift+R) findest du in der Titelleiste.
help-pause-step-3 = Ein fehlgeschlagener Download zeigt eine Schaltfläche für einen neuen Versuch. Du kannst Rustium jederzeit schließen: Unfertige Downloads kommen pausiert zurück.
help-networks-title = Alle Netzwerke gleichzeitig
help-networks-line = WLAN, Ethernet und ein Handy für eine Datei
help-networks-step-1 = Verbinde ein zweites Netzwerk: Ethernet oder dein Handy per USB-Tethering.
help-networks-step-2 = Rustium findet es innerhalb weniger Sekunden und verteilt jeden Web-Download auf alle.
help-networks-step-3 = Schalte ein Netzwerk in der Seitenleiste aus oder schalte Netzwerke kombinieren unter Einstellungen > Netzwerke aus, um nur eins zu nutzen.
help-networks-step-4 = Die Statusleiste zeigt Farbe und Tempo jedes Netzwerks.
help-tv-title = Auf Fernseher oder Handy ansehen
help-tv-line = Fertige Videos, Songs und Fotos streamen
help-tv-step-1 = Klicke auf die Kachel TV (Ctrl+T). Die Liste zeigt, was sich streamen lässt.
help-tv-step-2 = Hake ein Video, einen Song oder bis zu 20 Fotos an und klicke auf Streamen starten.
help-tv-step-3 = Scanne den QR-Code mit deinem Handy oder öffne die Adresse im Browser deines Fernsehers. Beide müssen im selben WLAN sein.
help-tv-step-4 = Klicke noch einmal auf die Kachel TV, um die Freigabe zu beenden.
help-torrents-title = Torrents
help-torrents-line = Magnet-Links und .torrent-Dateien
help-torrents-step-1 = Füge einen Magnet-Link wie jeden anderen Link ein oder öffne eine .torrent-Datei.
help-torrents-step-2 = Klicke mit der rechten Maustaste auf einen Torrent, um ihn neu mit seinen Peers zu verbinden, seine Daten erneut zu prüfen oder seinen Start zu erzwingen.
help-torrents-step-3 = Der Detailbereich zeigt seine Peers, Dateien und Tracker.
help-limits-title = Tempolimits
help-limits-line = Lass Platz für alles andere
help-limits-step-1 = Klicke in der Statusleiste auf Tempolimits (Ctrl+L), um alle Downloads und Uploads zu begrenzen.
help-limits-step-2 = Klicke mit der rechten Maustaste auf einen Download, um ihm ein eigenes Limit zu geben oder zu ändern, wie viele Verbindungen er nutzt.
help-dashboard-title = Die Übersicht
help-dashboard-line = Wie viel, wie schnell und woher
help-dashboard-step-1 = Öffne sie oben in der Seitenleiste (Ctrl+0).
help-dashboard-step-2 = Sieh dir den Gesamtfortschritt, das Tempo der letzten Minuten und deine Downloads nach Tag oder Stunde an.
help-extension-title = Die Browsererweiterung
help-extension-line = Rechtsklick auf einen Link in deinem Browser
help-extension-step-1 = Klicke unter Einstellungen > Browser neben deinem Browser auf Verbinden.
help-extension-step-2 = Klicke mit der rechten Maustaste auf einen Link, ein Bild oder ein Video und wähle „Mit Rustium Downloader herunterladen“.
help-extension-step-3 = Wenn ein Browser nicht mehr funktioniert, klicke dort auf Neu installieren.
help-video-title = Videos von Websites
help-video-line = YouTube, Instagram, Facebook, TikTok und X
help-video-step-1 = Kopiere den Link der Seite und füge ihn in Rustium ein.
help-video-step-2 = Wähle eine Qualität oder nur Audio. Unter Einstellungen > Videoseiten legst du die übliche Wahl fest.
help-video-step-3 = Bei einer Playlist hakst du die gewünschten Videos an.
help-keys-title = Tastenkürzel
help-keys-line = Alle Tasten und wo du sie findest
help-keys-step-1 = Zeige auf eine Schaltfläche, um zu sehen, was sie tut und welche Taste dazugehört.
help-keys-step-2 = Drücke Ctrl+/ für die vollständige Liste oder öffne Einstellungen > Tastenkürzel und durchsuche sie.

## Settings > Updates

updates-line = Neue Versionen stammen aus den Releases von Rustium Downloader auf GitHub
# Before the version number, such as "This version 0.1.0".
updates-this-version = Diese Version
updates-not-checked = Noch nicht geprüft
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Zuletzt heute um { $time } geprüft
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Zuletzt am { $date } geprüft
updates-checked-earlier = Zuletzt vor einer Weile geprüft
# While it asks GitHub.
updates-checking = Wird geprüft
updates-latest = Du hast die neueste Version
# { $version } is the new version, such as "0.2.0".
updates-newer = Version { $version } ist da
# Button.
updates-get = Herunterladen
updates-get-tip = Öffnet die Release-Seite
# Button.
updates-check-now = Jetzt prüfen
updates-check-now-tip = Bei GitHub nach der neuesten Version fragen
# Switch.
updates-automatic = Automatisch prüfen
updates-automatic-note = Einmal am Tag beim Start von Rustium Downloader. Es wird nichts über dich gesendet
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = Eine neue Version ist da
# { $version } is the new version, such as "0.2.0".
updates-ready = Version { $version } ist bereit. Du findest sie unter Einstellungen, Updates.
# When a check fails.
updates-error-unreadable = GitHub hat eine Antwort gesendet, die Rustium nicht lesen konnte
updates-error-no-curl = Auf diesem Computer fehlt curl für die Prüfung
updates-error-none-published = Es ist noch kein Release veröffentlicht
updates-error-unreachable = Rustium konnte GitHub nicht erreichen. Prüfe die Verbindung und versuche es erneut

## Settings > About

about-tagline = Ein kostenloser Open-Source-Downloadmanager für Mac und Windows, entwickelt in Rust
# Card title.
about-this-build = Dieser Build
about-version = Version
# The day this copy was built.
about-built = Erstellt
about-commit = Commit
# When the build has no commit.
about-not-recorded = Nicht erfasst
about-licence = Lizenz
about-licence-note = Frei zu nutzen, zu ändern und weiterzugeben
about-open-source = Open-Source-Bestandteile
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } Crate, jeweils unter eigener Lizenz
       *[other] { $count } Crates, jeweils unter eigener Lizenz
    }
# Buttons that open and close the list of open-source parts.
about-show = Anzeigen
about-hide = Ausblenden
about-notices-tip = Hinweise zu Drittanbietern
# Card title.
about-find-us = So findest du uns
about-website = Website
about-source = Quellcode und Issues
# Label beside "Rustium Browser".
about-coming-soon = Demnächst
about-browser-note = Die nächste App der Familie. Bleib auf rustium.app dran.
about-support-title = Rustium unterstützen
about-support-note = Rustium Downloader ist kostenlos. Eine Spende hilft, dass es so bleibt
# Button.
about-support = Unterstützen

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = Was als Nächstes kommt
about-coming-01 = Warteschlangen und Zeitplan: nachts starten, zu einer festen Zeit stoppen, danach herunterfahren
about-coming-02 = Ein Link-Sammler, der alle Links einer Seite einsammelt
about-coming-03 = Prüfsummen, die zeigen, dass eine fertige Datei intakt ist
about-coming-04 = Ein kleines Fenster, das beim Arbeiten im Vordergrund bleibt
about-coming-05 = Regeln pro Website: Header, Cookies und ein Proxy
about-coming-06 = Deine Liste aus anderen Downloadmanagern übernehmen
about-coming-07 = Alle Netzwerke gleichzeitig auf dem Mac
about-coming-08 = Mehr Sprachen
about-coming-09 = Eine Befehlszeile und eine lokale API für Skripte und Assistenten
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = Beste
prefs-quality-audio-only = Nur Audio

## The speed test page.

speed-title = Speedtest
speed-subtitle = Wie schnell deine Netzwerke wirklich sind
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = Download
speed-stage-upload = Upload
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = Am schnellsten: { $name }
speed-choose-then-start = Wähle, wie getestet wird, dann starte
speed-press-start = Klicke auf Starten, um zu messen
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed } für Downloads
speed-caption-uploads = { $speed } für Uploads
speed-caption-idle = Ping, Download und Upload, Netzwerk für Netzwerk
# Buttons and their tooltips.
speed-stop = Stoppen
speed-stop-tip = Test stoppen
speed-start = Starten
speed-test-again = Erneut testen
speed-start-tip = Speedtest starten
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = Der Test über mobile Daten verbraucht bis zu { $mb } MB deines Datenvolumens.
# The two ways to test, each a title with a line under it.
speed-mode-every = Jedes Netzwerk
speed-mode-every-sub = Einzeln, dann alle zusammen
speed-mode-one = Ein Netzwerk
speed-mode-one-sub = Wähle eins aus
# Title of the card for all networks at once.
speed-all-together = Alle zusammen
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent } %
speed-gain-note = mehr als das schnellste allein
speed-failed = Der Speedtest-Server war in diesem Netzwerk nicht erreichbar
# Labels over each figure in a network's card.
speed-result-download = Download
speed-result-upload = Upload
speed-result-ping = Ping
speed-result-for-downloads = Für Downloads
# In place of a figure that is not there yet.
speed-measuring = Wird gemessen
speed-not-measured = Nicht gemessen
speed-waiting = Wartet
# Button that makes the share picture, and its tooltip.
speed-share = Ergebnis teilen
speed-share-tip = Bild für soziale Medien erstellen: gespeichert und zum Einfügen kopiert
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = In { $folder } gespeichert und kopiert
speed-show-in-folder = Im Ordner anzeigen
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Gemessen mit den Speedtest-Servern von Cloudflare. Laufende Downloads nutzen die Netzwerke gleichzeitig mit dem Test.
speed-footnote = Gemessen mit den Speedtest-Servern von Cloudflare. Die Ergebnisse hängen vom Computer, seinen Netzwerken und der Tageszeit ab.

## The speed test's share picture: notifications once it is made.

picture-ready = Dein Speedtest-Bild ist fertig
picture-copied = Auch kopiert: Füge es in einen Beitrag oder Chat ein.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = Es konnte nicht kopiert werden ({ $error }). Öffne es aus dem Ordner, um es zu posten.
picture-failed = Das Bild konnte nicht erstellt werden

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Ein anderes Programm nutzt die Zwischenablage
clip-not-cleared = Die Zwischenablage konnte nicht geleert werden
clip-no-memory = Nicht genug Speicher für das Bild
clip-not-taken = Die Zwischenablage hat das Bild nicht angenommen

## The speed limits dialog.

limits-title = Tempolimits
# In place of a file name when the limits are for everything.
limits-all-downloads = Alle Downloads zusammen
limits-download = Download
limits-upload = Upload
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = Kilobyte pro Sekunde
limits-unit-mb-tip = Megabyte pro Sekunde
# { $note } is one of the three limits-note messages below.
limits-help = 0 heißt kein Limit. Nutze die Pfeile, die Pfeiltasten oder das Mausrad. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = Ein Torrent hat keine Aufteilung zum Wählen: Er holt Teile von jedem Peer, den er findet, bis zu 128 gleichzeitig. Seine Limits können nicht unter { $least } liegen.
limits-note-web = Alle Verbindungen dieses Downloads bleiben zusammen unter diesem Limit.
limits-note-all = Web-Downloads und Torrents bleiben zusammen unter einem Download-Limit. Das Upload-Limit gilt für Torrents, die beim Herunterladen hochladen, was sie schon haben.
limits-connections = Verbindungen
# Button: the app picks the number of connections.
limits-connections-auto = Auto
limits-connections-auto-tip = Rustium wählen lassen
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] { $count } Verbindung für diesen Download
       *[other] { $count } Verbindungen für diesen Download
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] Wie viele Teile der Datei gleichzeitig geladen werden. Auto nutzt { $count } pro Netzwerk.
       *[other] Wie viele Teile der Datei gleichzeitig geladen werden. Auto nutzt { $count } pro Netzwerk.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = Kein Limit
limits-no-limit-tip = Beide Limits aufheben, dann auf Übernehmen klicken
# Buttons; each is also its own tooltip.
limits-cancel = Abbrechen
limits-apply = Übernehmen

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium auf deinem Fernseher
tv-open-address = Öffne diese Adresse im Browser auf deinem Fernseher, Handy oder Laptop. Das Gerät muss im selben WLAN sein wie dieser Computer.
tv-files-shared =
    { $count ->
        [one] { $count } Datei ist freigegeben.
       *[other] { $count } Dateien sind freigegeben.
    }
tv-stop-sharing = Freigabe beenden
tv-stop-sharing-tip = Freigabe in deinem WLAN beenden
tv-choose-files = Dateien auswählen
tv-choose-files-tip = Auswählen, was freigegeben wird
# Button; also its own tooltip.
tv-done = Fertig

## Watch on your TV or phone: the address of one shared file.

home-title = Auf Fernseher oder Handy ansehen
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Scanne mit deinem Handy oder öffne diese Adresse in einem Browser im selben WLAN, um { $title } als Diashow anzusehen.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = Scanne mit deinem Handy oder öffne diese Adresse in einem Browser im selben WLAN, um „{ $title }“ abzuspielen.
# { $title } is what plays, such as "4 files".
home-scan-in-order = Scanne mit deinem Handy oder öffne diese Adresse in einem Browser im selben WLAN, um { $title } in der gewählten Reihenfolge abzuspielen.
home-tvs = Fernseher in deinem Netzwerk
home-play-on-tv = Am Fernseher abspielen
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = Auf { $name } abspielen
home-play-started = Es sollte gleich auf dem Fernseher starten.
home-play-failed = Der Fernseher hat es nicht angenommen

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Noch nichts ausgewählt
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } Datei ausgewählt, läuft in dieser Reihenfolge
       *[other] { $count } Dateien ausgewählt, laufen in dieser Reihenfolge
    }
stream-selected-video = 1 Video ausgewählt
stream-selected-song = 1 Song ausgewählt
stream-selected-file = 1 Datei ausgewählt
stream-selected-photos =
    { $count ->
        [one] { $count } Foto ausgewählt
       *[other] { $count } Fotos ausgewählt
    }
# The Stream button, with what it will stream.
stream-start = Streamen
stream-start-video = Video streamen
stream-start-song = Song streamen
stream-start-file = Datei streamen
stream-start-photos =
    { $count ->
        [one] { $count } Foto streamen
       *[other] { $count } Fotos streamen
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] { $count } Datei streamen
       *[other] { $count } Dateien streamen
    }
stream-start-tip = Streamen starten
stream-cancel = Abbrechen
stream-cancel-tip = Streammodus verlassen
# Notification titles.
stream-share-failed = Freigabe konnte nicht gestartet werden
# { $name } is a file name.
stream-share-file-failed = Freigabe von { $name } fehlgeschlagen
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }

## The Add dialog's video part.

video-look-for = Auf dieser Seite nach einem Video suchen
video-look-for-tip = yt-dlp fragen, ob diese Seite ein Video enthält, das es herunterladen kann
video-looking = Video wird gesucht
video-try-again = Erneut versuchen
video-try-again-tip = Link erneut abfragen
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } Video
       *[other] { $count } Videos
    }
video-live = Livestreams lassen sich noch nicht herunterladen.
video-needs-sign-in = { $site } verlangt für dieses Video eine Anmeldung. Wähle unten unter Anmeldung den Browser, in dem du die Seite nutzt, und versuche es erneut.
video-setup-needed = Video-Downloads brauchen ein paar kostenlose Hilfsprogramme (yt-dlp und seine Werkzeuge), einmalig geladen: { $size }. Jede Datei wird vor der Nutzung geprüft.
video-setup-get = Video-Werkzeuge holen
video-setup-tip = Jetzt laden und jede Datei mit ihrer veröffentlichten Prüfsumme abgleichen
video-setup-running = Video-Werkzeuge werden geladen
video-setup-progress = { $done } von { $total }
video-setup-starting = Wird gestartet
video-setup-failed = Die Video-Werkzeuge ließen sich nicht einrichten: { $reason }
video-setup-first = Hol zuerst die Video-Werkzeuge, dann füge das Video hinzu.
video-setup-first-title = Erst ein Schritt
# Labels in front of each row of choices.
video-quality = Qualität
video-sound-only = Nur Ton
video-subtitles = Untertitel
video-sign-in = Anmeldung
# The first quality button; the others are "1080p" and the like.
video-quality-best = Beste
video-quality-best-tip = Das beste Bild und der beste Ton, die es gibt
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] Höchstens { $count } Bildzeile
       *[other] Höchstens { $count } Bildzeilen
    }
video-quality-unreachable-tip = So scharf ist dieses Video nicht
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = Braucht ffmpeg, das fehlt. Der Ton bleibt so, wie die Website ihn liefert
video-mp3-tip = Nur Ton, als mp3-Datei
video-m4a-tip = Nur Ton, als m4a-Datei (ohne Qualitätsverlust)
# Subtitle choice: none.
video-subtitles-off = Aus
video-subtitles-off-tip = Keine Untertitel
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Von der Spracherkennung der Website erstellt
video-subtitles-file-tip = In die Videodatei eingebettet
# The subtitle choice for a playlist.
video-subtitles-english = Englisch, falls vorhanden
# Sign-in choice: no browser.
video-sign-in-off = Aus
video-sign-in-tip = Für Videos, bei denen du angemeldet sein musst. Nutzt die Anmeldung dieses Browsers, nur auf diesem Computer gelesen. Aus, bis du einen Browser wählst.
# The playlist checklist.
video-select-all = Alle auswählen
video-select-all-tip = Alle Videos der Liste anhaken oder abwählen
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $count } von { $total } ausgewählt
       *[other] { $count } von { $total } ausgewählt
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (nicht herunterladbar)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = Ein Netzwerk
video-one-network-tip = Videoseiten signieren jeden Link für eine einzige Internetadresse, daher lädt ein Video über ein Netzwerk, nicht über alle.
video-no-ffmpeg = ffmpeg fehlt: nur Formate mit einer Datei
video-ytdlp-checking = Suche nach neuerem yt-dlp
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp auf { $version } aktualisiert
video-ytdlp-up-to-date = yt-dlp { $version }, aktuell
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = Update fehlgeschlagen: { $error }
video-check-update = Nach Update suchen
video-update-tip = Jetzt nach neuerem yt-dlp suchen. Websites ändern sich oft, daher wird auch einmal am Tag geprüft.
# Notifications: each title, then its text.
video-still-looking-title = Suche läuft noch
video-still-looking = Einen Moment, das Video wird gesucht.
video-cannot-download-title = Dieses Video kann nicht heruntergeladen werden
video-nothing-chosen-title = Nichts ausgewählt
video-nothing-chosen = Hake mindestens ein Video an.
video-add-failed-title = Ein Video konnte nicht hinzugefügt werden
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } Videolink wurde ausgelassen
       *[other] { $count } Videolinks wurden ausgelassen
    }
video-links-left-out = Videolinks öffnen sich einzeln, damit du für jeden die Qualität wählen kannst.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Browser
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = Die Browsererweiterung gibt Downloads und Videos an Rustium Downloader weiter. Wenn bei einem Browser „Reparatur nötig“ steht, klicke auf Reparieren.
integrations-no-browser = Kein unterstützter Browser gefunden. Rustium funktioniert mit Chrome, Edge, Brave, Opera, Vivaldi und Firefox.
integrations-get-extension = Erweiterung holen
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = Seite mit der Erweiterung für { $browser } öffnen
integrations-repair = Reparieren
integrations-repair-tip = { $browser } neu einrichten und die Verbindung testen
integrations-repaired-title = Repariert
integrations-repaired = { $browser } kann Rustium Downloader erreichen.
integrations-not-connected = { $browser } ist immer noch nicht verbunden
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader findet sich selbst nicht
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder-Schnellaktion
integrations-shell-explorer = Eintrag im Explorer-Kontextmenü
integrations-shell-finder-repair-tip = Finder-Schnellaktion erneut hinzufügen
integrations-shell-explorer-repair-tip = Eintrag im Explorer-Kontextmenü erneut hinzufügen
integrations-shell-ready = Bereit
integrations-shell-not-added = Nicht hinzugefügt
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Klicke mit der rechten Maustaste auf ein Video oder einen Song und wähle „{ $label }“.
integrations-shell-added-title = Hinzugefügt
integrations-shell-added = Klicke mit der rechten Maustaste auf ein Video oder einen Song, um es zu streamen.
# { $error } is the reason, from the system.
integrations-shell-failed = Die Einträge konnten nicht hinzugefügt werden ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Nichts zu streamen
integrations-file-gone = Diese Datei ist nicht mehr da.
integrations-share-failed = Freigabe konnte nicht gestartet werden
# { $name } is a file name.
integrations-share-file-failed = Freigabe von { $name } fehlgeschlagen

## Updates: the button in the status bar.

update-restart = Zum Aktualisieren neu starten
# { $version } is a version such as "0.5.0".
update-ready-tip = Version { $version } ist bereit: Neu starten, um sie zu installieren
update-available = Version { $version } ist da
update-available-tip = Release-Seite öffnen

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Dein Tempo teilen
# The two shapes of the picture, as on social apps.
picture-story = Story
picture-square = Quadrat
# Shown in place of the picture while it is drawn.
picture-making = Bild wird erstellt
picture-note = Im Ordner Bilder gespeichert und kopiert, bereit zum Einfügen in einen Beitrag.
# Button.
picture-save = Speichern und kopieren
# Button.
picture-cancel = Abbrechen
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Handy (mobile Daten)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Speedtest
# Above the big figure when every network was measured together.
card-all-networks = Alle Netzwerke zusammen
# Network names on the picture.
card-net-wifi = WLAN
card-net-ethernet = Ethernet
card-net-phone = Mobile Daten
card-net-other = Netzwerk
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = Alle zusammen

## Just ask: the command bar (Ctrl+K) with the orb, for typed and spoken commands.
## Just ask understands commands in English only. The commands people type are
## matched in English whatever the language; only the words the bar shows are here.


## Example commands, shown inside hints. Each is a command the user types, so it
## must stay the English command, word for word.

# A command the user types; keep it as the English command.
ask-example-pause-all = pause all
# A command the user types; keep it as the English command.
ask-example-what-is-left = what is left
# A command the user types; keep it as the English command.
ask-example-limit = limit to 2 MB/s
# A command the user types; keep it as the English command.
ask-example-cancel-movie = cancel the movie
# A command the user types; keep it as the English command.
ask-example-stream-movie = stream the movie to the TV

## The field and the orb.

# Placeholder in the empty field. { $example } is a command the user types, "pause all".
ask-placeholder = Gib einen Befehl auf Englisch ein, z. B. { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = Zum Sprechen klicken  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Hört zu
# Shown beside the orb while spoken words are turned into text.
ask-thinking = Wird erkannt

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Alle pausieren
ask-cmd-resume-all = Alle fortsetzen
ask-cmd-pause = { $name } pausieren
ask-cmd-resume = { $name } fortsetzen
ask-cmd-cancel = { $name } abbrechen
ask-cmd-finish-one = Wann ist { $name } fertig
ask-cmd-finish-all = Wann ist alles fertig
ask-cmd-left = Was ist noch offen
ask-cmd-download-copied = Herunterladen, was ich kopiert habe
ask-cmd-stream = { $name } auf den Fernseher streamen
ask-cmd-pick-stream = Auswählen, was auf Fernseher oder Handy läuft
ask-cmd-show-in-folder = { $name } im Ordner anzeigen
ask-cmd-open-folder = Download-Ordner öffnen
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Tempo auf { $speed } begrenzen
ask-cmd-no-limit = Tempolimit aufheben
ask-cmd-only-wifi = Nur WLAN nutzen
ask-cmd-every-network = Alle Netzwerke nutzen
ask-cmd-help = Was kann ich sagen
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = Dieser Download
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = Kein Befehl passt
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = Kein Befehl passt. Versuche „{ $first }“ oder „{ $second }“

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = Kein Download namens „{ $words }“ in der Liste
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Nenne auch ein Tempo, z. B. „{ $example }“
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Sag, welchen du abbrechen willst, z. B. „{ $example }“
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = Nicht sicher, was zu tun ist. Versuche „{ $first }“ oder „{ $second }“

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = Dieser Download ist nicht mehr in der Liste
ask-nothing-downloading = Gerade wird nichts heruntergeladen
ask-paused-count =
    { $count ->
        [one] { $count } Download pausiert
       *[other] { $count } Downloads pausiert
    }
ask-nothing-paused = Nichts ist pausiert
ask-resumed-count =
    { $count ->
        [one] { $count } Download fortgesetzt
       *[other] { $count } Downloads fortgesetzt
    }
ask-already-done = { $name } ist schon fertig
ask-already-paused = { $name } ist schon pausiert
ask-already-downloading = { $name } wird schon heruntergeladen
ask-paused-one = { $name } wurde pausiert
ask-resumed-one = { $name } wurde fortgesetzt
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } ist schon fertig. Entfernen geht über sein Menü
ask-cancelled = { $name } wurde abgebrochen
ask-finish-done = { $name } ist fertig
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } ist in etwa { $time } fertig
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } ist pausiert, noch { $size } offen
ask-finish-paused = { $name } ist pausiert
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } wurde gestoppt: { $reason }
ask-finish-queued = { $name } wartet in der Warteschlange
ask-finish-starting = { $name } startet, noch keine Restzeit
# { $time } is a time from "About a time" below.
ask-all-finish-in = Alles ist in etwa { $time } fertig
ask-all-no-time =
    { $count ->
        [one] { $count } Download läuft, noch keine Restzeit
       *[other] { $count } Downloads laufen, noch keine Restzeit
    }
ask-nothing-left = Nichts mehr offen. Alles fertig
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] Noch { $count } Download offen
       *[other] Noch { $count } Downloads offen
    }
ask-left-size =
    { $count ->
        [one] { $count } Download offen, noch { $size }
       *[other] { $count } Downloads offen, noch { $size }
    }
ask-left-time =
    { $count ->
        [one] { $count } Download offen, noch etwa { $time }
       *[other] { $count } Downloads offen, noch etwa { $time }
    }
ask-left-size-time =
    { $count ->
        [one] { $count } Download offen, noch { $size }, etwa { $time }
       *[other] { $count } Downloads offen, noch { $size }, etwa { $time }
    }
ask-no-link = Kein Download-Link in der Zwischenablage
ask-bad-link = Dieser Link kann nicht heruntergeladen werden
ask-started-count =
    { $count ->
        [one] { $count } Download gestartet
       *[other] { $count } Downloads gestartet
    }
ask-still-downloading = { $name } wird noch heruntergeladen
ask-cant-play = { $name } läuft nicht auf einem Fernseher
ask-streaming = { $name } wird gestreamt
ask-nothing-to-watch = Noch nichts Fertiges zum Ansehen
ask-pick-watch = Wähle, was du ansehen willst
# The download's file was shown in its folder.
ask-showing = { $name } wird angezeigt
ask-opened-folder = Download-Ordner geöffnet
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Tempolimit { $speed }
ask-limit-off = Kein Tempolimit
ask-no-wifi = Kein WLAN auf diesem Computer
ask-only-wifi-done = Nur WLAN wird genutzt
# Every network was turned on, and the computer has only one.
ask-one-network = Dein einziges Netzwerk wird genutzt
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] Alle { $count } Netzwerke werden genutzt
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = Versuche „{ $first }“, „{ $second }“ oder „{ $third }“

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = eine Minute
ask-about-minutes =
    { $count ->
        [one] { $count } Minute
       *[other] { $count } Minuten
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = Nicht verstanden. Klicke auf die Kugel und sprich
# Words were heard but no command in them.
ask-heard-no-command = Keinen Befehl verstanden
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = Drücke { $key }, um { $name } abzubrechen
ask-mic-off = Der Mikrofonzugriff für Rustium ist in den Systemeinstellungen aus
ask-no-mic = Kein Mikrofon gefunden
# { $error } is the reason, from the system, in English.
ask-hear-failed = Konnte nichts hören: { $error }
ask-voice-busy = Das Sprachmodell ist beschäftigt
ask-voice-load-failed = Das Sprachmodell konnte nicht geladen werden

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Mit Rustium sprechen
ask-offer-text = Die Spracheingabe läuft auf diesem Computer. Rustium lädt einmalig ein kleines englisches Sprachmodell ({ $size }, Moonshine Tiny, MIT-Lizenz) aus dem Projekt sherpa-onnx auf GitHub, prüft es und bewahrt es in einem eigenen Ordner auf. Was du sagst, wird nie gespeichert oder irgendwohin gesendet.
# Button. Two spaces before the size.
ask-offer-turn-on = Spracheingabe einschalten  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Erneut versuchen  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Sprachmodell einmalig laden
# Button that closes the card.
ask-offer-not-now = Nicht jetzt
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Weiter Befehle tippen  { $key } schließt die Leiste
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Spracheingabe einschalten  { $size }, bleibt auf diesem Computer
# Tooltip on that link.
ask-voice-on-tip = Befehle sprechen, offline
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Klicke auf die Kugel oder drücke { $keys }, um zu sprechen
ask-voice-stop = Klicke noch einmal auf die Kugel, wenn du fertig bist
# Link at the foot of the bar.
ask-voice-off = Spracheingabe ausschalten
# Tooltip on that link.
ask-voice-off-tip = Sprachmodell löschen
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Sprachmodell wird geladen  { $percent } %
ask-voice-checking = Sprachmodell wird geprüft
# Beside the orb once the voice model is in place.
ask-voice-ready = Die Spracheingabe ist bereit. Klicke auf die Kugel und sprich
# After Turn voice off.
ask-voice-removed = Die Spracheingabe ist aus. Das Modell wurde gelöscht

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } auswählen
# { $key } is the Enter key's name.
ask-keys-run = { $key } ausführen
# { $key } is the Esc key's name.
ask-keys-close = { $key } schließen
ask-keys-cancel = { $key } abbrechen

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = Kein Datenordner
ask-model-folder-failed = Sprachordner konnte nicht erstellt werden: { $error }
ask-model-start-failed = Download konnte nicht gestartet werden: { $error }
ask-model-unreachable = GitHub nicht erreichbar: { $error }
ask-model-save-failed = Sprachmodell konnte nicht gespeichert werden: { $error }
ask-model-stopped = Der Download wurde abgebrochen: { $error }
ask-model-too-big = Die Datei war größer, als das Sprachmodell sein sollte
ask-model-bad-fingerprint = Die Datei passte nicht zum Fingerabdruck des Sprachmodells und wurde verworfen
ask-model-unpack-failed = Sprachmodell konnte nicht entpackt werden: { $error }
ask-model-open-failed = Sprachmodell konnte nicht geöffnet werden: { $error }
ask-model-read-failed = Sprachmodell konnte nicht gelesen werden: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = { $file } im Sprachmodell hat die falsche Größe
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = { $file } im Sprachmodell passt nicht zu seinem Fingerabdruck
ask-model-missing-file = Im Sprachmodell fehlte eine Datei
ask-model-place-failed = Sprachmodell konnte nicht abgelegt werden: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = Verbunden
handoff-state-add = Erweiterung hinzufügen
handoff-state-repair = Reparatur nötig
handoff-detail-cant-reach = { $browser } erreicht Rustium Downloader nicht: { $why }.
handoff-detail-version = Erweiterung { $version }, zuletzt gemeldet { $ago }.
handoff-detail-heard = Zuletzt gemeldet { $ago }.
handoff-detail-still-added = Zuletzt gemeldet { $ago }. Ist die Erweiterung noch in { $browser } installiert?
handoff-detail-ready = Rustium Downloader ist bereit für { $browser }. Füge zum Abschluss die Erweiterung hinzu.
handoff-ago-now = gerade eben
handoff-ago-minutes =
    { $count ->
        [one] vor { $count } Minute
       *[other] vor { $count } Minuten
    }
handoff-ago-hours =
    { $count ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }
handoff-ago-days =
    { $count ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Dein Handy
phone-menu-line = Sende Links von deinem Handy an diesen Computer und verfolge, wie sie heruntergeladen werden.
phone-none = Noch kein Handy gekoppelt.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Handy koppeln
phone-pair-another = Weiteres Handy koppeln
phone-pair-tip = Einen Code zum Scannen mit deinem Handy anzeigen
phone-remove = Entfernen
phone-remove-tip = Dieses Handy entfernen. Um wieder Links zu senden, musst du es neu koppeln.
phone-where = Auf dem Handy: Rustium Downloader, Einstellungen, Dein Computer.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Zuletzt genutzt: gerade eben
phone-used-minutes =
    { $count ->
        [one] Zuletzt genutzt: vor { $count } Minute
       *[other] Zuletzt genutzt: vor { $count } Minuten
    }
phone-used-hours =
    { $count ->
        [one] Zuletzt genutzt: vor { $count } Stunde
       *[other] Zuletzt genutzt: vor { $count } Stunden
    }
phone-used-days =
    { $count ->
        [one] Zuletzt genutzt: gestern
       *[other] Zuletzt genutzt: vor { $count } Tagen
    }
# The pairing screen.
phone-pair-title = Dein Handy koppeln
phone-pair-scan = Öffne Rustium Downloader auf deinem Handy, dann Einstellungen, Dein Computer, und scanne diesen Code. Die Kamera des Handys funktioniert auch.
phone-pair-once = Der Code gilt einmal, 10 Minuten lang. Dein Handy und dieser Computer müssen im selben WLAN sein.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Dieses Handy merken
phone-remember-line = Sonst vergisst dieser Computer das Handy, wenn Rustium Downloader geschlossen wird.
# Under a phone paired without that tick.
phone-session = Wird vergessen, wenn Rustium Downloader geschlossen wird
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = Für ein Heimnetz, dem du vertraust: Die Verbindung in deinem eigenen WLAN ist nicht verschlüsselt.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = Gekoppelt mit { $phone }
phone-paired-line = Links, die du von dort sendest, werden hier heruntergeladen.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = Von { $phone }
phone-no-network = Dieser Computer ist in keinem Heimnetz. Verbinde ihn mit demselben WLAN wie dein Handy.
# { $error } is the computer's own reason, in English.
phone-link-failed = Die Verbindung für Handys konnte nicht gestartet werden: { $error }
phone-no-data-folder = Rustium Downloader findet seinen Datenordner nicht.
