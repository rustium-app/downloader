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
unit-mbps = Mbps
# Milliseconds, for ping.
unit-ms = ms
# Short times.
time-seconds = { $s } s
time-minutes = { $m } min
time-minutes-seconds = { $m } min { $s } s
time-hours = { $h } h
time-hours-minutes = { $h } h { $m } min
# "12.4 MB of 340 MB"
format-progress = { $done } de { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = dom
weekday-mon = lun
weekday-tue = mar
weekday-wed = mié
weekday-thu = jue
weekday-fri = vie
weekday-sat = sáb
month-1 = ene
month-2 = feb
month-3 = mar
month-4 = abr
month-5 = may
month-6 = jun
month-7 = jul
month-8 = ago
month-9 = sep
month-10 = oct
month-11 = nov
month-12 = dic
# A short date: "18 Dec".
date-day-month = { $day } { $month }

## Key names in shortcuts on Windows (a Mac shows symbols). Use the names printed on keyboards
## in your language, for example Strg and Entf in German.

key-ctrl = Ctrl
key-alt = Alt
key-shift = Mayús
key-win = Win
key-esc = Esc
key-enter = Intro
key-delete = Supr
key-backspace = Retroceso
key-left = Izquierda
key-right = Derecha
key-space = Espacio

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Idioma de la computadora ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Límites de velocidad
status-speed-limits-tip = Limitar la velocidad de todas las descargas y subidas
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Límite ↓ { $down }
status-limit-up = Límite ↑ { $up }
status-limit-both = Límite ↓ { $down }  ↑ { $up }
status-no-network = Sin conexión a internet

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Agregar enlace
shortcut-paste-link = Pegar enlace
shortcut-open-torrent = Abrir archivo .torrent
shortcut-pause-all = Pausar todo
shortcut-resume-all = Reanudar todo
shortcut-speed-limits = Límites de velocidad
shortcut-stream-mode = Ver en la TV o el teléfono
# Opens the command bar where you type or say what you want.
shortcut-ask = Solo pregunta
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Pausar o reanudar
shortcut-open = Abrir
shortcut-reveal = Mostrar en la carpeta
shortcut-remove = Quitar de la lista
shortcut-stream = Transmitir a la TV o el teléfono
# Tabs of the details panel.
shortcut-tab-overview = Detalles: Resumen
shortcut-tab-flow = Detalles: Flujo
shortcut-tab-files = Detalles: Archivos
shortcut-tab-trackers = Detalles: Trackers
shortcut-dashboard = Panel
shortcut-speed-test = Prueba de velocidad
shortcut-all = Todas las descargas
shortcut-active = Descargando
shortcut-completed = Completadas
shortcut-videos = Videos
shortcut-music = Música
shortcut-documents = Documentos
shortcut-archives = Comprimidos
shortcut-programs = Programas
shortcut-images = Imágenes
shortcut-search = Buscar
# The time range of the dashboard's charts.
shortcut-range-24h = Panel: últimas 24 horas
shortcut-range-7d = Panel: últimos 7 días
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Activar o desactivar la red 1
shortcut-network-2 = Activar o desactivar la red 2
shortcut-network-3 = Activar o desactivar la red 3
shortcut-network-4 = Activar o desactivar la red 4
shortcut-network-5 = Activar o desactivar la red 5
# The Esc key.
shortcut-back = Cerrar detalles, salir del modo de transmisión o del recorrido
# Switches between the light and the dark look.
shortcut-theme = Claro u oscuro
shortcut-settings = Configuración
shortcut-shortcuts = Atajos de teclado
shortcut-tour = Hacer el recorrido
shortcut-close-settings = Cerrar Configuración
shortcut-mac-hide = Ocultar Rustium Downloader (Mac)
shortcut-mac-quit = Salir de Rustium Downloader (Mac)
shortcut-win-minimise = Minimizar la ventana
shortcut-win-maximise = Maximizar la ventana
shortcut-win-close = Cerrar la ventana
shortcut-confirm = Confirmar un cuadro de diálogo
shortcut-cancel = Cancelar un cuadro de diálogo
shortcut-tour-next = Recorrido: siguiente
shortcut-tour-back = Recorrido: atrás
shortcut-start-stream = Modo de transmisión: empezar a transmitir

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = Descargas
# Shortcuts that act on one download.
shortcut-group-selected = La descarga bajo el puntero o la que elegiste
shortcut-group-view = Navegación
shortcut-group-window = Ventana y app
shortcut-group-dialogs = Cuadros de diálogo, recorrido y modo de transmisión

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Atajos de teclado
# Placeholder in the sheet's search field.
sheet-search-placeholder = Buscar atajos
# Shown when the search finds nothing.
sheet-no-match = Ningún atajo coincide
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Todas las teclas en un solo lugar. Pasa el puntero sobre un botón para ver su tecla
# The same line on a Mac.
sheet-page-note-mac = Todas las teclas en un solo lugar. ⌘ es la tecla Comando
# Button that opens the sheet over the main window.
sheet-page-open = Abrir la lista
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Mostrar esta lista sobre la ventana principal  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Buscar actualizaciones…
menu-hide-app = Ocultar Rustium Downloader
menu-hide-others = Ocultar otros
menu-show-all = Mostrar todo
menu-quit = Salir de Rustium Downloader

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = Buscar descargas
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Pega un enlace web o Magnet
# Notification title; the reason comes below it.
app-link-failed-title = Ese enlace no se puede descargar
# Notification when the last network that is on is switched off.
app-only-network-title = Esta es tu única red
app-only-network = Rustium Downloader necesita al menos una red para descargar.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = No hay ningún enlace en el portapapeles
app-no-link = Copia un enlace de descarga y presiona Ctrl+V aquí.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Nada que transmitir aquí
app-cannot-stream = Solo se pueden transmitir videos, canciones y fotos ya descargados.

## Sidebar rows and the list's title for each view.

filter-all = Todas las descargas
filter-active = Descargando
filter-completed = Completadas

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Videos
kind-music = Música
kind-documents = Documentos
kind-archives = Comprimidos
kind-programs = Programas
kind-images = Imágenes
kind-other = Otros

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Apariencia clara
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Apariencia oscura
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Dejar de elegir qué transmitir
toolbar-tv-sharing = Transmitiendo en tu Wi-Fi. Haz clic para ver la dirección
toolbar-tv-choose = Elegir qué ver en una TV o un teléfono
toolbar-stream = Transmitir

## Sidebar.

# Group headings.
sidebar-library = Biblioteca
sidebar-kinds = Tipos
sidebar-networks = Redes
sidebar-dashboard = Panel
sidebar-speed-test = Prueba de velocidad
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = Usar { $name } para descargas

## The download list.

# Title of the list in stream mode.
list-stream-title = Elige qué transmitir
# Line under the title in stream mode.
list-stream-order-hint = Haz clic en lo que quieras reproducir en tu TV o teléfono, en el orden que prefieras. Vuelve a hacer clic para quitarlo.
# Line under the title before anything was added.
list-ready = Listo cuando quieras
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } elemento
       *[other] { $count } elementos
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $count } descargando a { $speed }
       *[other] { $count } descargando a { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = Aún no hay descargas
list-empty = Copia un enlace en cualquier lugar y presiona Ctrl+V, o agrega uno a mano.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Nada aquí
list-empty-filtered = Las descargas que coincidan con esta vista aparecerán aquí.
# Empty list in stream mode.
list-empty-stream-title = Nada que transmitir aquí
list-empty-stream = Se pueden transmitir videos, canciones y fotos ya descargados. Aparecerán aquí.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Pegar enlace
list-add-link = Agregar enlace
list-open-torrent = Abrir .torrent
# Tooltip of the Open .torrent button.
list-open-torrent-tip = Abrir archivo .torrent

## One download in the list.

# Badges next to the name.
row-paused = En pausa
row-queued = En cola
row-failed = Error
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] por { $count } red
       *[other] por { $count } redes
    }
row-torrent-details = Obteniendo los detalles del torrent
row-video-details = Obteniendo los detalles del video
row-video-needs-sign-in = Requiere iniciar sesión: elige tu navegador en Inicio de sesión de Agregar descarga y vuelve a intentarlo
row-connecting = Conectando
row-checking = Verificando los archivos en el disco
row-finding-peers = Buscando pares
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } par
       *[other] { $count } pares
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } para terminar
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = límite { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Abrir
# Tooltips of the row's small buttons.
row-reveal-tip = Mostrar en la carpeta
row-resume-tip = Reanudar
row-retry-tip = Reintentar
row-pause-tip = Pausar
row-remove-tip = Quitar de la lista (conserva el archivo)

## A download's right-click menu.

rowmenu-open = Abrir
rowmenu-pause = Pausar
rowmenu-resume = Reanudar
# Resume for a download that failed.
rowmenu-retry = Reintentar
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Forzar inicio
rowmenu-reconnect = Reconectar con los pares
# Checks a torrent's files on disk again.
rowmenu-recheck = Forzar verificación
# Submenus for this download's own speed limits.
rowmenu-download-limit = Límite de descarga
rowmenu-upload-limit = Límite de subida
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = Límite de descarga: { $limit }
rowmenu-upload-limit-set = Límite de subida: { $limit }
rowmenu-no-limit = Sin límite
# Opens the speed limits dialog for this download.
rowmenu-set-number = Elegir un valor...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Conexiones
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Conexiones: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] Automático ({ $count } por red)
       *[other] Automático ({ $count } por red)
    }
rowmenu-reveal = Mostrar en la carpeta
rowmenu-copy-link = Copiar enlace
rowmenu-copy-magnet = Copiar enlace Magnet
# Opens the details panel.
rowmenu-details = Detalles
rowmenu-remove-from-list = Quitar de la lista
rowmenu-remove-delete = Quitar y eliminar el archivo
# Takes an unfinished download off the list.
rowmenu-remove = Quitar
# Notification after Copy link.
rowmenu-link-copied = El enlace está en el portapapeles.

## The dialog that asks before a finished file is deleted.

remove-title = ¿Eliminar este archivo?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" se eliminará de esta computadora y se quitará de la lista. Esta acción no se puede deshacer.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Mantener archivo
# Button that deletes the file.
remove-delete = Eliminar
remove-delete-tip = Eliminar el archivo

## The Add link dialog.

add-title = Agregar descarga
# Note under the link field.
add-help = Los enlaces web se reparten entre todas tus redes conectadas. Los enlaces Magnet y los archivos .torrent se descargan como torrents. También puedes soltar archivos .torrent en la ventana.
# The same note in editions that download from video sites.
add-help-video = Los enlaces web se reparten entre todas tus redes conectadas. Los enlaces de YouTube, Instagram, TikTok y otros sitios de video muestran sus opciones aquí. Los enlaces Magnet y los archivos .torrent se descargan como torrents.
# Button.
add-open-torrent = Abrir archivo .torrent
add-open-torrent-tip = Elegir archivos .torrent en esta computadora
# Buttons (each tooltip says the same).
add-cancel = Cancelar
add-download = Descargar

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Abrir
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name } no se puede descargar
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] Ese no es un archivo .torrent
       *[other] Algunos archivos no son .torrent
    }
torrent-not-torrent = Aquí solo se pueden abrir archivos .torrent. Para un enlace web o Magnet, usa Agregar enlace.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Minimizar
window-maximise = Maximizar
window-restore = Restaurar
window-close = Cerrar

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } de { $total }
tour-welcome-title = Te damos la bienvenida a Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Aquí tienes un recorrido rápido. Dura alrededor de un minuto y puedes repetirlo cuando quieras con el botón ?.
tour-add-title = Agregar descarga
tour-add = Pega aquí un enlace web o un enlace Magnet, o abre un archivo .torrent. Los atajos son Ctrl+N y Ctrl+O, y también puedes soltar archivos .torrent en la ventana.
tour-pause-title = Pausar o reanudar todo
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = El botón ámbar pausa todas las descargas. El verde las reanuda desde donde se quedaron.
tour-tv-title = Ver en tu TV o teléfono
tour-tv = Presiona TV, marca un video o hasta 20 fotos en la lista y luego escanea el código QR con tu teléfono o abre la dirección en el navegador de tu TV.
tour-search-title = Buscar una descarga
tour-search = Escribe parte de un nombre para filtrar la lista. Con Ctrl+F llegas aquí.
tour-sidebar-title = Explora tus descargas
tour-sidebar = Mira lo que se está descargando o lo que ya terminó, o solo tus videos, música, fotos y más. Abajo están tus redes: Rustium Downloader puede repartir una descarga web entre todas ellas, y puedes desactivar cualquiera.
tour-details-title = Detalles de la descarga
tour-details = Haz clic en una descarga para ver su mapa de partes, velocidad, pares y archivos.
tour-replay-title = Repetir este recorrido
tour-replay = Presiona ? cuando quieras para ver este recorrido otra vez. ¡Disfruta Rustium Downloader!
# Buttons on the cards (each tooltip says the same).
tour-start = Empezar el recorrido
tour-finish = Finalizar
tour-next = Siguiente
tour-not-now = Ahora no
tour-skip = Omitir recorrido
tour-back = Atrás

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Panel
# Under the title while nothing downloads.
dash-summary-idle = No se está descargando nada
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $count } descargando a { $speed }
       *[other] { $count } descargando a { $speed }
    }
# Button that opens the speed test.
dash-speed-test = Prueba de velocidad

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Progreso general
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } para terminar
dash-progress-working-out-size = Calculando el tamaño
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = Esperando datos
dash-progress-all-finished = Todo se completó
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = Nada más por descargar
dash-progress-nothing-running = Nada en curso
# "it" is the glass ball.
dash-progress-start-hint = Inicia una descarga

## Dashboard card: live speed.

dash-speed-title = Velocidad
# Under the title: what the chart covers.
dash-speed-span = Últimos 3 minutos
# Above the live download and upload speeds.
dash-speed-download = Descarga
dash-speed-upload = Subida

## Dashboard card: downloaded over time.

dash-history-title = Historial de descargas
# Buttons that pick what the chart covers.
dash-range-24h = 24 horas
dash-range-7d = 7 días
# Tooltips on those buttons.
dash-range-24h-tip = Últimas 24 horas
dash-range-7d-tip = Últimos 7 días
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = { $size } en 24 horas
dash-history-total-7d = { $size } en 7 días

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Resultados
# Under the number of finished downloads.
dash-results-finished = Completadas
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = Con fallos
dash-results-none-finished = Nada completado aún
dash-results-none-stuck = Nada atascado
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } necesita atención
       *[other] { $count } necesitan atención
    }

## Dashboard card: downloaded and left.

dash-left-title = Descargado y restante
# Under the amount on disk.
dash-left-downloaded = Descargado
# Under the amount still to come.
dash-left-to-go = Por descargar
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } para terminar
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } en pausa
       *[other] { $count } en pausa
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Agregadas por día
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Torrents

## Dashboard card: the hours grid.

dash-busy-title = Cuándo descargas
dash-busy-note = Cuanto más clara la hora, más datos

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Velocidad en los últimos 10 minutos
dash-ridges-empty = Las crestas aparecen mientras algo se descarga
dash-ridges-note = Más alto, más tiempo a esa velocidad

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = De dónde vino
dash-sources-empty = Los sitios aparecen aquí
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Pares de torrent
dash-networks-title = Por red
dash-networks-empty = Ninguna red encontrada
dash-biggest-title = Descargas más grandes

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Hoy
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = En { $time }
tile-week = Últimos 7 días
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] En { $count } día
       *[other] En { $count } días
    }
tile-average = Promedio
tile-average-note = Hoy, al descargar
tile-peak = Máxima
tile-peak-note = Récord de hoy
tile-time-left = Restante
# Stands in for the number when there is none.
tile-none = Ninguno
tile-left-idle = Nada en curso
# { $count } downloads are running.
tile-left-running =
    { $count ->
        [one] { $count } en curso
       *[other] { $count } en curso
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } baja
       *[other] { $running } bajan
    }, { $waiting ->
        [one] { $waiting } en cola
       *[other] { $waiting } en cola
    }
# Time saved by downloading each file over several connections at once.
tile-saved = Ahorro máximo
tile-saved-note = Al dividir archivos
tile-connections = Conexiones
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = { $speed } cada una
tile-connections-none = Ninguna abierta
tile-peers = Pares
tile-peers-none = Sin torrents
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] En { $count } torrent
       *[other] En { $count } torrents
    }
tile-uploaded = Subido hoy
tile-uploaded-note = A los pares
# Uploaded against downloaded, such as "0.25".
tile-ratio = Devuelto
tile-ratio-note = Por 1 descargado
# The number is a time of day, such as "14:00".
tile-busiest = Mejor hora
# Under "None" when nothing was downloaded.
tile-busiest-none = En 24 horas
tile-added = Agregadas hoy
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] { $count } en la lista
       *[other] { $count } en la lista
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Ahora
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = Hace { $time }
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Nada agregado
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } descarga
       *[other] { $count } descargas
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Inicio
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $speed }  a los { $time }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = Historial de velocidad
history-hint = Haz clic en una para ver su gráfico
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = Hasta { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = Máxima
# { $time } such as "4 min".
history-ran = Duró { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Transmitir
details-stream-photos = Transmitir fotos
details-stream-tip = Ver en tu TV o teléfono por Wi-Fi
details-close-tip = Cerrar detalles
# Tabs.
details-tab-overview = Resumen
details-tab-flow = Flujo
details-tab-files = Archivos
details-tab-trackers = Trackers
# The download's state, beside its name.
details-state-queued = En cola
details-state-connecting = Conectando
details-state-downloading = Descargando
details-state-paused = En pausa
details-state-finished = Completada
details-state-failed = Interrumpida por un error
# Key under the strip that shows which parts of the file are done.
details-legend-done = Completado
details-legend-arriving = Llegando ahora
details-legend-missing = Faltante
details-legend-not-yet = Aún no
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $count } pieza de { $size }
       *[other] { $count } piezas de { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] Repartida en { $count } conexión
       *[other] Repartida en { $count } conexiones
    }
details-map-resumable = Se puede pausar y reanudar
# Said in place of the strip.
details-map-no-size = El servidor no indicó el tamaño del archivo, así que no hay mapa de partes.
details-map-waiting = El mapa de partes aparece en cuanto empiezan a llegar datos.
details-map-idle = El mapa de partes aparece cuando esta descarga está en curso.
# Labels over the numbers under the strip.
details-downloaded = Descargado
details-download-speed = Velocidad de descarga
details-upload-speed = Velocidad de subida
details-speed = Velocidad
details-time-left = Tiempo restante
details-peers = Pares
details-seeds = Semillas
details-peers-found = Pares encontrados
details-uploaded = Subido
details-connections = Conexiones
details-networks = Redes
# The web server the file comes from.
details-server = Servidor
details-resume = Pausar y reanudar
# When the download was added.
details-added = Agregada
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (límite { $limit })
details-checking = Verificando archivos
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } conectado
       *[other] { $count } conectados
    }
# Under "Pause and resume".
details-supported = Disponible
details-not-supported = No disponible
# Under "Added".
details-added-now = Hace un momento
details-added-minutes =
    { $count ->
        [one] Hace { $count } minuto
       *[other] Hace { $count } minutos
    }
details-added-hours =
    { $count ->
        [one] Hace { $count } hora
       *[other] Hace { $count } horas
    }
details-added-days =
    { $count ->
        [one] Hace { $count } día
       *[other] Hace { $count } días
    }
details-files-empty = La lista de archivos llega con los detalles del torrent desde otros pares.
details-trackers-empty = Este torrent no tiene trackers, así que Rustium Downloader busca pares mediante la red DHT.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Redes
flow-caption-connections = Conexiones
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] abierta
       *[other] abiertas
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] usada
       *[other] usadas
    }
flow-caption-file = Archivo
flow-caption-files = Archivos
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = de { $size }
flow-caption-peers = Pares
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] conectado
       *[other] conectados
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] envió datos
       *[other] enviaron datos
    }
flow-caption-pieces = Piezas
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = de { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Conexión { $number }
flow-earlier-connections = Conexiones anteriores
flow-other-connections = Otras conexiones
# Peers grouped together after the busiest few.
flow-other-peers = Otros pares
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] { $count } archivo más
       *[other] { $count } archivos más
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Piezas
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Enviando
flow-sent = Enviado
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } par
       *[other] { $figure } · { $count } pares
    }
flow-nothing-received = Aún no se recibió nada de los pares
flow-nothing-sent = Aún no se envió nada a otros pares
# Said in place of the picture.
flow-empty-torrent = El flujo aparece en cuanto los pares empiezan a enviar datos.
flow-empty-web = El flujo aparece en cuanto empiezan a llegar datos.
flow-empty-video = Las descargas de video usan una sola red, así que no hay reparto que mostrar.
flow-empty-idle = El flujo se muestra mientras esta descarga está en curso.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Configuración de Rustium Downloader
# The title at the top of the Settings window.
settings-title = Configuración
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Versión { $version }
settings-section-general = General
settings-section-downloads = Descargas
settings-section-networks = Redes
settings-section-browser = Navegador
settings-section-video-sites = Sitios de video
settings-section-torrents = Torrents
settings-section-sharing = TV y teléfono
settings-section-shortcuts = Atajos
settings-section-help = Ayuda y recorrido
settings-section-updates = Actualizaciones
settings-section-about = Acerca de
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Buscar atajos
# Row title, shared by the torrent port and the home sharing port.
settings-port = Puerto

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Cambiar
# Tooltip of the Change button.
settings-folder-change-tip = Elegir otra carpeta
# Tooltip of the folder icon button.
settings-folder-open-tip = Abrir esta carpeta
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Volver a usar la carpeta principal
# Button in the system's folder picker.
settings-folder-pick = Usar esta carpeta

## Settings > General

settings-general-line = Cómo se inicia y se cierra Rustium Downloader, y cómo te mantiene al tanto
# Card title.
settings-general-starting = Inicio y cierre
# Switch on a Mac.
settings-general-start-mac = Iniciar con la Mac
# Switch on Windows.
settings-general-start-computer = Iniciar con la computadora
settings-general-start-note = Se abre en segundo plano al iniciar sesión, para que las descargas continúen
settings-general-tray = Mantener en la bandeja
settings-general-tray-note = Al cerrar la ventana, la app y sus descargas siguen en ejecución
# Card title.
settings-general-notifications = Notificaciones
settings-general-notify = Avisarme cuando termine una descarga
settings-general-notify-note = Una nota breve en la esquina de la ventana
settings-general-language = Idioma
settings-general-language-note = Los textos de la app

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] Descarga completada
       *[other] { $count } descargas completadas
    }

## Settings > Downloads

settings-downloads-line = Dónde se guardan los archivos completados y cuánto se esfuerza Rustium en ellos
# Card title.
settings-downloads-where = Dónde van los archivos
settings-downloads-main = Carpeta principal
settings-downloads-main-note = Todo va aquí, salvo los tipos que tengan su propia carpeta
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Igual que la carpeta principal
# Card title.
settings-downloads-speed = Velocidad y persistencia
# How many downloads run at the same time.
settings-downloads-at-once = Descargas a la vez
settings-downloads-at-once-note = Las demás esperan su turno en la cola
settings-downloads-connections = Conexiones por red
settings-downloads-connections-note = Cada descarga web abre esta cantidad en cada red activada
settings-downloads-retries = Reintentos
settings-downloads-retries-note = Cuántas veces una conexión interrumpida vuelve a intentarlo antes de rendirse
settings-downloads-apply-note = Los cambios se aplican al instante. Las descargas en curso adoptan el nuevo número de conexiones en unos segundos.

## Settings > Video sites (only in editions with video sites)

settings-video-line = Para enlaces de YouTube, Instagram, Facebook, TikTok y X
# Card title.
settings-video-saving = Guardar videos
settings-video-folder = Carpeta
settings-video-folder-own = Aquí van los videos de sitios
settings-video-folder-same = Igual que tu carpeta Videos
settings-video-quality = Calidad
settings-video-quality-note = Se usa cuando un enlace ofrece varias. Aun así, puedes elegir otra para un video
settings-video-rights = Descarga solo lo que tengas derecho a conservar. Algunos sitios no permiten descargas en sus condiciones.

## Settings > Networks

settings-networks-line = Rustium puede descargar un archivo por todas tus conexiones a la vez
# Card title.
settings-networks-all = Todas las redes a la vez
# Switch.
settings-networks-combine = Combinar redes
settings-networks-combine-note = Reparte cada descarga web entre Wi-Fi, Ethernet y un teléfono conectado a la vez
# Row title, before a choice of networks.
settings-networks-only = Usar solo
settings-networks-only-note = Las descargas usan solo esta red
# Card title.
settings-networks-yours = Tus redes
settings-networks-none = Aún no se encontraron redes. Las descargas usan la conexión habitual de esta computadora.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } transferidos
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count } descarga en curso
       *[other] { $ip }  ·  { $count } descargas en curso
    }
settings-networks-last-on = La última red activada siempre queda activada, para que las descargas tengan una salida. Los torrents usan la ruta habitual de la computadora.

## Settings > Browser

settings-browser-line = Haz clic derecho en cualquier enlace y elige Descargar con Rustium Downloader
# Card title.
settings-browser-card = Extensión en cada navegador
# A browser's state.
settings-browser-connected = Conectado
settings-browser-not-connected = No conectado
settings-browser-not-installed = No está en esta computadora
# The extension worked in this browser before and something broke since.
settings-browser-broken = No funciona
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } ya no llega a Rustium Downloader.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Próximamente
settings-browser-firefox-note = Firefox solo agrega complementos que Mozilla ya revisó. El nuestro está en camino.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Conectar
settings-browser-connect-tip = Configurar { $browser } y agregar la extensión
settings-browser-reinstall = Reinstalar
settings-browser-reinstall-tip = Volver a configurar { $browser } y agregar la extensión de nuevo
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Otro navegador basado en Chromium
settings-browser-other-note = Agrega la extensión a mano. Funciona en la mayoría.
settings-browser-get-file = Obtener el archivo de la extensión
settings-browser-get-file-tip = Guardar la extensión y ver cómo agregarla
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Clic derecho en archivos
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Volver a agregar
settings-browser-privacy = La extensión pasa los enlaces directamente a la app en esta computadora. No abre ningún puerto de red ni envía nada a ningún otro lugar.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Agregar la extensión a { $browser }
ext-steps-title-other = Agregar la extensión a tu navegador
ext-steps-open = En { $browser }, abre { $page }.
ext-steps-open-other = Abre la página de extensiones de tu navegador. En la mayoría de los navegadores es { $page }.
ext-steps-open-button = Abrir la página
ext-steps-open-tip = Abrir { $page } en { $browser }
ext-steps-developer = Activa el Modo Desarrollador.
ext-steps-load = Elige Cargar descomprimida y luego selecciona esta carpeta:
ext-steps-show-folder = Mostrar la carpeta
ext-steps-show-folder-tip = Abrir la carpeta con la extensión
ext-steps-done = Luego vuelve aquí: { $browser } mostrará Conectado cuando la extensión esté agregada.
ext-steps-done-other = Luego haz clic en el botón de la extensión en tu navegador: dirá Conectado cuando llegue a Rustium Downloader.
ext-steps-github = La misma extensión viene con cada versión en GitHub, junto con su suma SHA-256.
ext-steps-github-button = Página de la versión
ext-steps-github-tip = Abrir la página de la versión en GitHub
# { $error } is the computer's own reason, in English.
ext-save-failed = No se pudo guardar la extensión: { $error }
ext-open-failed = No se pudo abrir { $browser }: { $error }

## Settings > Torrents

settings-torrents-line = Enlaces Magnet y archivos .torrent
# Card title.
settings-torrents-peers = Buscar pares
# Switch.
settings-torrents-incoming = Permitir que los pares se conecten a ti
settings-torrents-incoming-note = Ayuda a los torrents con pocos pares. Es posible que tu computadora te pida permitirlo en la red
# Note under the port.
settings-torrents-later = Se aplica la próxima vez que se inicie Rustium Downloader
settings-torrents-dht = DHT
settings-torrents-dht-note = Encuentra pares sin tracker. Se aplica la próxima vez que se inicie Rustium Downloader
# Card title.
settings-torrents-seeding = Subir después de terminar
settings-torrents-seeding-note = Rustium sale del enjambre en cuanto termina un torrent. Estos límites se guardan ahora y se aplicarán cuando la subida después de terminar esté disponible.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Seguir subiendo hasta haber devuelto
settings-torrents-ratio-none = Detener de inmediato
settings-torrents-ratio-half = La mitad
settings-torrents-ratio-all = Todo
settings-torrents-ratio-twice = El doble
# Row title; the choices below are times.
settings-torrents-time = O durante un máximo de
settings-torrents-time-none = Sin límite
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } hora
       *[other] { $count } horas
    }

## Settings > TV and phone

settings-sharing-line = Mira lo que descargaste en cualquier navegador conectado al mismo Wi-Fi
# Card title.
settings-sharing-home = Transmisión en casa
settings-sharing-name = Nombre en TVs y teléfonos
settings-sharing-name-note = Déjalo vacío para usar el nombre de esta computadora
settings-sharing-port-note = Si está ocupado, Rustium prueba los siguientes
settings-sharing-apply = Los cambios se aplican la próxima vez que empieces a transmitir.
# Card title.
settings-sharing-privacy = Privacidad en Wi-Fi
settings-sharing-privacy-note = Mientras transmites, cualquiera en el mismo Wi-Fi puede abrir los archivos que elegiste, y solo esos. Hazlo en casa o en el trabajo, y deja de transmitir en redes Wi-Fi públicas. Nada sale de tu red.

## Settings > Help and tour

settings-help-line = Guías breves de cada parte de Rustium Downloader
settings-help-tour = El recorrido guiado
settings-help-tour-note = Muestra cada parte de la ventana principal, una por una
# Button.
settings-help-tour-button = Hacer el recorrido
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = Un recorrido de un minuto por la ventana principal  { $key }
# Button above a guide.
settings-help-back = Todas las guías
settings-help-back-tip = Volver a la lista de guías
# Settings > Help: a card for when something goes wrong.
settings-help-report = ¿Algo salió mal?
settings-help-report-note = Copia un informe de lo que hizo la app últimamente y pégalo en un correo o un mensaje. Incluye sitios y velocidades, nunca enlaces completos, nombres de archivos ni carpetas.
# Button.
settings-help-report-button = Copiar informe
# The button's label for a moment after it is pressed.
settings-help-report-copied = Copiado
# Tooltip of the button.
settings-help-report-tip = Pone el informe en el portapapeles. No se envía nada por sí solo.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = Agregar descarga
help-add-line = Enlaces, enlaces pegados y archivos soltados
help-add-step-1 = Copia un enlace de descarga en cualquier lugar y presiona Ctrl+V en la app. Empieza al instante.
help-add-step-2 = O presiona el botón + (Ctrl+N), pega el enlace y presiona Descargar.
help-add-step-3 = Suelta archivos .torrent en la ventana, o ábrelos con Ctrl+O.
help-add-step-4 = Los archivos completados se guardan en tu carpeta Descargas. En Configuración > Descargas puedes darle a cada tipo su propia carpeta.
help-pause-title = Pausar, reanudar y reintentar
help-pause-line = Las descargas continúan donde se quedaron
help-pause-step-1 = Pausa una descarga con su botón de pausa, o presiona Ctrl+P con el puntero sobre ella.
help-pause-step-2 = Pausar todo (Ctrl+Shift+P) y Reanudar todo (Ctrl+Shift+R) están en la barra de título.
help-pause-step-3 = Una descarga con error muestra un botón para reintentar. Cierra Rustium cuando quieras: las descargas sin terminar vuelven en pausa.
help-networks-title = Todas las redes a la vez
help-networks-line = Wi-Fi, Ethernet y un teléfono para un solo archivo
help-networks-step-1 = Conecta una segunda red: Ethernet, o tu teléfono por anclaje a red USB.
help-networks-step-2 = Rustium la detecta en unos segundos y reparte cada descarga web entre todas.
help-networks-step-3 = Desactiva una red en la barra lateral, o desactiva Combinar redes en Configuración > Redes para usar solo una.
help-networks-step-4 = La barra de estado muestra el color y la velocidad de cada red.
help-tv-title = Ver en tu TV o teléfono
help-tv-line = Transmite videos, canciones y fotos ya descargados
help-tv-step-1 = Presiona el botón TV (Ctrl+T). La lista muestra lo que se puede transmitir.
help-tv-step-2 = Marca un video o una canción, o hasta 20 fotos, y presiona Empezar a transmitir.
help-tv-step-3 = Escanea el código QR con tu teléfono o abre la dirección en el navegador de tu TV. Ambos deben estar en el mismo Wi-Fi.
help-tv-step-4 = Presiona otra vez el botón TV para dejar de transmitir.
help-torrents-title = Torrents
help-torrents-line = Enlaces Magnet y archivos .torrent
help-torrents-step-1 = Pega un enlace Magnet como cualquier otro enlace, o abre un archivo .torrent.
help-torrents-step-2 = Haz clic derecho en un torrent para reconectar con sus pares, verificar otra vez sus datos o forzar su inicio.
help-torrents-step-3 = El panel de detalles muestra sus pares, archivos y trackers.
help-limits-title = Límites de velocidad
help-limits-line = Deja espacio para todo lo demás
help-limits-step-1 = Presiona Límites de velocidad en la barra de estado (Ctrl+L) para limitar todas las descargas y subidas.
help-limits-step-2 = Haz clic derecho en una descarga para darle su propio límite o cambiar cuántas conexiones usa.
help-dashboard-title = El panel
help-dashboard-line = Cuánto, qué tan rápido y desde dónde
help-dashboard-step-1 = Ábrelo desde la parte superior de la barra lateral (Ctrl+0).
help-dashboard-step-2 = Mira el progreso general, la velocidad de los últimos minutos y lo que descargaste por día o por hora.
help-extension-title = La extensión del navegador
help-extension-line = Haz clic derecho en cualquier enlace de tu navegador
help-extension-step-1 = En Configuración > Navegador, presiona Conectar junto a tu navegador.
help-extension-step-2 = Haz clic derecho en un enlace, una imagen o un video y elige Descargar con Rustium Downloader.
help-extension-step-3 = Si un navegador deja de funcionar, presiona Reinstalar ahí.
help-video-title = Videos de sitios
help-video-line = YouTube, Instagram, Facebook, TikTok y X
help-video-step-1 = Copia el enlace de la página y pégalo en Rustium.
help-video-step-2 = Elige una calidad o solo audio. En Configuración > Sitios de video se define la opción habitual.
help-video-step-3 = Para una lista de reproducción, marca los videos que quieras.
help-keys-title = Atajos de teclado
help-keys-line = Todas las teclas y dónde encontrarlas
help-keys-step-1 = Pasa el puntero sobre cualquier botón para ver qué hace y cuál es su tecla.
help-keys-step-2 = Presiona Ctrl+/ para ver la lista completa, o abre Configuración > Atajos y busca ahí.

## Settings > Updates

updates-line = Las versiones nuevas vienen de las publicaciones de Rustium Downloader en GitHub
# Before the version number, such as "This version 0.1.0".
updates-this-version = Esta versión
updates-not-checked = Todavía no se buscó
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Última búsqueda: hoy a las { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Última búsqueda: { $date }
updates-checked-earlier = Última búsqueda: hace un tiempo
# While it asks GitHub.
updates-checking = Buscando
updates-latest = Tienes la versión más reciente
# { $version } is the new version, such as "0.2.0".
updates-newer = Ya salió la versión { $version }
# Button.
updates-get = Obtener
updates-get-tip = Abrir la página de la versión
# Button.
updates-check-now = Buscar ahora
updates-check-now-tip = Preguntar a GitHub por la versión más reciente
# Switch.
updates-automatic = Buscar automáticamente
updates-automatic-note = Una vez al día, al iniciar Rustium Downloader. No se envía nada sobre ti
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = Hay una versión nueva
# { $version } is the new version, such as "0.2.0".
updates-ready = La versión { $version } está lista. La encontrarás en Configuración > Actualizaciones.
# When a check fails.
updates-error-unreadable = GitHub envió una respuesta que Rustium no pudo leer
updates-error-no-curl = Esta computadora no tiene curl para buscar actualizaciones
updates-error-none-published = Aún no hay ninguna versión publicada
updates-error-unreachable = Rustium no pudo conectarse con GitHub. Revisa la conexión y vuelve a intentarlo

## Settings > About

about-tagline = Un gestor de descargas gratuito y de código abierto para Mac y Windows, escrito en Rust
# Card title.
about-this-build = Esta compilación
about-version = Versión
# The day this copy was built.
about-built = Compilada
about-commit = Commit
# When the build has no commit.
about-not-recorded = Sin registrar
about-licence = Licencia
about-licence-note = Libre para usar, modificar y distribuir
about-open-source = Componentes de código abierto
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } paquete, cada uno con su propia licencia
       *[other] { $count } paquetes, cada uno con su propia licencia
    }
# Buttons that open and close the list of open-source parts.
about-show = Mostrar
about-hide = Ocultar
about-notices-tip = Avisos de terceros
# Card title.
about-find-us = Encuéntranos
about-website = Sitio web
about-source = Código fuente e incidencias
# Label beside "Rustium Browser".
about-coming-soon = Próximamente
about-browser-note = La próxima app de la familia. Síguela en rustium.app.
about-support-title = Apoya a Rustium
about-support-note = Rustium Downloader es gratis. Una donación ayuda a que siga así
# Button.
about-support = Apoyar

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = Lo que viene
about-coming-01 = Colas y horarios: empezar de noche, detenerse a una hora fija, apagar al terminar
about-coming-02 = Un capturador de enlaces que reúne todos los enlaces de una página
about-coming-03 = Sumas de verificación para comprobar que un archivo descargado está intacto
about-coming-04 = Una ventana pequeña que queda siempre encima mientras trabajas
about-coming-05 = Reglas por sitio: encabezados, cookies y proxy
about-coming-06 = Trae tu lista desde otros gestores de descargas
about-coming-07 = Todas las redes a la vez en la Mac
about-coming-08 = Más idiomas
about-coming-09 = Una línea de comandos y una API local para scripts y asistentes
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = Mejor
prefs-quality-audio-only = Solo audio

## The speed test page.

speed-title = Prueba de velocidad
speed-subtitle = La velocidad real de tus redes
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = Descarga
speed-stage-upload = Subida
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = Más rápida: { $name }
speed-choose-then-start = Elige cómo probar y empieza
speed-press-start = Haz clic en Iniciar para medir
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed } para descargas
speed-caption-uploads = { $speed } para subidas
speed-caption-idle = Ping, descarga y subida, red por red
# Buttons and their tooltips.
speed-stop = Detener
speed-stop-tip = Detener la prueba
speed-start = Iniciar
speed-test-again = Probar de nuevo
speed-start-tip = Iniciar la prueba de velocidad
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = La prueba con datos móviles usa hasta { $mb } MB de tu plan.
# The two ways to test, each a title with a line under it.
speed-mode-every = Todas las redes
speed-mode-every-sub = Cada una sola y luego todas juntas
speed-mode-one = Una red
speed-mode-one-sub = Elige cuál
# Title of the card for all networks at once.
speed-all-together = Todas juntas
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = sobre la mejor red sola
speed-failed = No se pudo conectar con el servidor de la prueba en esta red
# Labels over each figure in a network's card.
speed-result-download = Descarga
speed-result-upload = Subida
speed-result-ping = Ping
speed-result-for-downloads = Para descargas
# In place of a figure that is not there yet.
speed-measuring = Midiendo
speed-not-measured = Sin medir
speed-waiting = En espera
# Button that makes the share picture, and its tooltip.
speed-share = Compartir resultado
speed-share-tip = Crear una imagen para redes sociales: se guarda y se copia para pegarla
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = Guardada en { $folder } y copiada
speed-show-in-folder = Mostrar en la carpeta
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Medido con los servidores de prueba de velocidad de Cloudflare. Las descargas en curso usan las redes al mismo tiempo que la prueba.
speed-footnote = Medido con los servidores de prueba de velocidad de Cloudflare. Los resultados dependen de la computadora, sus redes y la hora del día.

## The speed test's share picture: notifications once it is made.

picture-ready = Tu imagen de velocidad está lista
picture-copied = También se copió: pégala en una publicación o un chat.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = No se pudo copiar ({ $error }). Ábrela desde la carpeta para publicarla.
picture-failed = No se pudo crear la imagen

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Otro programa está usando el portapapeles
clip-not-cleared = No se pudo vaciar el portapapeles
clip-no-memory = No hay suficiente memoria para la imagen
clip-not-taken = El portapapeles no aceptó la imagen

## The speed limits dialog.

limits-title = Límites de velocidad
# In place of a file name when the limits are for everything.
limits-all-downloads = Todas las descargas juntas
limits-download = Descarga
limits-upload = Subida
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = Kilobytes por segundo
limits-unit-mb-tip = Megabytes por segundo
# { $note } is one of the three limits-note messages below.
limits-help = 0 significa sin límite. Usa las flechas, las teclas de dirección o la rueda del mouse. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = Un torrent no tiene divisiones que elegir: toma piezas de cada par que encuentra, hasta 128 a la vez. Sus límites no pueden ser menores que { $least }.
limits-note-web = Todas las conexiones de esta descarga, en conjunto, se mantienen por debajo de este límite.
limits-note-all = Las descargas web y los torrents, en conjunto, se mantienen por debajo de un solo límite de descarga. El límite de subida es para los torrents, que suben lo que tienen mientras descargan.
limits-connections = Conexiones
# Button: the app picks the number of connections.
limits-connections-auto = Automático
limits-connections-auto-tip = Dejar que Rustium elija
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] { $count } conexión para esta descarga
       *[other] { $count } conexiones para esta descarga
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] Cuántas partes del archivo se descargan a la vez. Automático usa { $count } en cada red.
       *[other] Cuántas partes del archivo se descargan a la vez. Automático usa { $count } en cada red.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = Sin límite
limits-no-limit-tip = Borrar ambos límites y luego presionar Aplicar
# Buttons; each is also its own tooltip.
limits-cancel = Cancelar
limits-apply = Aplicar

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium en tu TV
tv-open-address = Abre esta dirección en el navegador de tu TV, teléfono o laptop. Deben estar en el mismo Wi-Fi que esta computadora.
tv-files-shared =
    { $count ->
        [one] { $count } archivo disponible.
       *[other] { $count } archivos disponibles.
    }
tv-stop-sharing = Dejar de transmitir
tv-stop-sharing-tip = Dejar de transmitir en tu Wi-Fi
tv-choose-files = Elegir archivos
tv-choose-files-tip = Elegir qué transmitir
# Button; also its own tooltip.
tv-done = Listo

## Watch on your TV or phone: the address of one shared file.

home-title = Ver en tu TV o teléfono
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Escanea con tu teléfono o abre esta dirección en cualquier navegador conectado al mismo Wi-Fi para ver { $title } como presentación.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = Escanea con tu teléfono o abre esta dirección en cualquier navegador conectado al mismo Wi-Fi para reproducir “{ $title }”.
# { $title } is what plays, such as "4 files".
home-scan-in-order = Escanea con tu teléfono o abre esta dirección en cualquier navegador conectado al mismo Wi-Fi para reproducir { $title } en el orden elegido.
home-tvs = TVs en tu red
home-play-on-tv = Reproducir en la TV
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = Reproducir en { $name }
home-play-started = Debería empezar en la TV en un momento.
home-play-failed = La TV no lo aceptó

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Aún no has elegido nada
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } archivo elegido, se reproduce en este orden
       *[other] { $count } archivos elegidos, se reproducen en este orden
    }
stream-selected-video = 1 video seleccionado
stream-selected-song = 1 canción seleccionada
stream-selected-file = 1 archivo seleccionado
stream-selected-photos =
    { $count ->
        [one] { $count } foto seleccionada
       *[other] { $count } fotos seleccionadas
    }
# The Stream button, with what it will stream.
stream-start = Transmitir
stream-start-video = Transmitir video
stream-start-song = Transmitir canción
stream-start-file = Transmitir archivo
stream-start-photos =
    { $count ->
        [one] Transmitir { $count } foto
       *[other] Transmitir { $count } fotos
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] Transmitir { $count } archivo
       *[other] Transmitir { $count } archivos
    }
stream-start-tip = Empezar a transmitir
stream-cancel = Cancelar
stream-cancel-tip = Salir del modo de transmisión
# Notification titles.
stream-share-failed = No se pudo empezar a transmitir
# { $name } is a file name.
stream-share-file-failed = No se pudo transmitir { $name }
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } foto
       *[other] { $count } fotos
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } archivo
       *[other] { $count } archivos
    }

## The Add dialog's video part.

video-look-for = Buscar un video en esta página
video-look-for-tip = Preguntar a yt-dlp si esta página tiene un video que pueda descargar
video-looking = Buscando el video
video-try-again = Reintentar
video-try-again-tip = Volver a buscar el enlace
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } video
       *[other] { $count } videos
    }
video-live = Las transmisiones en vivo aún no se pueden descargar.
video-needs-sign-in = { $site } pide que inicies sesión para este video. Elige abajo, en Inicio de sesión, el navegador en el que lo usas y vuelve a intentarlo.
video-setup-needed = Las descargas de video necesitan algunos programas auxiliares gratuitos (yt-dlp y sus herramientas), que se descargan una sola vez: { $size }. Cada archivo se comprueba antes de usarlo.
video-setup-get = Obtener herramientas de video
video-setup-tip = Descargarlas ahora y comprobar cada archivo con su suma de verificación publicada
video-setup-running = Obteniendo las herramientas de video
video-setup-progress = { $done } de { $total }
video-setup-starting = Iniciando
video-setup-failed = No se pudieron preparar las herramientas de video: { $reason }
video-setup-first = Primero obtén las herramientas de video y luego agrega el video.
video-setup-first-title = Un paso antes
# Labels in front of each row of choices.
video-quality = Calidad
video-sound-only = Solo audio
video-subtitles = Subtítulos
video-sign-in = Inicio de sesión
# The first quality button; the others are "1080p" and the like.
video-quality-best = Mejor
video-quality-best-tip = La mejor imagen y el mejor sonido disponibles
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] Como máximo { $count } línea de imagen
       *[other] Como máximo { $count } líneas de imagen
    }
video-quality-unreachable-tip = Este video no tiene tanta resolución
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = Requiere ffmpeg, que no está instalado; el sonido se guarda tal como lo tiene el sitio
video-mp3-tip = Solo sonido, como archivo mp3
video-m4a-tip = Solo sonido, como archivo m4a (sin pérdida de calidad)
# Subtitle choice: none.
video-subtitles-off = Desactivados
video-subtitles-off-tip = Sin subtítulos
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Creados por el reconocimiento de voz del sitio
video-subtitles-file-tip = Incluidos en el archivo de video
# The subtitle choice for a playlist.
video-subtitles-english = Inglés, si lo hay
# Sign-in choice: no browser.
video-sign-in-off = Desactivado
video-sign-in-tip = Para videos que requieren iniciar sesión. Usa la sesión de ese navegador, leída solo en esta computadora. Desactivado a menos que elijas un navegador.
# The playlist checklist.
video-select-all = Seleccionar todo
video-select-all-tip = Marcar o desmarcar todos los videos de la lista
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $count } de { $total } elegido
       *[other] { $count } de { $total } elegidos
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (no se puede descargar)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = Una red
video-one-network-tip = Los sitios de video firman cada enlace para una sola dirección de internet, así que un video se descarga por una red, no por todas.
video-no-ffmpeg = Falta ffmpeg: solo formatos de un archivo
video-ytdlp-checking = Buscando una versión más reciente de yt-dlp
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp actualizado a { $version }
video-ytdlp-up-to-date = yt-dlp { $version }, actualizado
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = No se pudo actualizar: { $error }
video-check-update = Buscar actualización
video-update-tip = Buscar ahora una versión más reciente de yt-dlp. Los sitios cambian a menudo, así que también se busca una vez al día.
# Notifications: each title, then its text.
video-still-looking-title = Todavía buscando
video-still-looking = Espera un momento mientras se busca el video.
video-cannot-download-title = Ese video no se puede descargar
video-nothing-chosen-title = Nada elegido
video-nothing-chosen = Marca al menos un video.
video-add-failed-title = No se pudo agregar un video
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] Se omitió { $count } enlace de video
       *[other] Se omitieron { $count } enlaces de video
    }
video-links-left-out = Los enlaces de video se abren de uno en uno, para que elijas la calidad de cada uno.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Navegadores
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = La extensión del navegador pasa descargas y videos a Rustium Downloader. Si un navegador dice Necesita reparación, presiona Reparar.
integrations-no-browser = No se encontró ningún navegador compatible. Rustium funciona con Chrome, Edge, Brave, Opera, Vivaldi y Firefox.
integrations-get-extension = Obtener la extensión
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = Abrir la página de la extensión para { $browser }
integrations-repair = Reparar
integrations-repair-tip = Volver a configurar { $browser } y probar la conexión
integrations-repaired-title = Reparado
integrations-repaired = { $browser } puede conectarse con Rustium Downloader.
integrations-not-connected = { $browser } sigue sin conectarse
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader no encuentra sus propios archivos
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Acción rápida del Finder
integrations-shell-explorer = Opción de clic derecho en el Explorador
integrations-shell-finder-repair-tip = Volver a agregar la Acción rápida del Finder
integrations-shell-explorer-repair-tip = Volver a agregar la opción de clic derecho en el Explorador
integrations-shell-ready = Lista
integrations-shell-not-added = No agregada
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Haz clic derecho en un video o una canción y elige “{ $label }”.
integrations-shell-added-title = Agregada
integrations-shell-added = Haz clic derecho en un video o una canción para transmitirlo.
# { $error } is the reason, from the system.
integrations-shell-failed = No se pudieron agregar las opciones ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Nada que transmitir
integrations-file-gone = Ese archivo ya no está.
integrations-share-failed = No se pudo empezar a transmitir
# { $name } is a file name.
integrations-share-file-failed = No se pudo transmitir { $name }

## Updates: the button in the status bar.

update-restart = Reiniciar para actualizar
# { $version } is a version such as "0.5.0".
update-ready-tip = La versión { $version } está lista: reinicia para instalarla
update-available = Ya salió la versión { $version }
update-available-tip = Abrir la página de la versión

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Comparte tu velocidad
# The two shapes of the picture, as on social apps.
picture-story = Historia
picture-square = Cuadrado
# Shown in place of the picture while it is drawn.
picture-making = Creando la imagen
picture-note = Se guarda en tu carpeta Imágenes y se copia, lista para pegar en una publicación.
# Button.
picture-save = Guardar y copiar
# Button.
picture-cancel = Cancelar
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Teléfono (datos móviles)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Prueba de velocidad
# Above the big figure when every network was measured together.
card-all-networks = Todas las redes juntas
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = Ethernet
card-net-phone = Datos móviles
card-net-other = Red
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = Todas juntas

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
ask-placeholder = Escribe un comando en inglés, como { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = Presiona para hablar  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Escuchando
# Shown beside the orb while spoken words are turned into text.
ask-thinking = Procesando

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Pausar todo
ask-cmd-resume-all = Reanudar todo
ask-cmd-pause = Pausar { $name }
ask-cmd-resume = Reanudar { $name }
ask-cmd-cancel = Cancelar { $name }
ask-cmd-finish-one = ¿Cuándo termina { $name }?
ask-cmd-finish-all = ¿Cuándo termina todo?
ask-cmd-left = ¿Qué falta?
ask-cmd-download-copied = Descargar lo que copié
ask-cmd-stream = Transmitir { $name } a la TV
ask-cmd-pick-stream = Elegir qué ver en una TV o un teléfono
ask-cmd-show-in-folder = Mostrar { $name } en su carpeta
ask-cmd-open-folder = Abrir la carpeta de descargas
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Limitar la velocidad a { $speed }
ask-cmd-no-limit = Quitar el límite de velocidad
ask-cmd-only-wifi = Usar solo Wi-Fi
ask-cmd-every-network = Usar todas las redes
ask-cmd-help = ¿Qué puedo decir?
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = esa descarga
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = Ningún comando coincide
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = Ningún comando coincide. Prueba "{ $first }" o "{ $second }"

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = No hay ninguna descarga llamada "{ $words }" en la lista
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Di también una velocidad, como "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Di cuál cancelar, como "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = No sé qué hacer. Prueba "{ $first }" o "{ $second }"

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = Esa descarga ya no está en la lista
ask-nothing-downloading = No se está descargando nada
ask-paused-count =
    { $count ->
        [one] Se pausó { $count } descarga
       *[other] Se pausaron { $count } descargas
    }
ask-nothing-paused = No hay nada en pausa
ask-resumed-count =
    { $count ->
        [one] Se reanudó { $count } descarga
       *[other] Se reanudaron { $count } descargas
    }
ask-already-done = { $name } ya terminó
ask-already-paused = { $name } ya está en pausa
ask-already-downloading = { $name } ya se está descargando
ask-paused-one = Se pausó { $name }
ask-resumed-one = Se reanudó { $name }
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } ya terminó. Puedes quitarla desde su menú
ask-cancelled = Se canceló { $name }
ask-finish-done = { $name } ya terminó
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } termina en aproximadamente { $time }
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } está en pausa y faltan { $size }
ask-finish-paused = { $name } está en pausa
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } se detuvo: { $reason }
ask-finish-queued = { $name } está esperando su turno
ask-finish-starting = { $name } está empezando, aún sin tiempo estimado
# { $time } is a time from "About a time" below.
ask-all-finish-in = Todo termina en aproximadamente { $time }
ask-all-no-time =
    { $count ->
        [one] { $count } descarga en camino, aún sin tiempo estimado
       *[other] { $count } descargas en camino, aún sin tiempo estimado
    }
ask-nothing-left = No falta nada. Todo listo
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] Falta { $count } descarga
       *[other] Faltan { $count } descargas
    }
ask-left-size =
    { $count ->
        [one] Falta { $count } descarga, { $size } por descargar
       *[other] Faltan { $count } descargas, { $size } por descargar
    }
ask-left-time =
    { $count ->
        [one] Falta { $count } descarga, aproximadamente { $time }
       *[other] Faltan { $count } descargas, aproximadamente { $time }
    }
ask-left-size-time =
    { $count ->
        [one] Falta { $count } descarga, { $size } por descargar, aproximadamente { $time }
       *[other] Faltan { $count } descargas, { $size } por descargar, aproximadamente { $time }
    }
ask-no-link = No hay ningún enlace de descarga en el portapapeles
ask-bad-link = Ese enlace no se puede descargar
ask-started-count =
    { $count ->
        [one] Se inició { $count } descarga
       *[other] Se iniciaron { $count } descargas
    }
ask-still-downloading = { $name } todavía se está descargando
ask-cant-play = { $name } no se puede reproducir en una TV
ask-streaming = Transmitiendo { $name }
ask-nothing-to-watch = Aún no hay nada completado para ver
ask-pick-watch = Elige qué ver
# The download's file was shown in its folder.
ask-showing = Mostrando { $name }
ask-opened-folder = Se abrió la carpeta de descargas
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Límite de velocidad: { $speed }
ask-limit-off = Sin límite de velocidad
ask-no-wifi = No hay ninguna red Wi-Fi en esta computadora
ask-only-wifi-done = Usando solo Wi-Fi
# Every network was turned on, and the computer has only one.
ask-one-network = Usando tu única red
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] Usando las { $count } redes
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = Prueba "{ $first }", "{ $second }" o "{ $third }"

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = un minuto
ask-about-minutes =
    { $count ->
        [one] { $count } minuto
       *[other] { $count } minutos
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = No te entendí. Presiona el orbe y habla
# Words were heard but no command in them.
ask-heard-no-command = No entendí ningún comando
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = Presiona { $key } para cancelar { $name }
ask-mic-off = El acceso al micrófono está desactivado para Rustium en la configuración del sistema
ask-no-mic = No se encontró ningún micrófono
# { $error } is the reason, from the system, in English.
ask-hear-failed = No se pudo escuchar: { $error }
ask-voice-busy = El modelo de voz está ocupado
ask-voice-load-failed = No se pudo cargar el modelo de voz

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Habla con Rustium
ask-offer-text = La voz funciona en esta computadora. Rustium descarga una sola vez un pequeño modelo de voz en inglés ({ $size }, Moonshine Tiny, licencia MIT) del proyecto sherpa-onnx en GitHub, lo verifica y lo guarda en su propia carpeta. Lo que dices nunca se guarda ni se envía a ningún lugar.
# Button. Two spaces before the size.
ask-offer-turn-on = Activar la voz  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Reintentar  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Descargar el modelo de voz una sola vez
# Button that closes the card.
ask-offer-not-now = Ahora no
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Seguir escribiendo comandos  { $key } cierra la barra
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Activar la voz  { $size }, se queda en esta computadora
# Tooltip on that link.
ask-voice-on-tip = Di tus comandos, sin conexión
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Presiona el orbe o { $keys } para hablar
ask-voice-stop = Presiona el orbe otra vez cuando termines
# Link at the foot of the bar.
ask-voice-off = Desactivar la voz
# Tooltip on that link.
ask-voice-off-tip = Eliminar el modelo de voz
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Descargando el modelo de voz  { $percent }%
ask-voice-checking = Verificando el modelo de voz
# Beside the orb once the voice model is in place.
ask-voice-ready = La voz está lista. Presiona el orbe y habla
# After Turn voice off.
ask-voice-removed = La voz está desactivada. Se eliminó el modelo

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } elegir
# { $key } is the Enter key's name.
ask-keys-run = { $key } ejecutar
# { $key } is the Esc key's name.
ask-keys-close = { $key } cerrar
ask-keys-cancel = { $key } cancelar

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = No hay carpeta de datos
ask-model-folder-failed = No se pudo crear la carpeta de voz: { $error }
ask-model-start-failed = No se pudo iniciar la descarga: { $error }
ask-model-unreachable = No se pudo conectar con GitHub: { $error }
ask-model-save-failed = No se pudo guardar el modelo de voz: { $error }
ask-model-stopped = La descarga se detuvo: { $error }
ask-model-too-big = El archivo era más grande de lo que debería ser el modelo de voz
ask-model-bad-fingerprint = El archivo no coincidía con la huella del modelo de voz, así que se descartó
ask-model-unpack-failed = No se pudo descomprimir el modelo de voz: { $error }
ask-model-open-failed = No se pudo abrir el modelo de voz: { $error }
ask-model-read-failed = No se pudo leer el modelo de voz: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = { $file } en el modelo de voz tiene un tamaño incorrecto
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = { $file } en el modelo de voz no coincidía con su huella
ask-model-missing-file = Faltaba un archivo en el modelo de voz
ask-model-place-failed = No se pudo colocar el modelo de voz en su lugar: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = Conectado
handoff-state-add = Agrega la extensión
handoff-state-repair = Necesita reparación
handoff-detail-cant-reach = { $browser } no puede conectar con Rustium Downloader: { $why }.
handoff-detail-version = Extensión { $version }, último contacto { $ago }.
handoff-detail-heard = Último contacto { $ago }.
handoff-detail-still-added = Último contacto { $ago }. ¿La extensión sigue agregada en { $browser }?
handoff-detail-ready = Rustium Downloader está listo para { $browser }. Agrega la extensión para terminar.
handoff-ago-now = justo ahora
handoff-ago-minutes =
    { $count ->
        [one] hace { $count } minuto
       *[other] hace { $count } minutos
    }
handoff-ago-hours =
    { $count ->
        [one] hace { $count } hora
       *[other] hace { $count } horas
    }
handoff-ago-days =
    { $count ->
        [one] hace { $count } día
       *[other] hace { $count } días
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Tu teléfono
phone-menu-line = Envía enlaces desde tu teléfono a esta computadora y sigue cómo se descargan.
phone-none = Todavía no hay ningún teléfono vinculado.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Vincular un teléfono
phone-pair-another = Vincular otro teléfono
phone-pair-tip = Mostrar un código para escanear con tu teléfono
phone-remove = Quitar
phone-remove-tip = Quitar este teléfono. Para volver a enviar enlaces, hay que vincularlo de nuevo.
phone-where = En el teléfono: Rustium Downloader, Configuración, Tu computadora.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Último uso: justo ahora
phone-used-minutes =
    { $count ->
        [one] Último uso: hace { $count } minuto
       *[other] Último uso: hace { $count } minutos
    }
phone-used-hours =
    { $count ->
        [one] Último uso: hace { $count } hora
       *[other] Último uso: hace { $count } horas
    }
phone-used-days =
    { $count ->
        [one] Último uso: ayer
       *[other] Último uso: hace { $count } días
    }
# The pairing screen.
phone-pair-title = Vincula tu teléfono
phone-pair-scan = Abre Rustium Downloader en tu teléfono, luego Configuración, Tu computadora, y escanea este código. También sirve la cámara del teléfono.
phone-pair-once = El código sirve una sola vez, durante 10 minutos. Tu teléfono y esta computadora deben estar en el mismo Wi-Fi.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Recordar este teléfono
phone-remember-line = Si no, esta computadora olvida el teléfono cuando se cierra Rustium Downloader.
# Under a phone paired without that tick.
phone-session = Se olvida al cerrar Rustium Downloader
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = Para una red doméstica de confianza: la conexión en tu propio Wi-Fi no está cifrada.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = Vinculado con { $phone }
phone-paired-line = Los enlaces que envíes desde él empiezan a descargarse aquí.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = Desde { $phone }
phone-no-network = Esta computadora no está en una red doméstica. Conéctala al mismo Wi-Fi que tu teléfono.
# { $error } is the computer's own reason, in English.
phone-link-failed = No se pudo iniciar la conexión para teléfonos: { $error }
phone-no-data-folder = Rustium Downloader no encuentra su carpeta de datos.
