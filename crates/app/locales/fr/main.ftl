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
unit-b = { $value } o
unit-kb = { $value } Ko
unit-mb = { $value } Mo
unit-gb = { $value } Go
unit-tb = { $value } To
# A speed: { $size } is a size from above, such as "12.4 MB".
unit-per-second = { $size }/s
# Megabits per second, as speed tests count.
unit-mbps = Mbit/s
# Milliseconds, for ping.
unit-ms = ms
# Short times.
time-seconds = { $s } s
time-minutes = { $m } min
time-minutes-seconds = { $m } min { $s } s
time-hours = { $h } h
time-hours-minutes = { $h } h { $m } min
# "12.4 MB of 340 MB"
format-progress = { $done } sur { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value } %

## Days and months, short, for charts and dates.

weekday-sun = dim.
weekday-mon = lun.
weekday-tue = mar.
weekday-wed = mer.
weekday-thu = jeu.
weekday-fri = ven.
weekday-sat = sam.
month-1 = janv.
month-2 = févr.
month-3 = mars
month-4 = avr.
month-5 = mai
month-6 = juin
month-7 = juil.
month-8 = août
month-9 = sept.
month-10 = oct.
month-11 = nov.
month-12 = déc.
# A short date: "18 Dec".
date-day-month = { $day } { $month }

## Key names in shortcuts on Windows (a Mac shows symbols). Use the names printed on keyboards
## in your language, for example Strg and Entf in German.

key-ctrl = Ctrl
key-alt = Alt
key-shift = Maj
key-win = Win
key-esc = Échap
key-enter = Entrée
key-delete = Suppr
key-backspace = Retour arrière
key-left = Gauche
key-right = Droite
key-space = Espace

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Langue de l'ordinateur ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Limites de vitesse
status-speed-limits-tip = Limiter la vitesse de téléchargement et d'upload
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Limite ↓ { $down }
status-limit-up = Limite ↑ { $up }
status-limit-both = Limite ↓ { $down }  ↑ { $up }
status-no-network = Aucune connexion Internet trouvée

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Ajouter un lien
shortcut-paste-link = Coller un lien
shortcut-open-torrent = Ouvrir un fichier .torrent
shortcut-pause-all = Tout suspendre
shortcut-resume-all = Tout reprendre
shortcut-speed-limits = Limites de vitesse
shortcut-stream-mode = Regarder sur une TV ou un téléphone
# Opens the command bar where you type or say what you want.
shortcut-ask = Demandez
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Suspendre ou reprendre
shortcut-open = Ouvrir
shortcut-reveal = Afficher dans le dossier
shortcut-remove = Retirer de la liste
shortcut-stream = Diffuser sur une TV ou un téléphone
# Tabs of the details panel.
shortcut-tab-overview = Détails : Vue d'ensemble
shortcut-tab-flow = Détails : Flux
shortcut-tab-files = Détails : Fichiers
shortcut-tab-trackers = Détails : Trackers
shortcut-dashboard = Tableau de bord
shortcut-speed-test = Test de débit
shortcut-all = Tous les téléchargements
shortcut-active = En cours
shortcut-completed = Terminés
shortcut-videos = Vidéos
shortcut-music = Musique
shortcut-documents = Documents
shortcut-archives = Archives
shortcut-programs = Programmes
shortcut-images = Images
shortcut-search = Rechercher
# The time range of the dashboard's charts.
shortcut-range-24h = Tableau de bord : 24 dernières heures
shortcut-range-7d = Tableau de bord : 7 derniers jours
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Activer ou désactiver le réseau 1
shortcut-network-2 = Activer ou désactiver le réseau 2
shortcut-network-3 = Activer ou désactiver le réseau 3
shortcut-network-4 = Activer ou désactiver le réseau 4
shortcut-network-5 = Activer ou désactiver le réseau 5
# The Esc key.
shortcut-back = Fermer les détails, quitter le mode diffusion ou la visite
# Switches between the light and the dark look.
shortcut-theme = Clair ou sombre
shortcut-settings = Paramètres
shortcut-shortcuts = Raccourcis clavier
shortcut-tour = Faire la visite guidée
shortcut-close-settings = Fermer les paramètres
shortcut-mac-hide = Masquer Rustium Downloader (Mac)
shortcut-mac-quit = Quitter Rustium Downloader (Mac)
shortcut-win-minimise = Réduire la fenêtre
shortcut-win-maximise = Agrandir la fenêtre
shortcut-win-close = Fermer la fenêtre
shortcut-confirm = Valider une boîte de dialogue
shortcut-cancel = Annuler une boîte de dialogue
shortcut-tour-next = Visite : suivant
shortcut-tour-back = Visite : précédent
shortcut-start-stream = Mode diffusion : lancer la diffusion

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = Téléchargements
# Shortcuts that act on one download.
shortcut-group-selected = Le téléchargement sous le pointeur ou celui choisi
shortcut-group-view = Navigation
shortcut-group-window = Fenêtre et application
shortcut-group-dialogs = Boîtes de dialogue, visite guidée et mode diffusion

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Raccourcis clavier
# Placeholder in the sheet's search field.
sheet-search-placeholder = Rechercher un raccourci
# Shown when the search finds nothing.
sheet-no-match = Aucun raccourci ne correspond
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Toutes les touches au même endroit. Survolez un bouton pour voir son raccourci
# The same line on a Mac.
sheet-page-note-mac = Toutes les touches au même endroit. ⌘ est la touche Commande
# Button that opens the sheet over the main window.
sheet-page-open = Ouvrir la liste
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Affiche cette liste par-dessus la fenêtre principale  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Rechercher les mises à jour…
menu-hide-app = Masquer Rustium Downloader
menu-hide-others = Masquer les autres
menu-show-all = Tout afficher
menu-quit = Quitter Rustium Downloader

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = Rechercher un téléchargement
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Collez un lien web ou Magnet
# Notification title; the reason comes below it.
app-link-failed-title = Impossible de télécharger ce lien
# Notification when the last network that is on is switched off.
app-only-network-title = C'est votre seul réseau
app-only-network = Rustium Downloader a besoin d'au moins un réseau pour télécharger.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = Aucun lien dans le Presse-papiers
app-no-link = Copiez un lien de téléchargement, puis appuyez sur Ctrl+V ici.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Rien à diffuser ici
app-cannot-stream = Seules les vidéos, chansons et photos terminées peuvent être diffusées.

## Sidebar rows and the list's title for each view.

filter-all = Tous les téléchargements
filter-active = En cours
filter-completed = Terminés

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Vidéos
kind-music = Musique
kind-documents = Documents
kind-archives = Archives
kind-programs = Programmes
kind-images = Images
kind-other = Autres

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Apparence claire
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Apparence sombre
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Arrêter de choisir les fichiers à diffuser
toolbar-tv-sharing = Diffusion sur votre Wi-Fi. Cliquez pour voir l'adresse
toolbar-tv-choose = Choisir quoi regarder sur une TV ou un téléphone
toolbar-stream = Diffuser

## Sidebar.

# Group headings.
sidebar-library = Bibliothèque
sidebar-kinds = Types
sidebar-networks = Réseaux
sidebar-dashboard = Tableau de bord
sidebar-speed-test = Test de débit
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = Utiliser le réseau { $name } pour télécharger

## The download list.

# Title of the list in stream mode.
list-stream-title = Choisissez quoi diffuser
# Line under the title in stream mode.
list-stream-order-hint = Cliquez sur ce que vous voulez lire sur votre TV ou téléphone, dans l'ordre de lecture voulu. Cliquez à nouveau pour le retirer.
# Line under the title before anything was added.
list-ready = Prêt quand vous voulez
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading = { $count ->
    [one] { $count } en cours à { $speed }
   *[other] { $count } en cours à { $speed }
}
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = Aucun téléchargement
list-empty = Copiez un lien n'importe où et appuyez sur Ctrl+V, ou ajoutez-en un vous-même.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Rien ici
list-empty-filtered = Les téléchargements correspondant à cette vue s'affichent ici.
# Empty list in stream mode.
list-empty-stream-title = Rien à diffuser ici
list-empty-stream = Les vidéos, chansons et photos terminées peuvent être diffusées. Elles s'afficheront ici.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Coller un lien
list-add-link = Ajouter un lien
list-open-torrent = Ouvrir un .torrent
# Tooltip of the Open .torrent button.
list-open-torrent-tip = Ouvrir un fichier .torrent

## One download in the list.

# Badges next to the name.
row-paused = Suspendu
row-queued = En attente
row-failed = Échec
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks = { $count ->
    [one] via { $count } réseau
   *[other] via { $count } réseaux
}
row-torrent-details = Récupération des infos du torrent
row-video-details = Récupération des infos de la vidéo
row-video-needs-sign-in = Connexion requise : choisissez votre navigateur dans Connexion, sous Ajouter un téléchargement, puis réessayez
row-connecting = Connexion en cours
row-checking = Vérification des fichiers sur le disque
row-finding-peers = Recherche de pairs
# { $count } is how many peers a torrent is connected to.
row-peers = { $count ->
    [one] { $count } pair
   *[other] { $count } pairs
}
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = Il reste { $time }
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = limite { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Ouvrir
# Tooltips of the row's small buttons.
row-reveal-tip = Afficher dans le dossier
row-resume-tip = Reprendre
row-retry-tip = Réessayer
row-pause-tip = Suspendre
row-remove-tip = Retirer de la liste (conserve le fichier)

## A download's right-click menu.

rowmenu-open = Ouvrir
rowmenu-pause = Suspendre
rowmenu-resume = Reprendre
# Resume for a download that failed.
rowmenu-retry = Réessayer
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Forcer le démarrage
rowmenu-reconnect = Se reconnecter aux pairs
# Checks a torrent's files on disk again.
rowmenu-recheck = Forcer une revérification
# Submenus for this download's own speed limits.
rowmenu-download-limit = Limite de téléchargement
rowmenu-upload-limit = Limite d'upload
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = Limite de téléchargement : { $limit }
rowmenu-upload-limit-set = Limite d'upload : { $limit }
rowmenu-no-limit = Sans limite
# Opens the speed limits dialog for this download.
rowmenu-set-number = Saisir une valeur...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Connexions
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Connexions : { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto = { $count ->
    [one] Automatique ({ $count } par réseau)
   *[other] Automatique ({ $count } par réseau)
}
rowmenu-reveal = Afficher dans le dossier
rowmenu-copy-link = Copier le lien
rowmenu-copy-magnet = Copier le lien Magnet
# Opens the details panel.
rowmenu-details = Détails
rowmenu-remove-from-list = Retirer de la liste
rowmenu-remove-delete = Retirer et supprimer le fichier
# Takes an unfinished download off the list.
rowmenu-remove = Retirer
# Notification after Copy link.
rowmenu-link-copied = Le lien est dans le Presse-papiers.

## The dialog that asks before a finished file is deleted.

remove-title = Supprimer ce fichier ?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = « { $name } » sera supprimé de cet ordinateur et retiré de la liste. Cette action est irréversible.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Garder le fichier
# Button that deletes the file.
remove-delete = Supprimer
remove-delete-tip = Supprimer le fichier

## The Add link dialog.

add-title = Ajouter un téléchargement
# Note under the link field.
add-help = Les liens web sont répartis sur tous vos réseaux connectés. Les liens Magnet et les fichiers .torrent se téléchargent comme des torrents. Vous pouvez aussi faire glisser des fichiers .torrent sur la fenêtre.
# The same note in editions that download from video sites.
add-help-video = Les liens web sont répartis sur tous vos réseaux connectés. Les liens de YouTube, Instagram, TikTok et d'autres sites vidéo affichent ici leurs options. Les liens Magnet et les fichiers .torrent se téléchargent comme des torrents.
# Button.
add-open-torrent = Ouvrir un fichier .torrent
add-open-torrent-tip = Choisir des fichiers .torrent sur cet ordinateur
# Buttons (each tooltip says the same).
add-cancel = Annuler
add-download = Télécharger

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Ouvrir
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = Impossible de télécharger { $name }
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title = { $count ->
    [one] Ce n'est pas un fichier .torrent
   *[other] Certains fichiers ne sont pas des fichiers .torrent
}
torrent-not-torrent = Seuls les fichiers .torrent peuvent être ouverts ici. Pour un lien web ou Magnet, utilisez Ajouter un lien.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Réduire
window-maximise = Agrandir
window-restore = Restaurer
window-close = Fermer

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } sur { $total }
tour-welcome-title = Bienvenue dans Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Voici un rapide tour d'horizon. Il prend environ une minute, et vous pouvez le revoir à tout moment avec le bouton « ? ».
tour-add-title = Ajouter un téléchargement
tour-add = Collez ici un lien web ou un lien Magnet, ou ouvrez un fichier .torrent. Les raccourcis sont Ctrl+N et Ctrl+O, et vous pouvez faire glisser des fichiers .torrent sur la fenêtre.
tour-pause-title = Tout suspendre ou tout reprendre
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = Le bouton orange suspend tous les téléchargements. Le vert les reprend tous là où ils s'étaient arrêtés.
tour-tv-title = Regarder sur votre TV ou téléphone
tour-tv = Cliquez sur TV, cochez une vidéo ou jusqu'à 20 photos dans la liste, puis scannez le code QR avec votre téléphone ou ouvrez l'adresse dans le navigateur de votre TV.
tour-search-title = Trouver un téléchargement
tour-search = Tapez une partie d'un nom pour filtrer la liste. Ctrl+F vous amène ici.
tour-sidebar-title = Parcourir vos téléchargements
tour-sidebar = Affichez ce qui est en cours ou terminé, ou seulement vos vidéos, votre musique, vos photos et plus encore. En bas se trouvent vos réseaux : Rustium Downloader peut répartir un téléchargement web sur chacun d'eux, et vous pouvez en désactiver un.
tour-details-title = Détails du téléchargement
tour-details = Cliquez sur un téléchargement pour voir sa carte des morceaux, sa vitesse, ses pairs et ses fichiers.
tour-replay-title = Revoir cette visite
tour-replay = Cliquez sur « ? » à tout moment pour revoir cette visite. Profitez bien de Rustium Downloader !
# Buttons on the cards (each tooltip says the same).
tour-start = Commencer la visite
tour-finish = Terminer
tour-next = Suivant
tour-not-now = Plus tard
tour-skip = Passer la visite
tour-back = Précédent

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Tableau de bord
# Under the title while nothing downloads.
dash-summary-idle = Aucun téléchargement en cours
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active = { $count ->
    [one] { $count } en cours à { $speed }
   *[other] { $count } en cours à { $speed }
}
# Button that opens the speed test.
dash-speed-test = Test de débit

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Progression globale
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = Il reste { $time }
dash-progress-working-out-size = Calcul de la taille
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = En attente de données
dash-progress-all-finished = Tout est terminé
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = Plus rien à télécharger
dash-progress-nothing-running = Rien en cours
# "it" is the glass ball.
dash-progress-start-hint = Lancez un téléchargement

## Dashboard card: live speed.

dash-speed-title = Vitesse
# Under the title: what the chart covers.
dash-speed-span = 3 dernières minutes
# Above the live download and upload speeds.
dash-speed-download = Téléchargement
dash-speed-upload = Upload

## Dashboard card: downloaded over time.

dash-history-title = Téléchargé au fil du temps
# Buttons that pick what the chart covers.
dash-range-24h = 24 heures
dash-range-7d = 7 jours
# Tooltips on those buttons.
dash-range-24h-tip = 24 dernières heures
dash-range-7d-tip = 7 derniers jours
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = { $size } sur 24 heures
dash-history-total-7d = { $size } sur 7 jours

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Résultats
# Under the number of finished downloads.
dash-results-finished = Terminés
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = En échec
dash-results-none-finished = Rien de terminé pour l'instant
dash-results-none-stuck = Rien n'est bloqué
# { $count } downloads failed or are stuck.
dash-results-need-look = { $count ->
    [one] { $count } à vérifier
   *[other] { $count } à vérifier
}

## Dashboard card: downloaded and left.

dash-left-title = Téléchargé et restant
# Under the amount on disk.
dash-left-downloaded = Téléchargé
# Under the amount still to come.
dash-left-to-go = Restant
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = Il reste { $time }
# { $count } downloads are paused.
dash-left-paused = { $count ->
    [one] { $count } suspendu
   *[other] { $count } suspendus
}

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Ajoutés par jour
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Torrents

## Dashboard card: the hours grid.

dash-busy-title = Quand vous téléchargez
dash-busy-note = Heures plus claires : plus de données

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Vitesse sur les 10 dernières minutes
dash-ridges-empty = Les crêtes apparaissent pendant un téléchargement
dash-ridges-note = Hauteur : temps passé à cette vitesse

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = Provenance
dash-sources-empty = Les sites s'affichent ici
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Pairs des torrents
dash-networks-title = Par réseau
dash-networks-empty = Aucun réseau trouvé
dash-biggest-title = Plus gros téléchargements

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Aujourd'hui
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = En { $time }
tile-week = Sur 7 jours
# { $count } is on how many of those days anything was downloaded.
tile-week-note = { $count ->
    [one] { $count } jour actif
   *[other] { $count } jours actifs
}
tile-average = Vitesse moy.
tile-average-note = En activité
tile-peak = Vitesse max.
tile-peak-note = Record du jour
tile-time-left = Temps restant
# Stands in for the number when there is none.
tile-none = Aucun
tile-left-idle = Rien en cours
# { $count } downloads are running.
tile-left-running = { $count ->
    [one] { $count } en cours
   *[other] { $count } en cours
}
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } actif
       *[other] { $running } actifs
    }, { $waiting ->
        [one] { $waiting } en file
       *[other] { $waiting } en file
    }
# Time saved by downloading each file over several connections at once.
tile-saved = Gagné, au plus
tile-saved-note = Par découpage
tile-connections = Connexions
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = { $speed } chacune
tile-connections-none = Aucune ouverte
tile-peers = Pairs torrent
tile-peers-none = Aucun torrent
# { $count } torrents the peers are in.
tile-peers-note = { $count ->
    [one] Dans { $count } torrent
   *[other] Dans { $count } torrents
}
tile-uploaded = Upload du jour
tile-uploaded-note = Vers les pairs
# Uploaded against downloaded, such as "0.25".
tile-ratio = Rendu
tile-ratio-note = Pour 1 téléchargé
# The number is a time of day, such as "14:00".
tile-busiest = Pic horaire
# Under "None" when nothing was downloaded.
tile-busiest-none = Sur 24 heures
tile-added = Ajouts du jour
# { $count } downloads in the whole list.
tile-added-note = { $count ->
    [one] { $count } dans la liste
   *[other] { $count } dans la liste
}

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Maintenant
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = Il y a { $time }
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Rien d'ajouté
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count = { $count ->
    [one] { $count } téléchargement
   *[other] { $count } téléchargements
}
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Début
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $speed }  à { $time }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = Historique de vitesse
history-hint = Cliquez pour voir le graphique
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = Jusqu'à { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = Plus rapide
# { $time } such as "4 min".
history-ran = Durée : { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Diffuser
details-stream-photos = Diffuser les photos
details-stream-tip = Regarder sur votre TV ou téléphone via le Wi-Fi
details-close-tip = Fermer les détails
# Tabs.
details-tab-overview = Vue d'ensemble
details-tab-flow = Flux
details-tab-files = Fichiers
details-tab-trackers = Trackers
# The download's state, beside its name.
details-state-queued = En file d'attente
details-state-connecting = Connexion en cours
details-state-downloading = Téléchargement en cours
details-state-paused = Suspendu
details-state-finished = Terminé
details-state-failed = Interrompu par une erreur
# Key under the strip that shows which parts of the file are done.
details-legend-done = Terminé
details-legend-arriving = En réception
details-legend-missing = Manquant
details-legend-not-yet = Pas encore
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces = { $count ->
    [one] { $count } morceau de { $size }
   *[other] { $count } morceaux de { $size }
}
# { $count } connections share the download.
details-map-split = { $count ->
    [one] Réparti sur { $count } connexion
   *[other] Réparti sur { $count } connexions
}
details-map-resumable = Peut être suspendu et repris
# Said in place of the strip.
details-map-no-size = Le serveur n'a pas indiqué la taille du fichier, il n'y a donc pas de carte des morceaux.
details-map-waiting = La carte des morceaux apparaît dès que les données commencent à arriver.
details-map-idle = La carte des morceaux apparaît quand ce téléchargement est en cours.
# Labels over the numbers under the strip.
details-downloaded = Téléchargé
details-download-speed = Vitesse de téléchargement
details-upload-speed = Vitesse d'upload
details-speed = Vitesse
details-time-left = Temps restant
details-peers = Pairs
details-seeds = Sources
details-peers-found = Pairs trouvés
details-uploaded = Upload
details-connections = Connexions
details-networks = Réseaux
# The web server the file comes from.
details-server = Serveur
details-resume = Suspendre et reprendre
# When the download was added.
details-added = Ajouté
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (limite { $limit })
details-checking = Vérification des fichiers
# { $count } peers are connected.
details-peers-connected = { $count ->
    [one] { $count } connecté
   *[other] { $count } connectés
}
# Under "Pause and resume".
details-supported = Pris en charge
details-not-supported = Non pris en charge
# Under "Added".
details-added-now = à l'instant
details-added-minutes = { $count ->
    [one] il y a { $count } minute
   *[other] il y a { $count } minutes
}
details-added-hours = { $count ->
    [one] il y a { $count } heure
   *[other] il y a { $count } heures
}
details-added-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}
details-files-empty = La liste des fichiers arrive avec les infos du torrent, transmises par les autres pairs.
details-trackers-empty = Ce torrent n'indique aucun tracker : Rustium Downloader trouve donc des pairs via le réseau DHT.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Réseaux
flow-caption-connections = Connexions
# After the number of connections open now, such as "4 open".
flow-caption-open = { $count ->
    [one] ouverte
   *[other] ouvertes
}
# After the number of connections the last run used, such as "6 used".
flow-caption-used = { $count ->
    [one] utilisée
   *[other] utilisées
}
flow-caption-file = Fichier
flow-caption-files = Fichiers
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = sur { $size }
flow-caption-peers = Pairs
# After the number of peers connected now.
flow-caption-connected = { $count ->
    [one] connecté
   *[other] connectés
}
# After the number of peers that sent this download data.
flow-caption-sent-data = { $count ->
    [one] a envoyé des données
   *[other] ont envoyé des données
}
flow-caption-pieces = Morceaux
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = sur { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Connexion { $number }
flow-earlier-connections = Connexions précédentes
flow-other-connections = Autres connexions
# Peers grouped together after the busiest few.
flow-other-peers = Autres pairs
# The rest of a torrent's files, after the busiest three.
flow-other-files = { $count ->
    [one] { $count } autre fichier
   *[other] { $count } autres fichiers
}
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Morceaux
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Envoi
flow-sent = Envoyé
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group = { $count ->
    [one] { $figure } · { $count } pair
   *[other] { $figure } · { $count } pairs
}
flow-nothing-received = Rien reçu des pairs pour l'instant
flow-nothing-sent = Rien envoyé aux autres pairs pour l'instant
# Said in place of the picture.
flow-empty-torrent = Le flux apparaît dès que des pairs commencent à envoyer des données.
flow-empty-web = Le flux apparaît dès que les données commencent à arriver.
flow-empty-video = Les téléchargements vidéo utilisent un seul réseau : il n'y a donc pas de répartition à afficher.
flow-empty-idle = Le flux s'affiche pendant que ce téléchargement est en cours.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Paramètres de Rustium Downloader
# The title at the top of the Settings window.
settings-title = Paramètres
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Version { $version }
settings-section-general = Général
settings-section-downloads = Téléchargements
settings-section-networks = Réseaux
settings-section-browser = Navigateur
settings-section-video-sites = Sites vidéo
settings-section-torrents = Torrents
settings-section-sharing = TV et téléphone
settings-section-shortcuts = Raccourcis
settings-section-help = Aide et visite guidée
settings-section-updates = Mises à jour
settings-section-about = À propos
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Rechercher un raccourci
# Row title, shared by the torrent port and the home sharing port.
settings-port = Port

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Modifier
# Tooltip of the Change button.
settings-folder-change-tip = Choisir un autre dossier
# Tooltip of the folder icon button.
settings-folder-open-tip = Ouvrir ce dossier
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Revenir au dossier principal
# Button in the system's folder picker.
settings-folder-pick = Utiliser ce dossier

## Settings > General

settings-general-line = Démarrage, fermeture et notifications de Rustium Downloader
# Card title.
settings-general-starting = Démarrage et fermeture
# Switch on a Mac.
settings-general-start-mac = Lancer au démarrage du Mac
# Switch on Windows.
settings-general-start-computer = Lancer au démarrage de l'ordinateur
settings-general-start-note = S'ouvre discrètement en arrière-plan à l'ouverture de session, pour que les téléchargements reprennent
settings-general-tray = Rester en arrière-plan
settings-general-tray-note = Fermer la fenêtre n'arrête ni l'application ni ses téléchargements
# Card title.
settings-general-notifications = Notifications
settings-general-notify = Me prévenir quand un téléchargement est terminé
settings-general-notify-note = Un petit message dans le coin de la fenêtre
settings-general-language = Langue
settings-general-language-note = Les textes de l'application

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished = { $count ->
    [one] Téléchargement terminé
   *[other] { $count } téléchargements terminés
}

## Settings > Downloads

settings-downloads-line = L'emplacement des fichiers terminés et la façon dont Rustium les télécharge
# Card title.
settings-downloads-where = Emplacement des fichiers
settings-downloads-main = Dossier principal
settings-downloads-main-note = Tout est enregistré ici, sauf les types qui ont leur propre dossier
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Identique au dossier principal
# Card title.
settings-downloads-speed = Vitesse et endurance
# How many downloads run at the same time.
settings-downloads-at-once = Téléchargements simultanés
settings-downloads-at-once-note = Les autres attendent leur tour dans la file
settings-downloads-connections = Connexions par réseau
settings-downloads-connections-note = Chaque téléchargement web en ouvre autant sur chaque réseau activé
settings-downloads-retries = Tentatives
settings-downloads-retries-note = Nombre d'essais d'une connexion coupée avant d'abandonner
settings-downloads-apply-note = Les modifications s'appliquent tout de suite. Les téléchargements en cours adoptent le nouveau nombre de connexions en quelques secondes.

## Settings > Video sites (only in editions with video sites)

settings-video-line = Pour les liens de YouTube, Instagram, Facebook, TikTok et X
# Card title.
settings-video-saving = Enregistrement des vidéos
settings-video-folder = Dossier
settings-video-folder-own = Les vidéos des sites sont enregistrées ici
settings-video-folder-same = Identique à votre dossier Vidéos
settings-video-quality = Qualité
settings-video-quality-note = Utilisée quand un lien en propose plusieurs. Vous pouvez toujours en choisir une autre pour une vidéo
settings-video-rights = Ne téléchargez que ce que vous avez le droit de conserver. Certains sites interdisent le téléchargement dans leurs conditions d'utilisation.

## Settings > Networks

settings-networks-line = Rustium peut télécharger un même fichier via toutes vos connexions
# Card title.
settings-networks-all = Tous les réseaux à la fois
# Switch.
settings-networks-combine = Combiner les réseaux
settings-networks-combine-note = Répartit chaque téléchargement web sur le Wi-Fi, l'Ethernet et un téléphone connecté, ensemble
# Row title, before a choice of networks.
settings-networks-only = Utiliser uniquement
settings-networks-only-note = Les téléchargements passent uniquement par ce réseau
# Card title.
settings-networks-yours = Vos réseaux
settings-networks-none = Aucun réseau trouvé pour l'instant. Les téléchargements utilisent la connexion habituelle de cet ordinateur.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } transférés
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying = { $count ->
    [one] { $ip }  ·  { $count } téléchargement en cours
   *[other] { $ip }  ·  { $count } téléchargements en cours
}
settings-networks-last-on = Le dernier réseau activé reste toujours activé, pour que les téléchargements puissent passer. Les torrents utilisent la connexion habituelle de l'ordinateur.

## Settings > Browser

settings-browser-line = Faites un clic droit sur un lien et choisissez Télécharger avec Rustium Downloader
# Card title.
settings-browser-card = Extension de chaque navigateur
# A browser's state.
settings-browser-connected = Connecté
settings-browser-not-connected = Non connecté
settings-browser-not-installed = Non installé
# The extension worked in this browser before and something broke since.
settings-browser-broken = Ne fonctionne pas
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } n'arrive plus à joindre Rustium Downloader.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Bientôt disponible
settings-browser-firefox-note = Firefox n'ajoute que les modules complémentaires vérifiés par Mozilla. Le nôtre est en route.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Connecter
settings-browser-connect-tip = Configurer { $browser } et ajouter l'extension
settings-browser-reinstall = Réinstaller
settings-browser-reinstall-tip = Reconfigurer { $browser } et ajouter à nouveau l'extension
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Un autre navigateur basé sur Chromium
settings-browser-other-note = Ajoutez l'extension vous-même. Cela marche dans la plupart d'entre eux.
settings-browser-get-file = Obtenir le fichier de l'extension
settings-browser-get-file-tip = Enregistrer l'extension et voir comment l'ajouter
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Clic droit sur les fichiers
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Ajouter à nouveau
settings-browser-privacy = L'extension transmet les liens directement à l'application sur cet ordinateur. Elle n'ouvre aucun port réseau et n'envoie rien ailleurs.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Ajouter l'extension à { $browser }
ext-steps-title-other = Ajouter l'extension à votre navigateur
ext-steps-open = Dans { $browser }, ouvrez { $page }.
ext-steps-open-other = Ouvrez la page des extensions de votre navigateur. Dans la plupart des navigateurs, c'est { $page }.
ext-steps-open-button = Ouvrir la page
ext-steps-open-tip = Ouvrir { $page } dans { $browser }
ext-steps-developer = Activez le Mode développeur.
ext-steps-load = Choisissez « Charger l'extension non empaquetée », puis sélectionnez ce dossier :
ext-steps-show-folder = Afficher le dossier
ext-steps-show-folder-tip = Ouvrir le dossier de l'extension
ext-steps-done = Revenez ensuite ici : { $browser } affiche « Connecté » dès que l'extension est ajoutée.
ext-steps-done-other = Cliquez ensuite sur le bouton de l'extension dans votre navigateur : il affiche « Connecté » dès qu'il joint Rustium Downloader.
ext-steps-github = La même extension accompagne chaque version sur GitHub, avec sa somme de contrôle SHA-256.
ext-steps-github-button = Page de la version
ext-steps-github-tip = Ouvrir la page de la version sur GitHub
# { $error } is the computer's own reason, in English.
ext-save-failed = Impossible d'enregistrer l'extension : { $error }
ext-open-failed = Impossible d'ouvrir { $browser } : { $error }

## Settings > Torrents

settings-torrents-line = Liens Magnet et fichiers .torrent
# Card title.
settings-torrents-peers = Recherche de pairs
# Switch.
settings-torrents-incoming = Autoriser les pairs à se connecter à vous
settings-torrents-incoming-note = Aide les torrents qui ont peu de pairs. Votre ordinateur peut vous demander de l'autoriser sur le réseau
# Note under the port.
settings-torrents-later = S'applique au prochain démarrage de Rustium Downloader
settings-torrents-dht = DHT
settings-torrents-dht-note = Trouve des pairs sans tracker. S'applique au prochain démarrage de Rustium Downloader
# Card title.
settings-torrents-seeding = Upload après la fin
settings-torrents-seeding-note = Rustium quitte l'essaim dès qu'un torrent est terminé. Ces limites sont enregistrées dès maintenant et s'appliqueront quand l'upload après la fin sera disponible.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Continuer l'upload jusqu'à avoir renvoyé
settings-torrents-ratio-none = Arrêter tout de suite
settings-torrents-ratio-half = La moitié
settings-torrents-ratio-all = La totalité
settings-torrents-ratio-twice = Le double
# Row title; the choices below are times.
settings-torrents-time = Ou pendant au maximum
settings-torrents-time-none = Sans limite
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours = { $count ->
    [one] { $count } heure
   *[other] { $count } heures
}

## Settings > TV and phone

settings-sharing-line = Regardez ce que vous avez téléchargé dans n'importe quel navigateur sur le même Wi-Fi
# Card title.
settings-sharing-home = Diffusion à domicile
settings-sharing-name = Nom sur les TV et téléphones
settings-sharing-name-note = Laissez vide pour utiliser le nom de cet ordinateur
settings-sharing-port-note = S'il est déjà utilisé, Rustium essaie les suivants
settings-sharing-apply = Les modifications s'appliquent à la prochaine diffusion.
# Card title.
settings-sharing-privacy = Confidentialité sur le Wi-Fi
settings-sharing-privacy-note = Pendant la diffusion, toute personne sur le même Wi-Fi peut ouvrir les fichiers que vous avez choisi de diffuser, et seulement ceux-là. Diffusez chez vous ou au travail, et arrêtez la diffusion sur un Wi-Fi public. Rien ne quitte votre réseau.

## Settings > Help and tour

settings-help-line = De courts guides sur chaque partie de Rustium Downloader
settings-help-tour = La visite guidée
settings-help-tour-note = Présente chaque partie de la fenêtre principale, une à une
# Button.
settings-help-tour-button = Faire la visite
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = Une visite d'une minute de la fenêtre principale  { $key }
# Button above a guide.
settings-help-back = Tous les guides
settings-help-back-tip = Retour à la liste des guides
# Settings > Help: a card for when something goes wrong.
settings-help-report = Un problème ?
settings-help-report-note = Copiez un rapport de ce que l'application a fait récemment et collez-le dans un e-mail ou un message. Il contient des sites et des vitesses, jamais de liens complets, de noms de fichiers ni de dossiers.
# Button.
settings-help-report-button = Copier un rapport
# The button's label for a moment after it is pressed.
settings-help-report-copied = Copié
# Tooltip of the button.
settings-help-report-tip = Place le rapport dans le presse-papiers. Rien n'est envoyé tout seul.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = Ajouter un téléchargement
help-add-line = Liens, liens collés et fichiers déposés
help-add-step-1 = Copiez un lien de téléchargement n'importe où, puis appuyez sur Ctrl+V dans l'application. Le téléchargement démarre aussitôt.
help-add-step-2 = Ou cliquez sur le bouton + (Ctrl+N), collez le lien et cliquez sur Télécharger.
help-add-step-3 = Faites glisser des fichiers .torrent sur la fenêtre, ou ouvrez-les avec Ctrl+O.
help-add-step-4 = Les fichiers terminés arrivent dans votre dossier Téléchargements. Dans Paramètres > Téléchargements, vous pouvez donner à chaque type son propre dossier.

help-pause-title = Suspendre, reprendre et réessayer
help-pause-line = Les téléchargements reprennent là où ils se sont arrêtés
help-pause-step-1 = Suspendez un téléchargement avec son bouton de pause, ou appuyez sur Ctrl+P quand le pointeur est dessus.
help-pause-step-2 = Tout suspendre (Ctrl+Shift+P) et Tout reprendre (Ctrl+Shift+R) se trouvent dans la barre de titre.
help-pause-step-3 = Un téléchargement en échec affiche un bouton Réessayer. Fermez Rustium quand vous voulez : les téléchargements inachevés reviennent suspendus.

help-networks-title = Tous les réseaux à la fois
help-networks-line = Wi-Fi, Ethernet et téléphone sur un même fichier
help-networks-step-1 = Connectez un deuxième réseau : Ethernet, ou votre téléphone en modem USB.
help-networks-step-2 = Rustium le détecte en quelques secondes et répartit chaque téléchargement web sur tous vos réseaux.
help-networks-step-3 = Désactivez un réseau dans la barre latérale, ou désactivez Combiner les réseaux dans Paramètres > Réseaux pour n'en utiliser qu'un.
help-networks-step-4 = La barre d'état affiche la couleur et la vitesse de chaque réseau.

help-tv-title = Regarder sur votre TV ou téléphone
help-tv-line = Diffusez vos vidéos, chansons et photos terminées
help-tv-step-1 = Cliquez sur le bouton TV (Ctrl+T). La liste affiche ce qui peut être diffusé.
help-tv-step-2 = Cochez une vidéo ou une chanson, ou jusqu'à 20 photos, et cliquez sur Lancer la diffusion.
help-tv-step-3 = Scannez le code QR avec votre téléphone, ou ouvrez l'adresse dans le navigateur de votre TV. Les deux doivent être sur le même Wi-Fi.
help-tv-step-4 = Cliquez à nouveau sur le bouton TV pour arrêter la diffusion.

help-torrents-title = Torrents
help-torrents-line = Liens Magnet et fichiers .torrent
help-torrents-step-1 = Collez un lien Magnet comme n'importe quel autre lien, ou ouvrez un fichier .torrent.
help-torrents-step-2 = Faites un clic droit sur un torrent pour le reconnecter à ses pairs, revérifier ses données ou forcer son démarrage.
help-torrents-step-3 = Le panneau de détails affiche ses pairs, ses fichiers et ses trackers.

help-limits-title = Limites de vitesse
help-limits-line = Gardez de la marge pour tout le reste
help-limits-step-1 = Cliquez sur Limites de vitesse dans la barre d'état (Ctrl+L) pour plafonner tous les téléchargements et uploads.
help-limits-step-2 = Faites un clic droit sur un téléchargement pour lui donner sa propre limite, ou changer le nombre de connexions qu'il utilise.

help-dashboard-title = Le tableau de bord
help-dashboard-line = Combien, à quelle vitesse et d'où
help-dashboard-step-1 = Ouvrez-le en haut de la barre latérale (Ctrl+0).
help-dashboard-step-2 = Consultez la progression globale, la vitesse des dernières minutes et ce que vous avez téléchargé par jour ou par heure.

help-extension-title = L'extension de navigateur
help-extension-line = Faites un clic droit sur un lien dans votre navigateur
help-extension-step-1 = Dans Paramètres > Navigateur, cliquez sur Connecter à côté de votre navigateur.
help-extension-step-2 = Faites un clic droit sur un lien, une image ou une vidéo et choisissez Télécharger avec Rustium Downloader.
help-extension-step-3 = Si un navigateur ne fonctionne plus, cliquez sur Réinstaller au même endroit.

help-video-title = Vidéos des sites
help-video-line = YouTube, Instagram, Facebook, TikTok et X
help-video-step-1 = Copiez le lien de la page et collez-le dans Rustium.
help-video-step-2 = Choisissez une qualité, ou l'audio seul. Paramètres > Sites vidéo définit le choix par défaut.
help-video-step-3 = Pour une playlist, cochez les vidéos voulues.

help-keys-title = Raccourcis clavier
help-keys-line = Toutes les touches, et où les trouver
help-keys-step-1 = Survolez un bouton pour voir ce qu'il fait et son raccourci.
help-keys-step-2 = Appuyez sur Ctrl+/ pour la liste complète, ou ouvrez Paramètres > Raccourcis et faites une recherche.

## Settings > Updates

updates-line = Les nouvelles versions proviennent de la page GitHub de Rustium Downloader
# Before the version number, such as "This version 0.1.0".
updates-this-version = Cette version
updates-not-checked = Pas encore vérifié
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Dernière vérification aujourd'hui à { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Dernière vérification le { $date }
updates-checked-earlier = Dernière vérification il y a un moment
# While it asks GitHub.
updates-checking = Vérification
updates-latest = Vous avez la dernière version
# { $version } is the new version, such as "0.2.0".
updates-newer = La version { $version } est disponible
# Button.
updates-get = Télécharger
updates-get-tip = Ouvre la page de la version
# Button.
updates-check-now = Vérifier maintenant
updates-check-now-tip = Demander la dernière version à GitHub
# Switch.
updates-automatic = Vérifier automatiquement
updates-automatic-note = Une fois par jour au démarrage de Rustium Downloader. Aucune donnée vous concernant n'est envoyée
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = Une nouvelle version est disponible
# { $version } is the new version, such as "0.2.0".
updates-ready = La version { $version } est prête. Retrouvez-la dans Paramètres > Mises à jour.
# When a check fails.
updates-error-unreadable = GitHub a envoyé une réponse que Rustium n'a pas pu lire
updates-error-no-curl = Impossible de vérifier : curl est absent de cet ordinateur
updates-error-none-published = Aucune version n'a encore été publiée
updates-error-unreachable = Rustium n'a pas pu joindre GitHub. Vérifiez la connexion et réessayez

## Settings > About

about-tagline = Un gestionnaire de téléchargement gratuit et open source pour Mac et Windows, développé en Rust
# Card title.
about-this-build = Détails de la version
about-version = Version
# The day this copy was built.
about-built = Compilation
about-commit = Commit
# When the build has no commit.
about-not-recorded = Non enregistré
about-licence = Licence
about-licence-note = Libre d'utilisation, de modification et de redistribution
about-open-source = Composants open source
# { $count } is how many open-source parts, such as 240.
about-open-source-note = { $count ->
    [one] { $count } crate, sous sa propre licence
   *[other] { $count } crates, chacune sous sa propre licence
}
# Buttons that open and close the list of open-source parts.
about-show = Afficher
about-hide = Masquer
about-notices-tip = Avis de tiers
# Card title.
about-find-us = Nous trouver
about-website = Site web
about-source = Code source et signalements
# Label beside "Rustium Browser".
about-coming-soon = Bientôt disponible
about-browser-note = La prochaine application de la famille. Suivez son avancée sur rustium.app.
about-support-title = Soutenir Rustium
about-support-note = Rustium Downloader est gratuit. Un don l'aide à le rester
# Button.
about-support = Soutenir

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = À venir
about-coming-01 = Files d'attente et planification : démarrer la nuit, s'arrêter à une heure donnée, éteindre l'ordinateur à la fin
about-coming-02 = Un collecteur qui récupère tous les liens d'une page
about-coming-03 = Des sommes de contrôle pour vérifier qu'un fichier terminé est intact
about-coming-04 = Une petite fenêtre qui reste au premier plan pendant que vous travaillez
about-coming-05 = Des règles par site : en-têtes, cookies et proxy
about-coming-06 = Importer votre liste depuis d'autres gestionnaires de téléchargement
about-coming-07 = Tous les réseaux à la fois sur Mac
about-coming-08 = Plus de langues
about-coming-09 = Une ligne de commande et une API locale pour les scripts et les assistants
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = Meilleure
prefs-quality-audio-only = Audio uniquement

## The speed test page.

speed-title = Test de débit
speed-subtitle = La vitesse réelle de vos réseaux
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = Téléchargement
speed-stage-upload = Upload
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = Le plus rapide : { $name }
speed-choose-then-start = Choisissez le mode de test, puis démarrez
speed-press-start = Cliquez sur Démarrer pour mesurer
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed } pour les téléchargements
speed-caption-uploads = { $speed } pour les uploads
speed-caption-idle = Ping, téléchargement et upload, réseau par réseau
# Buttons and their tooltips.
speed-stop = Arrêter
speed-stop-tip = Arrêter le test
speed-start = Démarrer
speed-test-again = Relancer le test
speed-start-tip = Démarrer le test de débit
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = Le test sur données mobiles utilise jusqu'à { $mb } Mo de votre forfait.
# The two ways to test, each a title with a line under it.
speed-mode-every = Chaque réseau
speed-mode-every-sub = Un par un, puis tous ensemble
speed-mode-one = Un seul réseau
speed-mode-one-sub = Choisissez lequel
# Title of the card for all networks at once.
speed-all-together = Tous ensemble
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent } %
speed-gain-note = par rapport au plus rapide seul
speed-failed = Impossible de joindre le serveur du test de débit sur ce réseau
# Labels over each figure in a network's card.
speed-result-download = Téléchargement
speed-result-upload = Upload
speed-result-ping = Ping
speed-result-for-downloads = Pour les téléchargements
# In place of a figure that is not there yet.
speed-measuring = Mesure en cours
speed-not-measured = Non mesuré
speed-waiting = En attente
# Button that makes the share picture, and its tooltip.
speed-share = Partager le résultat
speed-share-tip = Créer une image pour les réseaux sociaux : enregistrée, et copiée pour la coller
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = Enregistrée dans { $folder } et copiée
speed-show-in-folder = Afficher dans le dossier
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Mesuré avec les serveurs de test de débit de Cloudflare. Les téléchargements en cours utilisent les réseaux en même temps que le test.
speed-footnote = Mesuré avec les serveurs de test de débit de Cloudflare. Les résultats dépendent de l'ordinateur, de ses réseaux et de l'heure.

## The speed test's share picture: notifications once it is made.

picture-ready = Votre image de débit est prête
picture-copied = Elle est aussi copiée : collez-la dans une publication ou une conversation.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = Impossible de la copier ({ $error }). Ouvrez-la depuis le dossier pour la publier.
picture-failed = Impossible de créer l'image

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Un autre programme utilise le Presse-papiers
clip-not-cleared = Impossible de vider le Presse-papiers
clip-no-memory = Mémoire insuffisante pour l'image
clip-not-taken = Le Presse-papiers n'a pas accepté l'image

## The speed limits dialog.

limits-title = Limites de vitesse
# In place of a file name when the limits are for everything.
limits-all-downloads = Tous les téléchargements ensemble
limits-download = Téléchargement
limits-upload = Upload
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = Ko/s
limits-unit-mb = Mo/s
limits-unit-kb-tip = Kilooctets par seconde
limits-unit-mb-tip = Mégaoctets par seconde
# { $note } is one of the three limits-note messages below.
limits-help = 0 signifie sans limite. Utilisez les flèches, les touches Haut et Bas ou la molette de la souris. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = Un torrent n'a pas de répartition à choisir : il récupère des morceaux auprès de chaque pair trouvé, jusqu'à 128 à la fois. Ses limites ne peuvent pas descendre sous { $least }.
limits-note-web = Toutes les connexions de ce téléchargement restent ensemble sous cette limite.
limits-note-all = Les téléchargements web et les torrents restent ensemble sous une même limite de téléchargement. La limite d'upload concerne les torrents, qui envoient ce qu'ils ont pendant qu'ils téléchargent.
limits-connections = Connexions
# Button: the app picks the number of connections.
limits-connections-auto = Auto
limits-connections-auto-tip = Laisser Rustium choisir
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip = { $count ->
    [one] { $count } connexion pour ce téléchargement
   *[other] { $count } connexions pour ce téléchargement
}
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note = { $count ->
    [one] Nombre de morceaux du fichier récupérés en même temps. Auto en utilise { $count } sur chaque réseau.
   *[other] Nombre de morceaux du fichier récupérés en même temps. Auto en utilise { $count } sur chaque réseau.
}
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = Sans limite
limits-no-limit-tip = Efface les deux limites. Cliquez ensuite sur Appliquer
# Buttons; each is also its own tooltip.
limits-cancel = Annuler
limits-apply = Appliquer

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium sur votre TV
tv-open-address = Ouvrez cette adresse dans le navigateur de votre TV, téléphone ou ordinateur portable. Ils doivent être sur le même Wi-Fi que cet ordinateur.
tv-files-shared = { $count ->
    [one] { $count } fichier est diffusé.
   *[other] { $count } fichiers sont diffusés.
}
tv-stop-sharing = Arrêter la diffusion
tv-stop-sharing-tip = Arrêter la diffusion sur votre Wi-Fi
tv-choose-files = Choisir des fichiers
tv-choose-files-tip = Choisir quoi diffuser
# Button; also its own tooltip.
tv-done = OK

## Watch on your TV or phone: the address of one shared file.

home-title = Regarder sur votre TV ou téléphone
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Scannez avec votre téléphone, ou ouvrez cette adresse dans un navigateur sur le même Wi-Fi, pour regarder { $title } en diaporama.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = Scannez avec votre téléphone, ou ouvrez cette adresse dans un navigateur sur le même Wi-Fi, pour lire « { $title } ».
# { $title } is what plays, such as "4 files".
home-scan-in-order = Scannez avec votre téléphone, ou ouvrez cette adresse dans un navigateur sur le même Wi-Fi, pour lire { $title } dans l'ordre choisi.
home-tvs = TV sur votre réseau
home-play-on-tv = Lire sur la TV
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = Lire sur { $name }
home-play-started = La lecture devrait démarrer sur la TV dans un instant.
home-play-failed = La TV ne l'a pas accepté

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Rien de choisi pour l'instant
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } fichier choisi, lu dans cet ordre
       *[other] { $count } fichiers choisis, lus dans cet ordre
    }
stream-selected-video = 1 vidéo sélectionnée
stream-selected-song = 1 chanson sélectionnée
stream-selected-file = 1 fichier sélectionné
stream-selected-photos = { $count ->
    [one] { $count } photo sélectionnée
   *[other] { $count } photos sélectionnées
}
# The Stream button, with what it will stream.
stream-start = Diffuser
stream-start-video = Diffuser la vidéo
stream-start-song = Diffuser la chanson
stream-start-file = Diffuser le fichier
stream-start-photos = { $count ->
    [one] Diffuser { $count } photo
   *[other] Diffuser { $count } photos
}
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] Diffuser { $count } fichier
       *[other] Diffuser { $count } fichiers
    }
stream-start-tip = Lancer la diffusion
stream-cancel = Annuler
stream-cancel-tip = Quitter le mode diffusion
# Notification titles.
stream-share-failed = Impossible de lancer la diffusion
# { $name } is a file name.
stream-share-file-failed = Impossible de diffuser { $name }
# What a slideshow is called in home-scan-slideshow.
stream-photos-title = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } fichier
       *[other] { $count } fichiers
    }

## The Add dialog's video part.

video-look-for = Chercher une vidéo sur cette page
video-look-for-tip = Demander à yt-dlp si cette page contient une vidéo qu'il peut télécharger
video-looking = Recherche de la vidéo
video-try-again = Réessayer
video-try-again-tip = Rechercher à nouveau le lien
# After the uploader in the line under a playlist's title.
video-count = { $count ->
    [one] { $count } vidéo
   *[other] { $count } vidéos
}
video-live = Les vidéos en direct ne peuvent pas encore être téléchargées.
video-needs-sign-in = { $site } demande d'être connecté pour cette vidéo. Choisissez ci-dessous, dans Connexion, le navigateur où vous l'utilisez, puis réessayez.
video-setup-needed = Les téléchargements de vidéos ont besoin de quelques programmes d'aide gratuits (yt-dlp et ses outils), téléchargés une seule fois : { $size }. Chaque fichier est vérifié avant utilisation.
video-setup-get = Obtenir les outils vidéo
video-setup-tip = Les télécharger maintenant et vérifier chaque fichier avec sa somme de contrôle publiée
video-setup-running = Récupération des outils vidéo
video-setup-progress = { $done } sur { $total }
video-setup-starting = Démarrage
video-setup-failed = Impossible d'installer les outils vidéo : { $reason }
video-setup-first = Obtenez d'abord les outils vidéo, puis ajoutez la vidéo.
video-setup-first-title = Une étape d'abord
# Labels in front of each row of choices.
video-quality = Qualité
video-sound-only = Son uniquement
video-subtitles = Sous-titres
video-sign-in = Connexion
# The first quality button; the others are "1080p" and the like.
video-quality-best = Meilleure
video-quality-best-tip = La meilleure image et le meilleur son disponibles
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip = { $count ->
    [one] { $count } ligne d'image au maximum
   *[other] { $count } lignes d'image au maximum
}
video-quality-unreachable-tip = Cette vidéo n'existe pas dans cette qualité
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = Nécessite ffmpeg, qui est absent ; le son est conservé tel que le site le fournit
video-mp3-tip = Son uniquement, en fichier mp3
video-m4a-tip = Son uniquement, en fichier m4a (sans perte de qualité)
# Subtitle choice: none.
video-subtitles-off = Désactivés
video-subtitles-off-tip = Pas de sous-titres
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Générés par la reconnaissance vocale du site
video-subtitles-file-tip = Intégrés au fichier vidéo
# The subtitle choice for a playlist.
video-subtitles-english = Anglais, s'il y en a
# Sign-in choice: no browser.
video-sign-in-off = Désactivée
video-sign-in-tip = Pour les vidéos qui demandent d'être connecté. Utilise la connexion de ce navigateur, lue uniquement sur cet ordinateur. Désactivée sauf si vous choisissez un navigateur.
# The playlist checklist.
video-select-all = Tout sélectionner
video-select-all-tip = Cocher ou décocher toutes les vidéos de la liste
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen = { $count ->
    [one] { $count } sur { $total } choisie
   *[other] { $count } sur { $total } choisies
}
# { $title } is a video's title.
video-item-unavailable = { $title } (téléchargement impossible)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = Un seul réseau
video-one-network-tip = Les sites vidéo signent chaque lien pour une seule adresse Internet : une vidéo se télécharge donc via un seul réseau, pas tous.
video-no-ffmpeg = ffmpeg absent : formats à fichier unique seulement
video-ytdlp-checking = Recherche d'une version plus récente de yt-dlp
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp mis à jour vers la version { $version }
video-ytdlp-up-to-date = yt-dlp { $version }, à jour
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = Échec de la mise à jour : { $error }
video-check-update = Rechercher une mise à jour
video-update-tip = Chercher une version plus récente de yt-dlp maintenant. Les sites changent souvent, la vérification a donc aussi lieu une fois par jour.
# Notifications: each title, then its text.
video-still-looking-title = Recherche en cours
video-still-looking = Patientez un instant pendant la recherche de la vidéo.
video-cannot-download-title = Impossible de télécharger cette vidéo
video-nothing-chosen-title = Rien de sélectionné
video-nothing-chosen = Cochez au moins une vidéo.
video-add-failed-title = Impossible d'ajouter une vidéo
# When several video links are pasted at once; only the first opens.
video-links-left-out-title = { $count ->
    [one] { $count } lien vidéo a été ignoré
   *[other] { $count } liens vidéo ont été ignorés
}
video-links-left-out = Les liens vidéo s'ouvrent un par un, pour que vous puissiez choisir la qualité de chacun.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Navigateurs
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = L'extension de navigateur transmet les téléchargements et les vidéos à Rustium Downloader. Si un navigateur indique À réparer, cliquez sur Réparer.
integrations-no-browser = Aucun navigateur compatible trouvé. Rustium fonctionne avec Chrome, Edge, Brave, Opera, Vivaldi et Firefox.
integrations-get-extension = Obtenir l'extension
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = Ouvrir la page de l'extension pour { $browser }
integrations-repair = Réparer
integrations-repair-tip = Reconfigurer { $browser } et tester la connexion
integrations-repaired-title = Réparé
integrations-repaired = { $browser } peut joindre Rustium Downloader.
integrations-not-connected = { $browser } n'est toujours pas connecté
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader ne parvient pas à se localiser
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Action rapide du Finder
integrations-shell-explorer = Menu contextuel de l'Explorateur
integrations-shell-finder-repair-tip = Ajouter à nouveau l'action rapide du Finder
integrations-shell-explorer-repair-tip = Ajouter à nouveau l'entrée au menu contextuel de l'Explorateur
integrations-shell-ready = Prêt
integrations-shell-not-added = Non ajouté
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Faites un clic droit sur une vidéo ou une chanson et choisissez « { $label } ».
integrations-shell-added-title = Ajouté
integrations-shell-added = Faites un clic droit sur une vidéo ou une chanson pour la diffuser.
# { $error } is the reason, from the system.
integrations-shell-failed = Impossible d'ajouter les entrées ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Rien à diffuser
integrations-file-gone = Ce fichier n'existe plus.
integrations-share-failed = Impossible de lancer la diffusion
# { $name } is a file name.
integrations-share-file-failed = Impossible de diffuser { $name }

## Updates: the button in the status bar.

update-restart = Redémarrer pour mettre à jour
# { $version } is a version such as "0.5.0".
update-ready-tip = La version { $version } est prête : redémarrez pour l'installer
update-available = La version { $version } est disponible
update-available-tip = Ouvrir la page de la version

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Partager votre débit
# The two shapes of the picture, as on social apps.
picture-story = Story
picture-square = Carré
# Shown in place of the picture while it is drawn.
picture-making = Création de l'image
picture-note = Enregistrée dans votre dossier Images et copiée, prête à coller dans une publication.
# Button.
picture-save = Enregistrer et copier
# Button.
picture-cancel = Annuler

# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Téléphone (données mobiles)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Test de débit
# Above the big figure when every network was measured together.
card-all-networks = Tous les réseaux ensemble
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = Ethernet
card-net-phone = Données mobiles
card-net-other = Réseau
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = Tous ensemble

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
ask-placeholder = Tapez une commande en anglais, comme { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = Cliquez pour parler  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Écoute
# Shown beside the orb while spoken words are turned into text.
ask-thinking = Réflexion

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Tout suspendre
ask-cmd-resume-all = Tout reprendre
ask-cmd-pause = Suspendre { $name }
ask-cmd-resume = Reprendre { $name }
ask-cmd-cancel = Annuler { $name }
ask-cmd-finish-one = Quand se termine { $name }
ask-cmd-finish-all = Quand tout sera-t-il terminé
ask-cmd-left = Ce qu'il reste
ask-cmd-download-copied = Télécharger ce que j'ai copié
ask-cmd-stream = Diffuser { $name } sur la TV
ask-cmd-pick-stream = Choisir quoi regarder sur une TV ou un téléphone
ask-cmd-show-in-folder = Afficher { $name } dans son dossier
ask-cmd-open-folder = Ouvrir le dossier des téléchargements
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Limiter la vitesse à { $speed }
ask-cmd-no-limit = Retirer la limite de vitesse
ask-cmd-only-wifi = Utiliser uniquement le Wi-Fi
ask-cmd-every-network = Utiliser tous les réseaux
ask-cmd-help = Que puis-je dire
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = ce téléchargement
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = Aucune commande ne correspond
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = Aucune commande ne correspond. Essayez « { $first } » ou « { $second } »

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = Aucun téléchargement nommé « { $words } » dans la liste
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Indiquez aussi une vitesse, comme « { $example } »
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Indiquez lequel annuler, comme « { $example } »
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = Je ne sais pas quoi faire. Essayez « { $first } » ou « { $second } »

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = Ce téléchargement n'est plus dans la liste
ask-nothing-downloading = Aucun téléchargement en cours
ask-paused-count = { $count ->
    [one] { $count } téléchargement suspendu
   *[other] { $count } téléchargements suspendus
}
ask-nothing-paused = Rien n'est suspendu
ask-resumed-count = { $count ->
    [one] { $count } téléchargement repris
   *[other] { $count } téléchargements repris
}
ask-already-done = { $name } est déjà terminé
ask-already-paused = { $name } est déjà suspendu
ask-already-downloading = { $name } est déjà en cours
ask-paused-one = { $name } suspendu
ask-resumed-one = { $name } repris
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } est déjà terminé. Son menu permet de le retirer
ask-cancelled = { $name } annulé
ask-finish-done = { $name } est terminé
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } se termine dans environ { $time }
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } est suspendu, il reste { $size }
ask-finish-paused = { $name } est suspendu
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } s'est arrêté : { $reason }
ask-finish-queued = { $name } attend son tour
ask-finish-starting = { $name } démarre, pas encore d'estimation
# { $time } is a time from "About a time" below.
ask-all-finish-in = Tout se termine dans environ { $time }
ask-all-no-time = { $count ->
    [one] { $count } téléchargement en cours, pas encore d'estimation
   *[other] { $count } téléchargements en cours, pas encore d'estimation
}
ask-nothing-left = Plus rien. Tout est terminé
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left = { $count ->
    [one] { $count } téléchargement restant
   *[other] { $count } téléchargements restants
}
ask-left-size = { $count ->
    [one] { $count } téléchargement restant, encore { $size }
   *[other] { $count } téléchargements restants, encore { $size }
}
ask-left-time = { $count ->
    [one] { $count } téléchargement restant, environ { $time }
   *[other] { $count } téléchargements restants, environ { $time }
}
ask-left-size-time = { $count ->
    [one] { $count } téléchargement restant, encore { $size }, environ { $time }
   *[other] { $count } téléchargements restants, encore { $size }, environ { $time }
}
ask-no-link = Aucun lien de téléchargement dans le Presse-papiers
ask-bad-link = Impossible de télécharger ce lien
ask-started-count = { $count ->
    [one] { $count } téléchargement lancé
   *[other] { $count } téléchargements lancés
}
ask-still-downloading = { $name } est encore en cours de téléchargement
ask-cant-play = { $name } ne peut pas être lu sur une TV
ask-streaming = Diffusion de { $name }
ask-nothing-to-watch = Rien de terminé à regarder pour l'instant
ask-pick-watch = Choisissez quoi regarder
# The download's file was shown in its folder.
ask-showing = Affichage de { $name }
ask-opened-folder = Dossier des téléchargements ouvert
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Limite de vitesse : { $speed }
ask-limit-off = Aucune limite de vitesse
ask-no-wifi = Aucun réseau Wi-Fi sur cet ordinateur
ask-only-wifi-done = Utilisation du Wi-Fi uniquement
# Every network was turned on, and the computer has only one.
ask-one-network = Utilisation de votre seul réseau
# Every network was turned on. { $count } is 2 or more.
ask-all-networks = { $count ->
   *[other] Utilisation des { $count } réseaux
}
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = Essayez « { $first } », « { $second } » ou « { $third } »

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = une minute
ask-about-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = Je n'ai rien entendu. Cliquez sur l'orbe et parlez
# Words were heard but no command in them.
ask-heard-no-command = Aucune commande comprise
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = Appuyez sur { $key } pour annuler { $name }
ask-mic-off = L'accès au microphone est désactivé pour Rustium dans les paramètres du système
ask-no-mic = Aucun microphone trouvé
# { $error } is the reason, from the system, in English.
ask-hear-failed = Écoute impossible : { $error }
ask-voice-busy = Le modèle vocal est occupé
ask-voice-load-failed = Impossible de charger le modèle vocal

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Parler à Rustium
ask-offer-text = La voix fonctionne sur cet ordinateur. Rustium télécharge une seule fois un petit modèle vocal anglais ({ $size }, Moonshine Tiny, licence MIT) depuis le projet sherpa-onnx sur GitHub, le vérifie et le garde dans son propre dossier. Ce que vous dites n'est jamais enregistré ni envoyé.
# Button. Two spaces before the size.
ask-offer-turn-on = Activer la voix  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Réessayer  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Télécharger le modèle vocal une seule fois
# Button that closes the card.
ask-offer-not-now = Plus tard
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Continuer à taper les commandes  { $key } ferme la barre
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Activer la voix  { $size }, reste sur cet ordinateur
# Tooltip on that link.
ask-voice-on-tip = Dites vos commandes, hors connexion
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Cliquez sur l'orbe ou appuyez sur { $keys } pour parler
ask-voice-stop = Cliquez à nouveau sur l'orbe quand vous avez fini
# Link at the foot of the bar.
ask-voice-off = Désactiver la voix
# Tooltip on that link.
ask-voice-off-tip = Supprimer le modèle vocal
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Téléchargement du modèle vocal  { $percent } %
ask-voice-checking = Vérification du modèle vocal
# Beside the orb once the voice model is in place.
ask-voice-ready = La voix est prête. Cliquez sur l'orbe et parlez
# After Turn voice off.
ask-voice-removed = Voix désactivée. Le modèle a été supprimé

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } choisir
# { $key } is the Enter key's name.
ask-keys-run = { $key } exécuter
# { $key } is the Esc key's name.
ask-keys-close = { $key } fermer
ask-keys-cancel = { $key } annuler

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = Aucun dossier de données
ask-model-folder-failed = Impossible de créer le dossier de la voix : { $error }
ask-model-start-failed = Impossible de lancer le téléchargement : { $error }
ask-model-unreachable = Impossible de joindre GitHub : { $error }
ask-model-save-failed = Impossible d'enregistrer le modèle vocal : { $error }
ask-model-stopped = Le téléchargement s'est arrêté : { $error }
ask-model-too-big = Le fichier est plus gros que le modèle vocal ne devrait l'être
ask-model-bad-fingerprint = Le fichier ne correspondait pas à l'empreinte du modèle vocal, il a donc été supprimé
ask-model-unpack-failed = Impossible de décompresser le modèle vocal : { $error }
ask-model-open-failed = Impossible d'ouvrir le modèle vocal : { $error }
ask-model-read-failed = Impossible de lire le modèle vocal : { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = { $file } n'a pas la bonne taille dans le modèle vocal
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = { $file } ne correspond pas à son empreinte dans le modèle vocal
ask-model-missing-file = Il manquait un fichier au modèle vocal
ask-model-place-failed = Impossible d'installer le modèle vocal : { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = Connecté
handoff-state-add = Ajoutez l'extension
handoff-state-repair = À réparer
handoff-detail-cant-reach = { $browser } n'arrive pas à joindre Rustium Downloader : { $why }.
handoff-detail-version = Extension { $version }, dernier contact { $ago }.
handoff-detail-heard = Dernier contact { $ago }.
handoff-detail-still-added = Dernier contact { $ago }. L'extension est-elle toujours ajoutée à { $browser } ?
handoff-detail-ready = Rustium Downloader est prêt pour { $browser }. Ajoutez l'extension pour terminer.
handoff-ago-now = à l'instant
handoff-ago-minutes =
    { $count ->
        [one] il y a { $count } minute
       *[other] il y a { $count } minutes
    }
handoff-ago-hours =
    { $count ->
        [one] il y a { $count } heure
       *[other] il y a { $count } heures
    }
handoff-ago-days =
    { $count ->
        [one] il y a { $count } jour
       *[other] il y a { $count } jours
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Votre téléphone
phone-menu-line = Envoyez des liens depuis votre téléphone vers cet ordinateur et suivez leur téléchargement.
phone-none = Aucun téléphone associé pour l'instant.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Associer un téléphone
phone-pair-another = Associer un autre téléphone
phone-pair-tip = Afficher un code à scanner avec votre téléphone
phone-remove = Retirer
phone-remove-tip = Retirer ce téléphone. Il faudra l'associer à nouveau pour envoyer des liens.
phone-where = Sur le téléphone : Rustium Downloader, Paramètres, Votre ordinateur.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Dernière utilisation : à l'instant
phone-used-minutes =
    { $count ->
        [one] Dernière utilisation : il y a { $count } minute
       *[other] Dernière utilisation : il y a { $count } minutes
    }
phone-used-hours =
    { $count ->
        [one] Dernière utilisation : il y a { $count } heure
       *[other] Dernière utilisation : il y a { $count } heures
    }
phone-used-days =
    { $count ->
        [one] Dernière utilisation : hier
       *[other] Dernière utilisation : il y a { $count } jours
    }
# The pairing screen.
phone-pair-title = Associez votre téléphone
phone-pair-scan = Ouvrez Rustium Downloader sur votre téléphone, puis Paramètres, Votre ordinateur, et scannez ce code. L'appareil photo du téléphone fonctionne aussi.
phone-pair-once = Le code ne sert qu'une fois, pendant 10 minutes. Votre téléphone et cet ordinateur doivent être sur le même Wi-Fi.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Mémoriser ce téléphone
phone-remember-line = Sinon, cet ordinateur oublie le téléphone à la fermeture de Rustium Downloader.
# Under a phone paired without that tick.
phone-session = Oublié à la fermeture de Rustium Downloader
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = Pour un réseau domestique de confiance : la connexion sur votre propre Wi-Fi n'est pas chiffrée.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = Associé à { $phone }
phone-paired-line = Les liens envoyés depuis ce téléphone commencent à se télécharger ici.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = Depuis { $phone }
phone-no-network = Cet ordinateur n'est pas sur un réseau domestique. Connectez-le au même Wi-Fi que votre téléphone.
# { $error } is the computer's own reason, in English.
phone-link-failed = Impossible de démarrer la connexion pour les téléphones : { $error }
phone-no-data-folder = Rustium Downloader ne trouve pas son dossier de données.
