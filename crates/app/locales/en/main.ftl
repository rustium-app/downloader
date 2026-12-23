# Rustium Downloader: every word the PC app shows, in English. Each language has its own copy
# of this file in locales/<code>/main.ftl with the same message ids; a message missing there
# comes from here. Rules for every language: Send is not Share (Share is only for posting the
# speed test picture); no em or en dashes; keep every { $value } exactly;
# numbers come from the app; keep each line about as long as the English.

## Numbers, sizes, speeds and times. Code puts the number in; only the words and the
## decimal mark change per language.

# The mark between whole numbers and decimals: "12.4 MB". A comma in many languages.
format-decimal = .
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
format-progress = { $done } of { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = Sun
weekday-mon = Mon
weekday-tue = Tue
weekday-wed = Wed
weekday-thu = Thu
weekday-fri = Fri
weekday-sat = Sat
month-1 = Jan
month-2 = Feb
month-3 = Mar
month-4 = Apr
month-5 = May
month-6 = Jun
month-7 = Jul
month-8 = Aug
month-9 = Sep
month-10 = Oct
month-11 = Nov
month-12 = Dec
# A short date: "18 Dec".
date-day-month = { $day } { $month }

## Key names in shortcuts on Windows (a Mac shows symbols). Use the names printed on keyboards
## in your language, for example Strg and Entf in German.

key-ctrl = Ctrl
key-alt = Alt
key-shift = Shift
key-win = Win
key-esc = Esc
key-enter = Enter
key-delete = Delete
key-backspace = Backspace
key-left = Left
key-right = Right
key-space = Space

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Same as the computer ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Speed limits
status-speed-limits-tip = Limit how fast everything downloads and uploads
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Limit ↓ { $down }
status-limit-up = Limit ↑ { $up }
status-limit-both = Limit ↓ { $down }  ↑ { $up }
status-no-network = No internet connection found

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Add link
shortcut-paste-link = Paste link
shortcut-open-torrent = Open .torrent file
shortcut-pause-all = Pause all
shortcut-resume-all = Resume all
shortcut-speed-limits = Speed limits
shortcut-stream-mode = Watch on TV or phone
# Opens the command bar where you type or say what you want.
shortcut-ask = Just ask
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Pause or resume
shortcut-open = Open
shortcut-reveal = Show in folder
shortcut-remove = Remove from list
shortcut-stream = Stream to TV or phone
# Tabs of the details panel.
shortcut-tab-overview = Details: Overview
shortcut-tab-flow = Details: Flow
shortcut-tab-files = Details: Files
shortcut-tab-trackers = Details: Trackers
shortcut-dashboard = Dashboard
shortcut-speed-test = Speed test
shortcut-all = All downloads
shortcut-active = Downloading
shortcut-completed = Completed
shortcut-videos = Videos
shortcut-music = Music
shortcut-documents = Documents
shortcut-archives = Archives
shortcut-programs = Programs
shortcut-images = Images
shortcut-search = Search
# The time range of the dashboard's charts.
shortcut-range-24h = Dashboard: last 24 hours
shortcut-range-7d = Dashboard: last 7 days
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Network 1 on or off
shortcut-network-2 = Network 2 on or off
shortcut-network-3 = Network 3 on or off
shortcut-network-4 = Network 4 on or off
shortcut-network-5 = Network 5 on or off
# The Esc key.
shortcut-back = Close details, leave stream mode or the tour
# Switches between the light and the dark look.
shortcut-theme = Light or dark
shortcut-phone = Your phone
shortcut-settings = Settings
shortcut-shortcuts = Keyboard shortcuts
shortcut-tour = Take the tour
shortcut-close-settings = Close Settings
shortcut-mac-hide = Hide Rustium Downloader (Mac)
shortcut-mac-quit = Quit Rustium Downloader (Mac)
shortcut-win-minimise = Minimise the window
shortcut-win-maximise = Maximise the window
shortcut-win-close = Close the window
shortcut-confirm = Confirm a dialog
shortcut-cancel = Cancel a dialog
shortcut-tour-next = Tour: next
shortcut-tour-back = Tour: back
shortcut-start-stream = Stream mode: start streaming

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = Downloads
# Shortcuts that act on one download.
shortcut-group-selected = The download under the pointer or the one you picked
shortcut-group-view = Moving around
shortcut-group-window = Window and app
shortcut-group-dialogs = Dialogs, the tour and stream mode

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Keyboard shortcuts
# Placeholder in the sheet's search field.
sheet-search-placeholder = Search shortcuts
# Shown when the search finds nothing.
sheet-no-match = No shortcut matches that
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Every key in one place. Hover any button to see its own
# The same line on a Mac.
sheet-page-note-mac = Every key in one place. ⌘ is the Command key
# Button that opens the sheet over the main window.
sheet-page-open = Open the sheet
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Shows this list over the main window  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Check for Updates…
menu-hide-app = Hide Rustium Downloader
menu-hide-others = Hide Others
menu-show-all = Show All
menu-quit = Quit Rustium Downloader

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = Search downloads
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Paste a web or magnet link
# Notification title; the reason comes below it.
app-link-failed-title = That link can't be downloaded
# Notification when the last network that is on is switched off.
app-only-network-title = This is your only network
app-only-network = Rustium Downloader needs at least one network to download over.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = No link on the clipboard
app-no-link = Copy a download link, then press Ctrl+V here.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Nothing to stream here
app-cannot-stream = Only finished videos, songs and photos can be streamed.

## Sidebar rows and the list's title for each view.

filter-all = All Downloads
filter-active = Downloading
filter-completed = Completed

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Videos
kind-music = Music
kind-documents = Documents
kind-archives = Archives
kind-programs = Programs
kind-images = Images
kind-other = Other

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Light appearance
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Dark appearance
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Stop choosing what to stream
toolbar-tv-sharing = Sharing on your Wi-Fi. Click for the address
toolbar-tv-choose = Choose what to watch on a TV or phone
# Word beside the title bar's TV button, which has no shortcut name of its own.
toolbar-stream = Stream

## Sidebar.

# Group headings.
sidebar-library = Library
sidebar-kinds = Kinds
sidebar-networks = Networks
sidebar-dashboard = Dashboard
sidebar-speed-test = Speed test
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = Use { $name } for downloads

## The download list.

# Title of the list in stream mode.
list-stream-title = Choose what to stream
# Line under the title in stream mode.
list-stream-order-hint = Click what to play on your TV or phone, in the order you want it. Click again to take it out.
# Line under the title before anything was added.
list-ready = Ready when you are
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading = { $count ->
    [one] { $count } downloading at { $speed }
   *[other] { $count } downloading at { $speed }
}
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = No downloads yet
list-empty = Copy a link anywhere and press Ctrl+V, or add one by hand.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Nothing here
list-empty-filtered = Downloads that match this view will show up here.
# Empty list in stream mode.
list-empty-stream-title = Nothing to stream here
list-empty-stream = Finished videos, songs and photos can be streamed. They'll show up here.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Paste link
list-add-link = Add link
list-open-torrent = Open .torrent
# Tooltip of the Open .torrent button.
list-open-torrent-tip = Open .torrent file

## One download in the list.

# Badges next to the name.
row-paused = Paused
row-queued = Queued
row-failed = Failed
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks = { $count ->
    [one] over { $count } network
   *[other] over { $count } networks
}
row-torrent-details = Getting the torrent's details
row-video-details = Getting the video's details
# A video download stopped because the site wants the person signed in.
row-video-needs-sign-in = Needs you signed in: choose your browser under Sign-in in Add a download, then try again
row-connecting = Connecting
row-checking = Checking the files on disk
row-finding-peers = Looking for peers
# { $count } is how many peers a torrent is connected to.
row-peers = { $count ->
    [one] { $count } peer
   *[other] { $count } peers
}
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } left
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = limit { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Open
# Tooltips of the row's small buttons.
row-reveal-tip = Show in folder
row-resume-tip = Resume
row-retry-tip = Try again
row-pause-tip = Pause
row-remove-tip = Remove from list (keeps the file)

## A download's right-click menu.

rowmenu-open = Open
rowmenu-pause = Pause
rowmenu-resume = Resume
# Resume for a download that failed.
rowmenu-retry = Try again
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Force start
rowmenu-reconnect = Reconnect to peers
# Checks a torrent's files on disk again.
rowmenu-recheck = Force recheck
# Submenus for this download's own speed limits.
rowmenu-download-limit = Download limit
rowmenu-upload-limit = Upload limit
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = Download limit: { $limit }
rowmenu-upload-limit-set = Upload limit: { $limit }
rowmenu-no-limit = No limit
# Opens the speed limits dialog for this download.
rowmenu-set-number = Set a number...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Connections
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Connections: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto = { $count ->
    [one] Automatic ({ $count } per network)
   *[other] Automatic ({ $count } per network)
}
rowmenu-reveal = Show in folder
rowmenu-copy-link = Copy link
rowmenu-copy-magnet = Copy magnet link
# Opens the details panel.
rowmenu-details = Details
rowmenu-remove-from-list = Remove from list
rowmenu-remove-delete = Remove and delete the file
# Takes an unfinished download off the list.
rowmenu-remove = Remove
# Notification after Copy link.
rowmenu-link-copied = The link is on the clipboard.

## The dialog that asks before a finished file is deleted.

remove-title = Delete this file?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" will be deleted from this computer and taken off the list. This can't be undone.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Keep the file
# Button that deletes the file.
remove-delete = Delete
remove-delete-tip = Delete the file

## The Add link dialog.

add-title = Add a download
# Note under the link field.
add-help = Web links are split across every network you're connected to. Magnet links and .torrent files download as torrents. You can also drop .torrent files onto the window.
# The same note in editions that download from video sites.
add-help-video = Web links are split across every network you're connected to. Links from YouTube, Instagram, TikTok and other video sites show their choices here. Magnet links and .torrent files download as torrents.
# Button.
add-open-torrent = Open .torrent file
add-open-torrent-tip = Choose .torrent files on this computer
# Buttons (each tooltip says the same).
add-cancel = Cancel
add-download = Download

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Open
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name } can't be downloaded
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title = { $count ->
    [one] That isn't a .torrent file
   *[other] Some files aren't .torrent files
}
torrent-not-torrent = Only .torrent files can be opened here. For a web or magnet link, use Add link.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Minimise
window-maximise = Maximise
window-restore = Restore
window-close = Close

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } of { $total }
tour-welcome-title = Welcome to Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Here's a quick look around. It takes about a minute, and you can replay it any time from the ? button.
tour-add-title = Add a download
tour-add = Paste a web link or a magnet link here, or open a .torrent file from it. Ctrl+N and Ctrl+O are the shortcuts, and you can drop .torrent files onto the window.
tour-pause-title = Pause or resume everything
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = Amber pauses every download. Green picks them all up again from where they stopped.
tour-tv-title = Watch on your TV or phone
tour-tv = Press TV, tick a video or up to 20 photos in the list, then scan the QR code with your phone or open the address in your TV's browser.
tour-search-title = Find a download
tour-search = Type part of a name to filter the list. Ctrl+F jumps here.
tour-sidebar-title = Browse your downloads
tour-sidebar = Show what's downloading or finished, or just your videos, music, photos and more. At the bottom are your networks: Rustium Downloader can split a web download across all of them, and you can switch one off.
tour-details-title = Download details
tour-details = Click any download to see its chunk map, speed, peers and files.
tour-replay-title = Replay this tour
tour-replay = Press ? any time to see this tour again. Enjoy Rustium Downloader!
# Buttons on the cards (each tooltip says the same).
tour-start = Start the tour
tour-finish = Finish
tour-next = Next
tour-not-now = Not now
tour-skip = Skip tour
tour-back = Back

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Dashboard
# Under the title while nothing downloads.
dash-summary-idle = Nothing is downloading right now
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active = { $count ->
    [one] { $count } downloading at { $speed }
   *[other] { $count } downloading at { $speed }
}
# Button that opens the speed test.
dash-speed-test = Speed test

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Overall progress
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } left
dash-progress-working-out-size = Working out the size
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = Waiting for data
dash-progress-all-finished = Everything is finished
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = Nothing left to download
dash-progress-nothing-running = Nothing running
# "it" is the glass ball.
dash-progress-start-hint = Start a download to fill it

## Dashboard card: live speed.

dash-speed-title = Speed
# Under the title: what the chart covers.
dash-speed-span = Last 3 minutes
# Above the live download and upload speeds.
dash-speed-download = Download
dash-speed-upload = Upload

## Dashboard card: downloaded over time.

dash-history-title = Downloaded over time
# Buttons that pick what the chart covers.
dash-range-24h = 24 hours
dash-range-7d = 7 days
# Tooltips on those buttons.
dash-range-24h-tip = Last 24 hours
dash-range-7d-tip = Last 7 days
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = { $size } in 24 hours
dash-history-total-7d = { $size } in 7 days

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Results
# Under the number of finished downloads.
dash-results-finished = Finished
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = Failed or stuck
dash-results-none-finished = Nothing finished yet
dash-results-none-stuck = Nothing is stuck
# { $count } downloads failed or are stuck.
dash-results-need-look = { $count ->
    [one] { $count } needs a look
   *[other] { $count } need a look
}

## Dashboard card: downloaded and left.

dash-left-title = Downloaded and left
# Under the amount on disk.
dash-left-downloaded = Downloaded
# Under the amount still to come.
dash-left-to-go = Left to go
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } to go
# { $count } downloads are paused.
dash-left-paused = { $count ->
    [one] { $count } paused
   *[other] { $count } paused
}

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Added each day
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Torrents

## Dashboard card: the hours grid.

dash-busy-title = When you download
dash-busy-note = Brighter hours moved more data

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Speed over the last 10 minutes
dash-ridges-empty = Ridges build up while something downloads
dash-ridges-note = Higher means more time at that speed

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = Where it came from
dash-sources-empty = Sites show up here
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Torrent peers
dash-networks-title = By network
dash-networks-empty = No network found
dash-biggest-title = Biggest downloads

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Today
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = In { $time }
tile-week = Last 7 days
# { $count } is on how many of those days anything was downloaded.
tile-week-note = { $count ->
    [one] On { $count } day
   *[other] On { $count } days
}
tile-average = Average speed
tile-average-note = Today, while busy
tile-peak = Peak speed
tile-peak-note = Fastest today
tile-time-left = Time left
# Stands in for the number when there is none.
tile-none = None
tile-left-idle = Nothing is running
# { $count } downloads are running.
tile-left-running = { $count ->
    [one] { $count } running
   *[other] { $count } running
}
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting = { $running ->
    [one] { $running } running
   *[other] { $running } running
}, { $waiting ->
    [one] { $waiting } waiting
   *[other] { $waiting } waiting
}
# Time saved by downloading each file over several connections at once.
tile-saved = Saved, at most
tile-saved-note = By splitting files
tile-connections = Connections
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = { $speed } each
tile-connections-none = None open
tile-peers = Torrent peers
tile-peers-none = No torrent running
# { $count } torrents the peers are in.
tile-peers-note = { $count ->
    [one] In { $count } torrent
   *[other] In { $count } torrents
}
tile-uploaded = Uploaded today
tile-uploaded-note = To torrent peers
# Uploaded against downloaded, such as "0.25".
tile-ratio = Given back
tile-ratio-note = Per 1 downloaded
# The number is a time of day, such as "14:00".
tile-busiest = Busiest hour
# Under "None" when nothing was downloaded.
tile-busiest-none = In 24 hours
tile-added = Added today
# { $count } downloads in the whole list.
tile-added-note = { $count ->
    [one] { $count } in the list
   *[other] { $count } in the list
}

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Now
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } ago
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Nothing added
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count = { $count ->
    [one] { $count } download
   *[other] { $count } downloads
}
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Start
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $speed }  at { $time }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = Speed history
history-hint = Click one for its graph
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = { $speed } at best  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = Fastest
# { $time } such as "4 min".
history-ran = Ran { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Stream
details-stream-photos = Stream photos
details-stream-tip = Watch on your TV or phone over Wi-Fi
details-close-tip = Close details
# Tabs.
details-tab-overview = Overview
details-tab-flow = Flow
details-tab-files = Files
details-tab-trackers = Trackers
# The download's state, beside its name.
details-state-queued = Waiting in line
details-state-connecting = Connecting
details-state-downloading = Downloading
details-state-paused = Paused
details-state-finished = Finished
details-state-failed = Stopped with an error
# Key under the strip that shows which parts of the file are done.
details-legend-done = Done
details-legend-arriving = Arriving now
details-legend-missing = Missing
details-legend-not-yet = Not yet
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces = { $count ->
    [one] { $count } piece of { $size }
   *[other] { $count } pieces of { $size }
}
# { $count } connections share the download.
details-map-split = { $count ->
    [one] Split across { $count } connection
   *[other] Split across { $count } connections
}
details-map-resumable = Can pause and resume
# Said in place of the strip.
details-map-no-size = The server didn't say how big the file is, so there's no chunk map for it.
details-map-waiting = The chunk map appears as soon as data starts arriving.
details-map-idle = The chunk map appears once this download runs.
# Labels over the numbers under the strip.
details-downloaded = Downloaded
details-download-speed = Download speed
details-upload-speed = Upload speed
details-speed = Speed
details-time-left = Time left
details-peers = Peers
details-seeds = Seeds
details-peers-found = Peers found
details-uploaded = Uploaded
details-connections = Connections
details-networks = Networks
# The web server the file comes from.
details-server = Server
details-resume = Pause and resume
# When the download was added.
details-added = Added
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (limit { $limit })
details-checking = Checking files
# { $count } peers are connected.
details-peers-connected = { $count ->
    [one] { $count } connected
   *[other] { $count } connected
}
# Under "Pause and resume".
details-supported = Supported
details-not-supported = Not supported
# Under "Added".
details-added-now = just now
details-added-minutes = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
}
details-added-hours = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
}
details-added-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}
details-files-empty = The file list arrives with the torrent's details from other peers.
details-trackers-empty = This torrent lists no trackers, so Rustium Downloader finds peers through the DHT network instead.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Networks
flow-caption-connections = Connections
# After the number of connections open now, such as "4 open".
flow-caption-open = { $count ->
    [one] open
   *[other] open
}
# After the number of connections the last run used, such as "6 used".
flow-caption-used = { $count ->
    [one] used
   *[other] used
}
flow-caption-file = File
flow-caption-files = Files
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = of { $size }
flow-caption-peers = Peers
# After the number of peers connected now.
flow-caption-connected = { $count ->
    [one] connected
   *[other] connected
}
# After the number of peers that sent this download data.
flow-caption-sent-data = { $count ->
    [one] sent data
   *[other] sent data
}
flow-caption-pieces = Pieces
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = of { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Connection { $number }
flow-earlier-connections = Earlier connections
flow-other-connections = Other connections
# Peers grouped together after the busiest few.
flow-other-peers = Other peers
# The rest of a torrent's files, after the busiest three.
flow-other-files = { $count ->
    [one] { $count } other file
   *[other] { $count } other files
}
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Pieces
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Sending
flow-sent = Sent
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group = { $count ->
    [one] { $figure } · { $count } peer
   *[other] { $figure } · { $count } peers
}
flow-nothing-received = Nothing received from peers yet
flow-nothing-sent = Nothing sent to other peers yet
# Said in place of the picture.
flow-empty-torrent = The flow appears as soon as peers start sending data.
flow-empty-web = The flow appears as soon as data starts arriving.
flow-empty-video = Video downloads use one network, so there is no split to show.
flow-empty-idle = The flow shows while this download runs.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader Settings
# The title at the top of the Settings window.
settings-title = Settings
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Version { $version }
settings-section-general = General
settings-section-downloads = Downloads
settings-section-networks = Networks
settings-section-browser = Browser
settings-section-video-sites = Video sites
settings-section-torrents = Torrents
settings-section-sharing = TV and phone
settings-section-shortcuts = Shortcuts
settings-section-help = Help and tour
settings-section-updates = Updates
settings-section-about = About
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Search shortcuts
# Row title, shared by the torrent port and the home sharing port.
settings-port = Port

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Change
# Tooltip of the Change button.
settings-folder-change-tip = Choose another folder
# Tooltip of the folder icon button.
settings-folder-open-tip = Open this folder
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Use the main folder again
# Button in the system's folder picker.
settings-folder-pick = Use this folder

## Settings > General

settings-general-line = How Rustium Downloader starts, closes and keeps you posted
# Card title.
settings-general-starting = Starting and closing
# Switch on a Mac.
settings-general-start-mac = Start with the Mac
# Switch on Windows.
settings-general-start-computer = Start with the computer
settings-general-start-note = Opens quietly in the background when you sign in, so downloads pick up again
settings-general-tray = Close to tray
settings-general-tray-note = Closing the window keeps the app and its downloads running
# Card title.
settings-general-notifications = Notifications
settings-general-notify = Tell me when a download finishes
settings-general-notify-note = A short note in the corner of the window
settings-general-language = Language
settings-general-language-note = The words in the app

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished = { $count ->
        [one] Download finished
       *[other] { $count } downloads finished
    }

## Settings > Downloads

settings-downloads-line = Where finished files are saved and how hard Rustium works on them
# Card title.
settings-downloads-where = Where files go
settings-downloads-main = Main folder
settings-downloads-main-note = Everything goes here unless its kind has a folder of its own
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Same as the main folder
# Card title.
settings-downloads-speed = Speed and staying power
# How many downloads run at the same time.
settings-downloads-at-once = Downloads at once
settings-downloads-at-once-note = The rest wait their turn in the queue
settings-downloads-connections = Connections per network
settings-downloads-connections-note = Each web download opens this many on every network that is on
settings-downloads-retries = Retries
settings-downloads-retries-note = How often a broken connection tries again before it gives up
settings-downloads-apply-note = Changes apply straight away. Downloads already running pick up new connection counts within a few seconds.

## Settings > Video sites (only in editions with video sites)

settings-video-line = For links from YouTube, Instagram, Facebook, TikTok and X
# Card title.
settings-video-saving = Saving videos
settings-video-folder = Folder
settings-video-folder-own = Videos from sites go here
settings-video-folder-same = Same as your Videos folder
settings-video-quality = Quality
settings-video-quality-note = Used when a link offers several. You can still pick another for one video
settings-video-rights = Download only what you have the right to keep. Some sites do not allow downloads in their terms.

## Settings > Networks

settings-networks-line = Rustium can pull one file over every connection you have
# Card title.
settings-networks-all = Every network at once
# Switch.
settings-networks-combine = Combine networks
settings-networks-combine-note = Splits each web download across Wi-Fi, Ethernet and a connected phone together
# Row title, before a choice of networks.
settings-networks-only = Use only
settings-networks-only-note = Downloads go over this network alone
# Card title.
settings-networks-yours = Your networks
settings-networks-none = No networks found yet. Downloads use this computer's usual connection.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } moved
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying = { $count ->
        [one] { $ip }  ·  carrying { $count } download
       *[other] { $ip }  ·  carrying { $count } downloads
    }
settings-networks-last-on = The last network that is on always stays on, so downloads have a way out. Torrents use the computer's usual route.

## Settings > Browser

settings-browser-line = Right-click any link and choose Download with Rustium Downloader
# Card title.
settings-browser-card = Extension in each browser
# A browser's state.
settings-browser-connected = Connected
settings-browser-not-connected = Not connected
settings-browser-not-installed = Not on this computer
# The extension worked in this browser before and something broke since.
settings-browser-broken = Not working
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } can't reach Rustium Downloader any more.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Coming soon
settings-browser-firefox-note = Firefox only adds add-ons that Mozilla has checked. Ours is on its way.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Connect
settings-browser-connect-tip = Set { $browser } up and add the extension
settings-browser-reinstall = Reinstall
settings-browser-reinstall-tip = Set { $browser } up again and add the extension again
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Another browser built on Chromium
settings-browser-other-note = Add the extension by hand. It works in most of them.
settings-browser-get-file = Get the extension file
settings-browser-get-file-tip = Save the extension and see how to add it
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Right-click on files
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Add again
settings-browser-privacy = The extension hands links straight to the app on this computer. It opens no network port and sends nothing anywhere else.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Add the extension to { $browser }
ext-steps-title-other = Add the extension to your browser
ext-steps-open = In { $browser }, open { $page }.
ext-steps-open-other = Open your browser's extensions page. In most browsers it is { $page }.
ext-steps-open-button = Open the page
ext-steps-open-tip = Open { $page } in { $browser }
ext-steps-developer = Turn on Developer mode.
ext-steps-load = Choose Load unpacked, then pick this folder:
ext-steps-show-folder = Show the folder
ext-steps-show-folder-tip = Open the folder with the extension
ext-steps-done = Then come back here: { $browser } shows Connected once the extension is in.
ext-steps-done-other = Then click the extension's button in your browser: it says Connected once it reaches Rustium Downloader.
ext-steps-github = The same extension comes with every release on GitHub, with its SHA-256 check.
ext-steps-github-button = Release page
ext-steps-github-tip = Open the release page on GitHub
# { $error } is the computer's own reason, in English.
ext-save-failed = Couldn't save the extension: { $error }
ext-open-failed = Couldn't open { $browser }: { $error }

## Settings > Torrents

settings-torrents-line = Magnet links and .torrent files
# Card title.
settings-torrents-peers = Finding peers
# Switch.
settings-torrents-incoming = Let peers connect to you
settings-torrents-incoming-note = Helps torrents with few peers. Your computer may ask to allow it on the network
# Note under the port.
settings-torrents-later = Applies the next time Rustium Downloader starts
settings-torrents-dht = DHT
settings-torrents-dht-note = Finds peers without a tracker. Applies the next time Rustium Downloader starts
# Card title.
settings-torrents-seeding = Uploading after it finishes
settings-torrents-seeding-note = Rustium leaves the swarm the moment a torrent finishes. These limits are saved now and take effect once uploading after the finish is built in.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Keep uploading until it has sent back
settings-torrents-ratio-none = Stop at once
settings-torrents-ratio-half = Half of it
settings-torrents-ratio-all = All of it
settings-torrents-ratio-twice = Twice as much
# Row title; the choices below are times.
settings-torrents-time = Or for at most
settings-torrents-time-none = No limit
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours = { $count ->
        [one] { $count } hour
       *[other] { $count } hours
    }

## Settings > TV and phone

settings-sharing-line = Watch what you downloaded in any browser on the same Wi-Fi
# Card title.
settings-sharing-home = Home sharing
settings-sharing-name = Name on TVs and phones
settings-sharing-name-note = Leave it empty to use this computer's name
settings-sharing-port-note = If it is taken, Rustium tries the next few
settings-sharing-apply = Changes apply the next time you start sharing.
# Card title.
settings-sharing-privacy = Privacy on Wi-Fi
settings-sharing-privacy-note = While sharing is on, anyone on the same Wi-Fi can open the files you chose to share, and only those. Share at home or at work, and stop sharing on public Wi-Fi. Nothing leaves your network.

## Settings > Help and tour

settings-help-line = Short guides to each part of Rustium Downloader
settings-help-tour = The guided tour
settings-help-tour-note = Points out each part of the main window, one at a time
# Button.
settings-help-tour-button = Take the tour
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = A one-minute walk around the main window  { $key }
# Button above a guide.
settings-help-back = All guides
settings-help-back-tip = Back to the list of guides
# Settings > Help: a card for when something goes wrong.
settings-help-report = Something went wrong?
settings-help-report-note = Copy a report of what the app did lately and paste it into an email or a message. It has sites and speeds, never full links, file names or folders.
# Button.
settings-help-report-button = Copy a report
# The button's label for a moment after it is pressed.
settings-help-report-copied = Copied
# Tooltip of the button.
settings-help-report-tip = Puts the report on the clipboard. Nothing is sent by itself.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = Add a download
help-add-line = Links, pasted links and dropped files
help-add-step-1 = Copy a download link anywhere, then press Ctrl+V in the app. It starts at once.
help-add-step-2 = Or press the + tile (Ctrl+N), paste the link and press Download.
help-add-step-3 = Drop .torrent files onto the window, or open them with Ctrl+O.
help-add-step-4 = Finished files land in your Downloads folder. Settings > Downloads can give each kind a folder of its own.

help-pause-title = Pause, resume and retry
help-pause-line = Downloads pick up where they stopped
help-pause-step-1 = Pause one download with its pause button, or press Ctrl+P while the pointer is over it.
help-pause-step-2 = Pause all (Ctrl+Shift+P) and Resume all (Ctrl+Shift+R) sit in the title bar.
help-pause-step-3 = A download that failed shows a retry button. Close Rustium any time: unfinished downloads come back paused.

help-networks-title = Every network at once
help-networks-line = Wi-Fi, Ethernet and a phone on one file
help-networks-step-1 = Connect a second network: Ethernet, or your phone by USB tethering.
help-networks-step-2 = Rustium finds it within a few seconds and splits each web download across all of them.
help-networks-step-3 = Switch a network off in the sidebar, or turn Combine networks off in Settings > Networks to use one.
help-networks-step-4 = The status bar shows each network's colour and speed.

help-tv-title = Watch on your TV or phone
help-tv-line = Stream finished videos, songs and photos
help-tv-step-1 = Press the TV tile (Ctrl+T). The list shows what can be streamed.
help-tv-step-2 = Tick a video or song, or up to 20 photos, and press Start streaming.
help-tv-step-3 = Scan the QR code with your phone, or open the address in your TV's browser. Both need the same Wi-Fi.
help-tv-step-4 = Press the TV tile again to stop sharing.

help-torrents-title = Torrents
help-torrents-line = Magnet links and .torrent files
help-torrents-step-1 = Paste a magnet link like any other link, or open a .torrent file.
help-torrents-step-2 = Right-click a torrent to reconnect to its peers, check its data again or force it to start.
help-torrents-step-3 = The details panel shows its peers, files and trackers.

help-limits-title = Speed limits
help-limits-line = Leave room for everything else
help-limits-step-1 = Press Speed limits in the status bar (Ctrl+L) to cap all downloads and uploads.
help-limits-step-2 = Right-click one download to give it a limit of its own, or change how many connections it uses.

help-dashboard-title = The dashboard
help-dashboard-line = How much, how fast and from where
help-dashboard-step-1 = Open it from the top of the sidebar (Ctrl+0).
help-dashboard-step-2 = See overall progress, speed over the last minutes, and what you downloaded by day or by hour.

help-extension-title = The browser extension
help-extension-line = Right-click any link in your browser
help-extension-step-1 = In Settings > Browser, press Connect beside your browser.
help-extension-step-2 = Right-click a link, picture or video and choose Download with Rustium Downloader.
help-extension-step-3 = If a browser stops working, press Reinstall there.

help-video-title = Videos from sites
help-video-line = YouTube, Instagram, Facebook, TikTok and X
help-video-step-1 = Copy the page's link and paste it into Rustium.
help-video-step-2 = Pick a quality, or audio only. Settings > Video sites sets the usual choice.
help-video-step-3 = For a playlist, tick the videos you want.

help-keys-title = Keyboard shortcuts
help-keys-line = Every key, and where to find them
help-keys-step-1 = Hover any button to see what it does and its key.
help-keys-step-2 = Press Ctrl+/ for the full list, or open Settings > Shortcuts and search it.

## Settings > Updates

updates-line = New versions come from the Rustium Downloader releases on GitHub
# Before the version number, such as "This version 0.1.0".
updates-this-version = This version
updates-not-checked = Not checked yet
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Last checked today at { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Last checked on { $date }
updates-checked-earlier = Last checked a while ago
# While it asks GitHub.
updates-checking = Checking
updates-latest = You have the latest version
# { $version } is the new version, such as "0.2.0".
updates-newer = Version { $version } is out
# Button.
updates-get = Get it
updates-get-tip = Opens the release page
# Button.
updates-check-now = Check now
updates-check-now-tip = Ask GitHub for the newest version
# Switch.
updates-automatic = Check by itself
updates-automatic-note = Once a day when Rustium Downloader starts. Nothing about you is sent
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = A new version is out
# { $version } is the new version, such as "0.2.0".
updates-ready = Version { $version } is ready. Settings, Updates has it.
# When a check fails.
updates-error-unreadable = GitHub sent an answer Rustium could not read
updates-error-no-curl = This computer has no curl to check with
updates-error-none-published = No release is published yet
updates-error-unreachable = Rustium could not reach GitHub. Check the connection and try again

## Settings > About

about-tagline = A free, open-source download manager for Mac and Windows, written in Rust
# Card title.
about-this-build = This build
about-version = Version
# The day this copy was built.
about-built = Built
about-commit = Commit
# When the build has no commit.
about-not-recorded = Not recorded
about-licence = Licence
about-licence-note = Free to use, change and share
about-open-source = Open-source parts
# { $count } is how many open-source parts, such as 240.
about-open-source-note = { $count ->
        [one] { $count } crate, each under its own licence
       *[other] { $count } crates, each under its own licence
    }
# Buttons that open and close the list of open-source parts.
about-show = Show
about-hide = Hide
about-notices-tip = Third-party notices
# Card title.
about-find-us = Find us
about-website = Website
about-source = Source code and issues
# Label beside "Rustium Browser".
about-coming-soon = Coming soon
about-browser-note = The next app in the family. Follow along at rustium.app.
about-support-title = Support Rustium
about-support-note = Rustium Downloader is free. A gift helps keep it that way
# Button.
about-support = Support

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = What's coming
about-coming-01 = Queues and a schedule: start at night, stop at a set time, shut down when done
about-coming-02 = A link grabber that collects every link on a page
about-coming-03 = Checksums to prove a finished file is intact
about-coming-04 = A small window that stays on top while you work
about-coming-05 = Rules per site: headers, cookies and a proxy
about-coming-06 = Bring your list over from other download managers
about-coming-07 = Every network at once on the Mac
about-coming-08 = More languages
about-coming-09 = A command line and a local API for scripts and assistants
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = Best
prefs-quality-audio-only = Audio only

## The speed test page.

speed-title = Speed test
speed-subtitle = How fast your networks really are
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = Download
speed-stage-upload = Upload
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = Fastest: { $name }
speed-choose-then-start = Choose how to test, then start
speed-press-start = Press Start to measure
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed } for downloads
speed-caption-uploads = { $speed } for uploads
speed-caption-idle = Ping, download and upload, network by network
# Buttons and their tooltips.
speed-stop = Stop
speed-stop-tip = Stop the test
speed-start = Start
speed-test-again = Test again
speed-start-tip = Start the speed test
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = Testing mobile data uses up to { $mb } MB of your plan.
# The two ways to test, each a title with a line under it.
speed-mode-every = Every network
speed-mode-every-sub = Each alone, then together
speed-mode-one = One network
speed-mode-one-sub = Pick which one
# Title of the card for all networks at once.
speed-all-together = All together
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = over the fastest alone
speed-failed = Did not reach the speed test server on this network
# Labels over each figure in a network's card.
speed-result-download = Download
speed-result-upload = Upload
speed-result-ping = Ping
speed-result-for-downloads = For downloads
# In place of a figure that is not there yet.
speed-measuring = Measuring
speed-not-measured = Not measured
speed-waiting = Waiting
# Button that makes the share picture, and its tooltip.
speed-share = Share the result
speed-share-tip = Make a picture for social media: saved, and copied to paste
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = Saved in { $folder } and copied
speed-show-in-folder = Show in folder
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Measured against Cloudflare's speed test servers. Downloads running now share the networks with the test.
speed-footnote = Measured against Cloudflare's speed test servers. Results depend on the computer, its networks and the time of day.

## The speed test's share picture: notifications once it is made.

picture-ready = Your speed picture is ready
picture-copied = Copied too: paste it into a post or a chat.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = It could not be copied ({ $error }). Open it from the folder to post it.
picture-failed = The picture could not be made

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Another program is using the clipboard
clip-not-cleared = The clipboard could not be cleared
clip-no-memory = Not enough memory for the picture
clip-not-taken = The clipboard did not take the picture

## The speed limits dialog.

limits-title = Speed limits
# In place of a file name when the limits are for everything.
limits-all-downloads = All downloads together
limits-download = Download
limits-upload = Upload
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = Kilobytes per second
limits-unit-mb-tip = Megabytes per second
# { $note } is one of the three limits-note messages below.
limits-help = 0 means no limit. Use the arrows, the Up and Down keys or the mouse wheel. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = A torrent has no splits to choose: it takes pieces from every peer it finds, up to 128 at once. Its limits can't go below { $least }.
limits-note-web = All of this download's connections stay under this limit together.
limits-note-all = Web downloads and torrents stay under one download limit together. The upload limit is for torrents, which upload what they have while they download.
limits-connections = Connections
# Button: the app picks the number of connections.
limits-connections-auto = Auto
limits-connections-auto-tip = Let Rustium choose
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] { $count } connection for this download
       *[other] { $count } connections for this download
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] How many parts the file is fetched in at the same time. Auto uses { $count } on each network.
       *[other] How many parts the file is fetched in at the same time. Auto uses { $count } on each network.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = No limit
limits-no-limit-tip = Clear both limits, then press Apply
# Buttons; each is also its own tooltip.
limits-cancel = Cancel
limits-apply = Apply

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium on your TV
tv-open-address = Open this address in the browser on your TV, phone or laptop. They need to be on the same Wi-Fi as this computer.
tv-files-shared =
    { $count ->
        [one] { $count } file is shared.
       *[other] { $count } files are shared.
    }
tv-stop-sharing = Stop sharing
tv-stop-sharing-tip = Stop sharing on your Wi-Fi
tv-choose-files = Choose files
tv-choose-files-tip = Pick what to share
# Button; also its own tooltip.
tv-done = Done

## Watch on your TV or phone: the address of one shared file.

home-title = Watch on your TV or phone
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Scan with your phone, or open this address in any browser on the same Wi-Fi, to watch { $title } as a slideshow.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = Scan with your phone, or open this address in any browser on the same Wi-Fi to play “{ $title }”.
# { $title } is what plays, such as "4 files".
home-scan-in-order = Scan with your phone, or open this address in any browser on the same Wi-Fi, to play { $title } in the order you picked.
home-tvs = TVs on your network
home-play-on-tv = Play on TV
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = Play it on { $name }
home-play-started = It should start on the TV in a moment.
home-play-failed = The TV didn't accept it

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Nothing picked yet
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } file picked, played in this order
       *[other] { $count } files picked, played in this order
    }
stream-selected-video = 1 video selected
stream-selected-song = 1 song selected
stream-selected-file = 1 file selected
stream-selected-photos =
    { $count ->
        [one] { $count } photo selected
       *[other] { $count } photos selected
    }
# The Stream button, with what it will stream.
stream-start = Stream
stream-start-video = Stream video
stream-start-song = Stream song
stream-start-file = Stream file
stream-start-photos =
    { $count ->
        [one] Stream { $count } photo
       *[other] Stream { $count } photos
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] Stream { $count } file
       *[other] Stream { $count } files
    }
stream-start-tip = Start streaming
stream-cancel = Cancel
stream-cancel-tip = Leave stream mode
# Notification titles.
stream-share-failed = Couldn't start sharing
# { $name } is a file name.
stream-share-file-failed = Couldn't share { $name }
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }

## The Add dialog's video part.

video-look-for = Look for a video on this page
video-look-for-tip = Ask yt-dlp whether this page holds a video it can download
video-looking = Looking up the video
video-try-again = Try again
video-try-again-tip = Look the link up again
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } video
       *[other] { $count } videos
    }
video-live = Live streams can't be downloaded yet.
# A video look-up failed because the site wants the person signed in. { $site } is its address, such as "facebook.com".
video-needs-sign-in = { $site } needs you signed in for this video. Choose the browser you use it in under Sign-in below, then try again.
# The one-time video setup in the Add dialog. { $size }, { $done } and { $total } are sizes such as "150 MB"; { $reason } is a short sentence in English.
video-setup-needed = Video downloads need a few free helper programs (yt-dlp and the tools it uses), downloaded once: { $size }. Each file is checked before it is used.
video-setup-get = Get video tools
video-setup-tip = Download them now and check each file against its published checksum
video-setup-running = Getting the video tools
video-setup-progress = { $done } of { $total }
video-setup-starting = Starting
video-setup-failed = The video tools could not be set up: { $reason }
video-setup-first = Get the video tools first, then add the video.
video-setup-first-title = One step first
# Labels in front of each row of choices.
video-quality = Quality
video-sound-only = Sound only
video-subtitles = Subtitles
video-sign-in = Sign-in
# The first quality button; the others are "1080p" and the like.
video-quality-best = Best
video-quality-best-tip = The best picture and sound there is
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] At most { $count } line of picture
       *[other] At most { $count } lines of picture
    }
video-quality-unreachable-tip = This video isn't that sharp
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = Needs ffmpeg, which is missing; the sound is kept as the site has it
video-mp3-tip = Sound only, as an mp3 file
video-m4a-tip = Sound only, as an m4a file (no quality lost)
# Subtitle choice: none.
video-subtitles-off = Off
video-subtitles-off-tip = No subtitles
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Made by the site's speech recognition
video-subtitles-file-tip = Put into the video file
# The subtitle choice for a playlist.
video-subtitles-english = English, when there is one
# Sign-in choice: no browser.
video-sign-in-off = Off
video-sign-in-tip = For videos that need you signed in. Uses that browser's sign-in, read on this computer only. Off unless you choose a browser.
# The playlist checklist.
video-select-all = Select all
video-select-all-tip = Tick or clear every video in the list
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $count } of { $total } chosen
       *[other] { $count } of { $total } chosen
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (can't be downloaded)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = One network
video-one-network-tip = Video sites sign each link for one internet address, so a video downloads over one network, not all of them.
video-no-ffmpeg = ffmpeg missing: single-file formats only
video-ytdlp-checking = Checking for a newer yt-dlp
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp updated to { $version }
video-ytdlp-up-to-date = yt-dlp { $version }, up to date
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = Update failed: { $error }
video-check-update = Check for update
video-update-tip = Look for a newer yt-dlp now. Sites change often, so it also checks once a day.
# Notifications: each title, then its text.
video-still-looking-title = Still looking
video-still-looking = Wait a moment while the video is looked up.
video-cannot-download-title = That video can't be downloaded
video-nothing-chosen-title = Nothing chosen
video-nothing-chosen = Tick at least one video.
video-add-failed-title = A video could not be added
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } video link was left out
       *[other] { $count } video links were left out
    }
video-links-left-out = Video links open one at a time, so you can choose each one's quality.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Browsers
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = The browser extension hands downloads and videos to Rustium Downloader. If a browser says Needs repair, press Repair.
integrations-no-browser = No supported browser found. Rustium works with Chrome, Edge, Brave, Opera, Vivaldi and Firefox.
integrations-get-extension = Get the extension
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = Open the page with the extension for { $browser }
integrations-repair = Repair
integrations-repair-tip = Set { $browser } up again and test the connection
integrations-repaired-title = Repaired
integrations-repaired = { $browser } can reach Rustium Downloader.
integrations-not-connected = { $browser } still isn't connected
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader can't find itself
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder Quick Action
integrations-shell-explorer = Explorer right-click entry
integrations-shell-finder-repair-tip = Add the Finder Quick Action again
integrations-shell-explorer-repair-tip = Add the Explorer right-click entry again
integrations-shell-ready = Ready
integrations-shell-not-added = Not added
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Right-click a video or song and choose “{ $label }”.
integrations-shell-added-title = Added
integrations-shell-added = Right-click a video or song to stream it.
# { $error } is the reason, from the system.
integrations-shell-failed = Couldn't add the entries ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Nothing to stream
integrations-file-gone = That file isn't there any more.
integrations-share-failed = Couldn't start sharing
# { $name } is a file name.
integrations-share-file-failed = Couldn't share { $name }

## Updates: the button in the status bar.

update-restart = Restart to update
# { $version } is a version such as "0.5.0".
update-ready-tip = Version { $version } is ready: restart to install it
update-available = Version { $version } is out
update-available-tip = Open the release page

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Share your speed
# The two shapes of the picture, as on social apps.
picture-story = Story
picture-square = Square
# Shown in place of the picture while it is drawn.
picture-making = Making the picture
picture-note = Saved in your Pictures folder and copied, ready to paste into a post.
# Button.
picture-save = Save and copy
# Button.
picture-cancel = Cancel

# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Phone (mobile data)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Speed test
# Above the big figure when every network was measured together.
card-all-networks = All networks together
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = Ethernet
card-net-phone = Mobile data
card-net-other = Network
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = All together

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
ask-placeholder = Type a command, like { $example }
# Tooltip on the orb: one press listens, the next answers. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac). Two spaces before it.
ask-orb-tip = Press to talk  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Listening
# Shown beside the orb while spoken words are turned into text.
ask-thinking = Thinking

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Pause all
ask-cmd-resume-all = Resume all
ask-cmd-pause = Pause { $name }
ask-cmd-resume = Resume { $name }
ask-cmd-cancel = Cancel { $name }
ask-cmd-finish-one = When will { $name } finish
ask-cmd-finish-all = When will everything finish
ask-cmd-left = What is left
ask-cmd-download-copied = Download what I copied
ask-cmd-stream = Stream { $name } to the TV
ask-cmd-pick-stream = Choose what to watch on a TV or phone
ask-cmd-show-in-folder = Show { $name } in its folder
ask-cmd-open-folder = Open the downloads folder
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Limit speed to { $speed }
ask-cmd-no-limit = Remove the speed limit
ask-cmd-only-wifi = Use only Wi-Fi
ask-cmd-every-network = Use every network
ask-cmd-help = What can I say
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = that download
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = No command fits
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = No command fits. Try "{ $first }" or "{ $second }"

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = No download called "{ $words }" on the list
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Say a speed too, like "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Say which one to cancel, like "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = Not sure what to do. Try "{ $first }" or "{ $second }"

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = That download is no longer on the list
ask-nothing-downloading = Nothing is downloading
ask-paused-count = { $count ->
    [one] Paused { $count } download
   *[other] Paused { $count } downloads
}
ask-nothing-paused = Nothing is paused
ask-resumed-count = { $count ->
    [one] Resumed { $count } download
   *[other] Resumed { $count } downloads
}
ask-already-done = { $name } is already done
ask-already-paused = { $name } is already paused
ask-already-downloading = { $name } is already downloading
ask-paused-one = Paused { $name }
ask-resumed-one = Resumed { $name }
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } is already done. Its menu can remove it
ask-cancelled = Cancelled { $name }
ask-finish-done = { $name } is done
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } finishes in about { $time }
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } is paused with { $size } to go
ask-finish-paused = { $name } is paused
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } stopped: { $reason }
ask-finish-queued = { $name } is waiting its turn
ask-finish-starting = { $name } is starting, no time yet
# { $time } is a time from "About a time" below.
ask-all-finish-in = Everything finishes in about { $time }
ask-all-no-time = { $count ->
    [one] { $count } download on the way, no time yet
   *[other] { $count } downloads on the way, no time yet
}
ask-nothing-left = Nothing left. All done
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left = { $count ->
    [one] { $count } download left
   *[other] { $count } downloads left
}
ask-left-size = { $count ->
    [one] { $count } download left, { $size } to go
   *[other] { $count } downloads left, { $size } to go
}
ask-left-time = { $count ->
    [one] { $count } download left, about { $time }
   *[other] { $count } downloads left, about { $time }
}
ask-left-size-time = { $count ->
    [one] { $count } download left, { $size } to go, about { $time }
   *[other] { $count } downloads left, { $size } to go, about { $time }
}
ask-no-link = No download link on the clipboard
ask-bad-link = That link can't be downloaded
ask-started-count = { $count ->
    [one] Started { $count } download
   *[other] Started { $count } downloads
}
ask-still-downloading = { $name } is still downloading
ask-cant-play = { $name } can't play on a TV
ask-streaming = Streaming { $name }
ask-nothing-to-watch = Nothing finished to watch yet
ask-pick-watch = Pick what to watch
# The download's file was shown in its folder.
ask-showing = Showing { $name }
ask-opened-folder = Opened the downloads folder
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Speed limit { $speed }
ask-limit-off = No speed limit
ask-no-wifi = No Wi-Fi network on this computer
ask-only-wifi-done = Using only Wi-Fi
# Every network was turned on, and the computer has only one.
ask-one-network = Using your one network
# Every network was turned on. { $count } is 2 or more.
ask-all-networks = { $count ->
   *[other] Using all { $count } networks
}
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = Try "{ $first }", "{ $second }" or "{ $third }"

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = a minute
ask-about-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = Didn't catch that. Press the orb and speak
# Words were heard but no command in them.
ask-heard-no-command = Didn't catch a command
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = Press { $key } to cancel { $name }
ask-mic-off = Microphone access is off for Rustium in system settings
ask-no-mic = No microphone found
# { $error } is the reason, from the system, in English.
ask-hear-failed = Couldn't hear that: { $error }
ask-voice-busy = The voice model is busy
ask-voice-load-failed = The voice model could not be loaded

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Talk to Rustium
ask-offer-text = Voice runs on this computer. Rustium fetches a small English speech model once ({ $size }, Moonshine Tiny, MIT licence) from the sherpa-onnx project on GitHub, checks it and keeps it in its own folder. What you say is never saved or sent anywhere.
# Button. Two spaces before the size.
ask-offer-turn-on = Turn on voice  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Try again  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Fetch the voice model once
# Button that closes the card.
ask-offer-not-now = Not now
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Keep typing commands  { $key } closes the bar
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Turn on voice  { $size }, stays on this computer
# Tooltip on that link.
ask-voice-on-tip = Speak your commands, offline
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Press the orb or { $keys } to talk
# Foot of the bar while it listens.
ask-voice-stop = Press the orb again when you're done
# Link at the foot of the bar.
ask-voice-off = Turn voice off
# Tooltip on that link.
ask-voice-off-tip = Delete the voice model
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Getting the voice model  { $percent }%
ask-voice-checking = Checking the voice model
# Beside the orb once the voice model is in place.
ask-voice-ready = Voice is ready. Press the orb and speak
# After Turn voice off.
ask-voice-removed = Voice is off. The model was deleted

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } choose
# { $key } is the Enter key's name.
ask-keys-run = { $key } run
# { $key } is the Esc key's name.
ask-keys-close = { $key } close
# While it listens. { $key } is the Esc key's name.
ask-keys-cancel = { $key } cancel

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = No data folder
ask-model-folder-failed = Could not make the voice folder: { $error }
ask-model-start-failed = Could not start the download: { $error }
ask-model-unreachable = Could not reach GitHub: { $error }
ask-model-save-failed = Could not save the voice model: { $error }
ask-model-stopped = The download stopped: { $error }
ask-model-too-big = The file was bigger than the voice model should be
ask-model-bad-fingerprint = The file did not match the voice model's fingerprint, so it was thrown away
ask-model-unpack-failed = Could not unpack the voice model: { $error }
ask-model-open-failed = Could not open the voice model: { $error }
ask-model-read-failed = Could not read the voice model: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = { $file } in the voice model has the wrong size
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = { $file } in the voice model did not match its fingerprint
ask-model-missing-file = The voice model was missing a file
ask-model-place-failed = Could not put the voice model in place: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

# Short states beside the browser's name.
handoff-state-connected = Connected
handoff-state-add = Add the extension
handoff-state-repair = Needs repair
# { $why } is the computer's own reason, in English.
handoff-detail-cant-reach = { $browser } can't reach Rustium Downloader: { $why }.
# { $version } is the extension's version, { $ago } a time such as "3 minutes ago".
handoff-detail-version = Extension { $version }, last heard from { $ago }.
handoff-detail-heard = Last heard from { $ago }.
handoff-detail-still-added = Last heard from { $ago }. Is the extension still added to { $browser }?
handoff-detail-ready = Rustium Downloader is ready for { $browser }. Add the extension to finish.
handoff-ago-now = just now
handoff-ago-minutes = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
}
handoff-ago-hours = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
}
handoff-ago-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Your phone
phone-menu-line = Send links from your phone to this computer and follow them as they download.
phone-none = No phone paired yet.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Pair a phone
phone-pair-another = Pair another phone
phone-pair-tip = Show a code to scan with your phone
phone-remove = Remove
phone-remove-tip = Remove this phone. It pairs again to send links.
phone-where = On the phone: Rustium Downloader, Settings, Your computer.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Last used just now
phone-used-minutes = { $count ->
    [one] Last used { $count } minute ago
   *[other] Last used { $count } minutes ago
}
phone-used-hours = { $count ->
    [one] Last used { $count } hour ago
   *[other] Last used { $count } hours ago
}
phone-used-days = { $count ->
    [one] Last used yesterday
   *[other] Last used { $count } days ago
}
# The pairing screen.
phone-pair-title = Pair your phone
phone-pair-scan = Open Rustium Downloader on your phone, then Settings, Your computer, and scan this code. The phone's camera works too.
phone-pair-once = The code works once, for 10 minutes. Your phone and this computer need the same Wi-Fi.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Remember this phone
phone-remember-line = Otherwise this computer forgets the phone when Rustium Downloader closes.
# Under a phone paired without that tick.
phone-session = Forgotten when Rustium Downloader closes
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = For a home network you trust: the link on your own Wi-Fi is not encrypted.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = Paired with { $phone }
phone-paired-line = Links you send from it start downloading here.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = From { $phone }
phone-no-network = This computer is not on a home network. Connect it to the same Wi-Fi as your phone.
# { $error } is the computer's own reason, in English.
phone-link-failed = Couldn't start the connection for phones: { $error }
phone-no-data-folder = Rustium Downloader can't find its data folder.
