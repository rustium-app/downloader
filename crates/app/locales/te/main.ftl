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
time-seconds = { $s } సెక.
time-minutes = { $m } నిమి.
time-minutes-seconds = { $m } నిమి. { $s } సెక.
time-hours = { $h } గం.
time-hours-minutes = { $h } గం. { $m } నిమి.
# "12.4 MB of 340 MB"
format-progress = { $total }లో { $done }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = ఆది
weekday-mon = సోమ
weekday-tue = మంగళ
weekday-wed = బుధ
weekday-thu = గురు
weekday-fri = శుక్ర
weekday-sat = శని
month-1 = జన
month-2 = ఫిబ్ర
month-3 = మార్చి
month-4 = ఏప్రి
month-5 = మే
month-6 = జూన్
month-7 = జులై
month-8 = ఆగ
month-9 = సెప్టెం
month-10 = అక్టో
month-11 = నవం
month-12 = డిసెం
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
settings-language-system = కంప్యూటర్ భాష ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = వేగ పరిమితులు
status-speed-limits-tip = మొత్తం డౌన్‌లోడ్, అప్‌లోడ్ వేగాన్ని పరిమితం చేయండి
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = పరిమితి ↓ { $down }
status-limit-up = పరిమితి ↑ { $up }
status-limit-both = పరిమితి ↓ { $down }  ↑ { $up }
status-no-network = ఇంటర్నెట్ కనెక్షన్ కనుగొనబడలేదు

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = లింక్‌ను జోడించు
shortcut-paste-link = లింక్‌ను అతికించు
shortcut-open-torrent = .torrent ఫైల్‌ను తెరువు
shortcut-pause-all = అన్నీ పాజ్ చేయి
shortcut-resume-all = అన్నీ కొనసాగించు
shortcut-speed-limits = వేగ పరిమితులు
shortcut-stream-mode = టీవీలో లేదా ఫోన్‌లో చూడు
# Opens the command bar where you type or say what you want.
shortcut-ask = అడగండి
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = పాజ్ చేయి లేదా కొనసాగించు
shortcut-open = తెరువు
shortcut-reveal = ఫోల్డర్‌లో చూపు
shortcut-remove = జాబితా నుండి తీసివేయి
shortcut-stream = టీవీకి లేదా ఫోన్‌కు స్ట్రీమ్ చేయి
# Tabs of the details panel.
shortcut-tab-overview = వివరాలు: అవలోకనం
shortcut-tab-flow = వివరాలు: ప్రవాహం
shortcut-tab-files = వివరాలు: ఫైల్‌లు
shortcut-tab-trackers = వివరాలు: ట్రాకర్‌లు
shortcut-dashboard = డాష్‌బోర్డ్
shortcut-speed-test = స్పీడ్ టెస్ట్
shortcut-all = అన్ని డౌన్‌లోడ్‌లు
shortcut-active = డౌన్‌లోడ్ అవుతున్నవి
shortcut-completed = పూర్తయినవి
shortcut-videos = వీడియోలు
shortcut-music = సంగీతం
shortcut-documents = డాక్యుమెంట్‌లు
shortcut-archives = ఆర్కైవ్‌లు
shortcut-programs = ప్రోగ్రామ్‌లు
shortcut-images = చిత్రాలు
shortcut-search = వెతుకు
# The time range of the dashboard's charts.
shortcut-range-24h = డాష్‌బోర్డ్: గత 24 గంటలు
shortcut-range-7d = డాష్‌బోర్డ్: గత 7 రోజులు
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = నెట్‌వర్క్ 1 ఆన్ లేదా ఆఫ్
shortcut-network-2 = నెట్‌వర్క్ 2 ఆన్ లేదా ఆఫ్
shortcut-network-3 = నెట్‌వర్క్ 3 ఆన్ లేదా ఆఫ్
shortcut-network-4 = నెట్‌వర్క్ 4 ఆన్ లేదా ఆఫ్
shortcut-network-5 = నెట్‌వర్క్ 5 ఆన్ లేదా ఆఫ్
# The Esc key.
shortcut-back = వివరాలు, స్ట్రీమ్ మోడ్ లేదా టూర్‌ను మూసివేయి
# Switches between the light and the dark look.
shortcut-theme = లేత లేదా నలుపు
shortcut-settings = సెట్టింగ్‌లు
shortcut-shortcuts = కీబోర్డ్ షార్ట్‌కట్‌లు
shortcut-tour = టూర్ చూడు
shortcut-close-settings = సెట్టింగ్‌లను మూసివేయి
shortcut-mac-hide = Rustium Downloaderను దాచు (Mac)
shortcut-mac-quit = Rustium Downloader నుండి నిష్క్రమించు (Mac)
shortcut-win-minimise = విండోను కనిష్ఠీకరించు
shortcut-win-maximise = విండోను గరిష్ఠీకరించు
shortcut-win-close = విండోను మూసివేయి
shortcut-confirm = డైలాగ్‌ను నిర్ధారించు
shortcut-cancel = డైలాగ్‌ను రద్దు చేయి
shortcut-tour-next = టూర్: తర్వాత
shortcut-tour-back = టూర్: వెనుకకు
shortcut-start-stream = స్ట్రీమ్ మోడ్: స్ట్రీమింగ్ ప్రారంభించు

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = డౌన్‌లోడ్‌లు
# Shortcuts that act on one download.
shortcut-group-selected = పాయింటర్ కింద ఉన్న లేదా మీరు ఎంచుకున్న డౌన్‌లోడ్
shortcut-group-view = నావిగేషన్
shortcut-group-window = విండో, యాప్
shortcut-group-dialogs = డైలాగ్‌లు, టూర్, స్ట్రీమ్ మోడ్

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = కీబోర్డ్ షార్ట్‌కట్‌లు
# Placeholder in the sheet's search field.
sheet-search-placeholder = షార్ట్‌కట్‌లను వెతకండి
# Shown when the search finds nothing.
sheet-no-match = దీనికి సరిపోయే షార్ట్‌కట్ లేదు
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = అన్ని కీలు ఒకే చోట. ఏ బటన్ కీనైనా చూడాలంటే దానిపై పాయింటర్ ఉంచండి
# The same line on a Mac.
sheet-page-note-mac = అన్ని కీలు ఒకే చోట. ⌘ అంటే Command కీ
# Button that opens the sheet over the main window.
sheet-page-open = జాబితాను తెరువు
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = ఈ జాబితాను ప్రధాన విండోపై చూపుతుంది  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = అప్‌డేట్‌ల కోసం తనిఖీ చేయి…
menu-hide-app = Rustium Downloaderను దాచు
menu-hide-others = ఇతరాలను దాచు
menu-show-all = అన్నీ చూపు
menu-quit = Rustium Downloader నుండి నిష్క్రమించు

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = డౌన్‌లోడ్‌లను వెతకండి
# Placeholder in the link field of the Add dialog.
app-link-placeholder = వెబ్ లేదా Magnet లింక్‌ను అతికించండి
# Notification title; the reason comes below it.
app-link-failed-title = ఆ లింక్‌ను డౌన్‌లోడ్ చేయడం సాధ్యం కాదు
# Notification when the last network that is on is switched off.
app-only-network-title = ఇది మీ ఏకైక నెట్‌వర్క్
app-only-network = డౌన్‌లోడ్ చేయడానికి Rustium Downloaderకు కనీసం ఒక నెట్‌వర్క్ అవసరం.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = క్లిప్‌బోర్డ్‌లో లింక్ లేదు
app-no-link = డౌన్‌లోడ్ లింక్‌ను కాపీ చేసి, ఇక్కడ Ctrl+V నొక్కండి.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = ఇక్కడ స్ట్రీమ్ చేయడానికి ఏమీ లేదు
app-cannot-stream = పూర్తయిన వీడియోలు, పాటలు, ఫోటోలను మాత్రమే స్ట్రీమ్ చేయవచ్చు.

## Sidebar rows and the list's title for each view.

filter-all = అన్నీ
filter-active = డౌన్‌లోడ్ అవుతున్నవి
filter-completed = పూర్తయినవి

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = వీడియోలు
kind-music = సంగీతం
kind-documents = డాక్యుమెంట్‌లు
kind-archives = ఆర్కైవ్‌లు
kind-programs = ప్రోగ్రామ్‌లు
kind-images = చిత్రాలు
kind-other = ఇతరాలు

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = లేత రూపం
# Tooltip of the same button in the light look.
toolbar-dark-appearance = నలుపు రూపం
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = స్ట్రీమ్ చేసేవి ఎంచుకోవడం ఆపు
toolbar-tv-sharing = మీ Wi-Fiలో స్ట్రీమ్ అవుతోంది. చిరునామా కోసం క్లిక్ చేయండి
toolbar-tv-choose = టీవీలో లేదా ఫోన్‌లో ఏం చూడాలో ఎంచుకోండి
toolbar-stream = స్ట్రీమ్

## Sidebar.

# Group headings.
sidebar-library = లైబ్రరీ
sidebar-kinds = రకాలు
sidebar-networks = నెట్‌వర్క్‌లు
sidebar-dashboard = డాష్‌బోర్డ్
sidebar-speed-test = స్పీడ్ టెస్ట్
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = డౌన్‌లోడ్‌లకు { $name } వాడు

## The download list.

# Title of the list in stream mode.
list-stream-title = ఏం స్ట్రీమ్ చేయాలో ఎంచుకోండి
# Line under the title in stream mode.
list-stream-order-hint = మీ టీవీలో లేదా ఫోన్‌లో ప్లే చేయాల్సినవాటిని, ప్లే కావాల్సిన క్రమంలో క్లిక్ చేయండి. తీసివేయడానికి మళ్లీ క్లిక్ చేయండి.
# Line under the title before anything was added.
list-ready = మీ కోసం సిద్ధంగా ఉంది
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } అంశం
       *[other] { $count } అంశాలు
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $speed } వేగంతో { $count } డౌన్‌లోడ్ అవుతోంది
       *[other] { $speed } వేగంతో { $count } డౌన్‌లోడ్ అవుతున్నాయి
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = ఇంకా డౌన్‌లోడ్‌లు లేవు
list-empty = ఎక్కడైనా లింక్‌ను కాపీ చేసి Ctrl+V నొక్కండి, లేదా మీరే జోడించండి.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = ఇక్కడ ఏమీ లేదు
list-empty-filtered = ఈ వీక్షణకు సరిపోయే డౌన్‌లోడ్‌లు ఇక్కడ కనిపిస్తాయి.
# Empty list in stream mode.
list-empty-stream-title = ఇక్కడ స్ట్రీమ్ చేయడానికి ఏమీ లేదు
list-empty-stream = పూర్తయిన వీడియోలు, పాటలు, ఫోటోలను స్ట్రీమ్ చేయవచ్చు. అవి ఇక్కడ కనిపిస్తాయి.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = లింక్‌ను అతికించు
list-add-link = లింక్‌ను జోడించు
list-open-torrent = .torrent తెరువు
# Tooltip of the Open .torrent button.
list-open-torrent-tip = .torrent ఫైల్‌ను తెరువు

## One download in the list.

# Badges next to the name.
row-paused = పాజ్ అయింది
row-queued = వేచి ఉంది
row-failed = విఫలమైంది
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] { $count } నెట్‌వర్క్ ద్వారా
       *[other] { $count } నెట్‌వర్క్‌ల ద్వారా
    }
row-torrent-details = టొరెంట్ వివరాలను పొందుతోంది
row-video-details = వీడియో వివరాలను పొందుతోంది
row-video-needs-sign-in = సైన్ ఇన్ అవసరం: డౌన్‌లోడ్‌ను జోడించులో సైన్ ఇన్ కింద మీ బ్రౌజర్‌ను ఎంచుకుని మళ్లీ ప్రయత్నించండి
row-connecting = కనెక్ట్ అవుతోంది
row-checking = డిస్క్‌లోని ఫైల్‌లను తనిఖీ చేస్తోంది
row-finding-peers = పీర్‌ల కోసం వెతుకుతోంది
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } పీర్
       *[other] { $count } పీర్‌లు
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } మిగిలి ఉంది
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = పరిమితి { $limit }
# Button for a finished file (its tooltip says the same).
row-open = తెరువు
# Tooltips of the row's small buttons.
row-reveal-tip = ఫోల్డర్‌లో చూపు
row-resume-tip = కొనసాగించు
row-retry-tip = మళ్లీ ప్రయత్నించు
row-pause-tip = పాజ్ చేయి
row-remove-tip = జాబితా నుండి తీసివేయి (ఫైల్ అలాగే ఉంటుంది)

## A download's right-click menu.

rowmenu-open = తెరువు
rowmenu-pause = పాజ్ చేయి
rowmenu-resume = కొనసాగించు
# Resume for a download that failed.
rowmenu-retry = మళ్లీ ప్రయత్నించు
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = వెంటనే ప్రారంభించు
rowmenu-reconnect = పీర్‌లకు మళ్లీ కనెక్ట్ చేయి
# Checks a torrent's files on disk again.
rowmenu-recheck = మళ్లీ తనిఖీ చేయి
# Submenus for this download's own speed limits.
rowmenu-download-limit = డౌన్‌లోడ్ పరిమితి
rowmenu-upload-limit = అప్‌లోడ్ పరిమితి
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = డౌన్‌లోడ్ పరిమితి: { $limit }
rowmenu-upload-limit-set = అప్‌లోడ్ పరిమితి: { $limit }
rowmenu-no-limit = పరిమితి లేదు
# Opens the speed limits dialog for this download.
rowmenu-set-number = సంఖ్యను సెట్ చేయి...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = కనెక్షన్‌లు
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = కనెక్షన్‌లు: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] ఆటోమేటిక్ (ప్రతి నెట్‌వర్క్‌లో { $count })
       *[other] ఆటోమేటిక్ (ప్రతి నెట్‌వర్క్‌లో { $count })
    }
rowmenu-reveal = ఫోల్డర్‌లో చూపు
rowmenu-copy-link = లింక్‌ను కాపీ చేయి
rowmenu-copy-magnet = Magnet లింక్‌ను కాపీ చేయి
# Opens the details panel.
rowmenu-details = వివరాలు
rowmenu-remove-from-list = జాబితా నుండి తీసివేయి
rowmenu-remove-delete = తీసివేసి, ఫైల్‌ను తొలగించు
# Takes an unfinished download off the list.
rowmenu-remove = తీసివేయి
# Notification after Copy link.
rowmenu-link-copied = లింక్ క్లిప్‌బోర్డ్‌లో ఉంది.

## The dialog that asks before a finished file is deleted.

remove-title = ఈ ఫైల్‌ను తొలగించాలా?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" ఈ కంప్యూటర్ నుండి తొలగించబడి, జాబితా నుండి తీసివేయబడుతుంది. దీన్ని రద్దు చేయలేరు.
# Button that closes the dialog (its tooltip says the same).
remove-keep = ఫైల్‌ను ఉంచు
# Button that deletes the file.
remove-delete = తొలగించు
remove-delete-tip = ఫైల్‌ను తొలగించు

## The Add link dialog.

add-title = డౌన్‌లోడ్‌ను జోడించు
# Note under the link field.
add-help = వెబ్ లింక్‌లు మీరు కనెక్ట్ అయిన ప్రతి నెట్‌వర్క్‌లో విభజించబడతాయి. Magnet లింక్‌లు, .torrent ఫైల్‌లు టొరెంట్‌లుగా డౌన్‌లోడ్ అవుతాయి. .torrent ఫైల్‌లను విండోపైకి లాగి వదలవచ్చు కూడా.
# The same note in editions that download from video sites.
add-help-video = వెబ్ లింక్‌లు మీరు కనెక్ట్ అయిన ప్రతి నెట్‌వర్క్‌లో విభజించబడతాయి. YouTube, Instagram, TikTok, ఇతర వీడియో సైట్‌ల లింక్‌లు తమ ఆప్షన్‌లను ఇక్కడ చూపుతాయి. Magnet లింక్‌లు, .torrent ఫైల్‌లు టొరెంట్‌లుగా డౌన్‌లోడ్ అవుతాయి.
# Button.
add-open-torrent = .torrent ఫైల్‌ను తెరువు
add-open-torrent-tip = ఈ కంప్యూటర్‌లోని .torrent ఫైల్‌లను ఎంచుకోండి
# Buttons (each tooltip says the same).
add-cancel = రద్దు చేయి
add-download = డౌన్‌లోడ్ చేయి

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = తెరువు
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name }: డౌన్‌లోడ్ చేయడం సాధ్యం కాదు
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] అది .torrent ఫైల్ కాదు
       *[other] కొన్ని ఫైల్‌లు .torrent ఫైల్‌లు కావు
    }
torrent-not-torrent = ఇక్కడ .torrent ఫైల్‌లను మాత్రమే తెరవవచ్చు. వెబ్ లేదా Magnet లింక్ కోసం, లింక్‌ను జోడించు నొక్కండి.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = కనిష్ఠీకరించు
window-maximise = గరిష్ఠీకరించు
window-restore = పునరుద్ధరించు
window-close = మూసివేయి

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $total }లో { $step }
tour-welcome-title = Rustium Downloaderకు స్వాగతం
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = ఇది ఒక చిన్న పరిచయం. దీనికి సుమారు ఒక నిమిషం పడుతుంది, ? బటన్ నుండి ఎప్పుడైనా మళ్లీ చూడవచ్చు.
tour-add-title = డౌన్‌లోడ్‌ను జోడించండి
tour-add = వెబ్ లింక్‌ను లేదా Magnet లింక్‌ను ఇక్కడ అతికించండి, లేదా ఇక్కడి నుండే .torrent ఫైల్‌ను తెరవండి. షార్ట్‌కట్‌లు Ctrl+N, Ctrl+O. .torrent ఫైల్‌లను విండోపైకి లాగి వదలవచ్చు కూడా.
tour-pause-title = అన్నింటినీ పాజ్ చేయండి లేదా కొనసాగించండి
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = నారింజ రంగు బటన్ ప్రతి డౌన్‌లోడ్‌ను పాజ్ చేస్తుంది. ఆకుపచ్చ బటన్ వాటన్నింటినీ ఆగిన చోటు నుండి మళ్లీ కొనసాగిస్తుంది.
tour-tv-title = మీ టీవీలో లేదా ఫోన్‌లో చూడండి
tour-tv = టీవీ నొక్కి, జాబితాలో ఒక వీడియోను లేదా 20 వరకు ఫోటోలను టిక్ చేయండి, ఆపై మీ ఫోన్‌తో QR కోడ్‌ను స్కాన్ చేయండి లేదా మీ టీవీ బ్రౌజర్‌లో చిరునామాను తెరవండి.
tour-search-title = డౌన్‌లోడ్‌ను కనుగొనండి
tour-search = జాబితాను ఫిల్టర్ చేయడానికి పేరులో కొంత భాగాన్ని టైప్ చేయండి. Ctrl+F నొక్కితే ఇక్కడికి వస్తారు.
tour-sidebar-title = మీ డౌన్‌లోడ్‌లను చూడండి
tour-sidebar = డౌన్‌లోడ్ అవుతున్నవి లేదా పూర్తయినవి, లేదా మీ వీడియోలు, సంగీతం, ఫోటోలు మొదలైనవి మాత్రమే చూడండి. కింద మీ నెట్‌వర్క్‌లు ఉంటాయి: Rustium Downloader ఒక వెబ్ డౌన్‌లోడ్‌ను వాటన్నింటిలో విభజించగలదు, మీరు ఏదైనా ఒకదాన్ని ఆఫ్ చేయవచ్చు.
tour-details-title = డౌన్‌లోడ్ వివరాలు
tour-details = ఏ డౌన్‌లోడ్‌నైనా క్లిక్ చేసి దాని భాగాల మ్యాప్, వేగం, పీర్‌లు, ఫైల్‌లను చూడండి.
tour-replay-title = ఈ టూర్‌ను మళ్లీ చూడండి
tour-replay = ఈ టూర్‌ను మళ్లీ చూడటానికి ఎప్పుడైనా ? నొక్కండి. Rustium Downloaderను ఆస్వాదించండి!
# Buttons on the cards (each tooltip says the same).
tour-start = టూర్ ప్రారంభించు
tour-finish = ముగించు
tour-next = తర్వాత
tour-not-now = ఇప్పుడు కాదు
tour-skip = టూర్ దాటవేయి
tour-back = వెనుకకు

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = డాష్‌బోర్డ్
# Under the title while nothing downloads.
dash-summary-idle = ప్రస్తుతం ఏదీ డౌన్‌లోడ్ కావడం లేదు
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $speed } వేగంతో { $count } డౌన్‌లోడ్ అవుతోంది
       *[other] { $speed } వేగంతో { $count } డౌన్‌లోడ్ అవుతున్నాయి
    }
# Button that opens the speed test.
dash-speed-test = స్పీడ్ టెస్ట్

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = మొత్తం ప్రోగ్రెస్
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } మిగిలి ఉంది
dash-progress-working-out-size = పరిమాణాన్ని లెక్కిస్తోంది
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = డేటా కోసం వేచి ఉంది
dash-progress-all-finished = అన్నీ పూర్తయ్యాయి
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = డౌన్‌లోడ్ చేయడానికి ఏమీ మిగల్లేదు
dash-progress-nothing-running = ఏదీ రన్ కావడం లేదు
# "it" is the glass ball.
dash-progress-start-hint = డౌన్‌లోడ్ ప్రారంభించండి

## Dashboard card: live speed.

dash-speed-title = వేగం
# Under the title: what the chart covers.
dash-speed-span = గత 3 నిమిషాలు
# Above the live download and upload speeds.
dash-speed-download = డౌన్‌లోడ్
dash-speed-upload = అప్‌లోడ్

## Dashboard card: downloaded over time.

dash-history-title = సమయం వారీగా డౌన్‌లోడ్
# Buttons that pick what the chart covers.
dash-range-24h = 24 గంటలు
dash-range-7d = 7 రోజులు
# Tooltips on those buttons.
dash-range-24h-tip = గత 24 గంటలు
dash-range-7d-tip = గత 7 రోజులు
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = గత 24 గంటల్లో { $size }
dash-history-total-7d = గత 7 రోజుల్లో { $size }

## Dashboard card: results (finished against failed or stuck).

dash-results-title = ఫలితాలు
# Under the number of finished downloads.
dash-results-finished = పూర్తయినవి
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = విఫలమైనవి
dash-results-none-finished = ఇంకా ఏదీ పూర్తి కాలేదు
dash-results-none-stuck = ఏదీ ఆగిపోలేదు
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } చూడాల్సి ఉంది
       *[other] { $count } చూడాల్సి ఉన్నాయి
    }

## Dashboard card: downloaded and left.

dash-left-title = అందినది, మిగిలినది
# Under the amount on disk.
dash-left-downloaded = అందినది
# Under the amount still to come.
dash-left-to-go = మిగిలినది
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = ఇంకా { $time }
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } పాజ్ అయింది
       *[other] { $count } పాజ్ అయ్యాయి
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = రోజువారీగా జోడించినవి
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = టొరెంట్‌లు

## Dashboard card: the hours grid.

dash-busy-title = మీరు డౌన్‌లోడ్ చేసే సమయం
dash-busy-note = ప్రకాశవంతమైన గంటల్లో ఎక్కువ డేటా వచ్చింది

## Dashboard card: the 3D speed ridges.

dash-ridges-title = గత 10 నిమిషాల వేగం
dash-ridges-empty = ఏదైనా డౌన్‌లోడ్ అవుతున్నప్పుడు శిఖరాలు ఏర్పడతాయి
dash-ridges-note = ఎత్తుగా ఉంటే ఆ వేగంలో ఎక్కువ సమయం

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = ఎక్కడి నుండి వచ్చింది
dash-sources-empty = సైట్‌లు ఇక్కడ కనిపిస్తాయి
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = టొరెంట్ పీర్‌లు
dash-networks-title = నెట్‌వర్క్ వారీగా
dash-networks-empty = నెట్‌వర్క్ ఏదీ కనుగొనబడలేదు
dash-biggest-title = అతి పెద్ద డౌన్‌లోడ్‌లు

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = ఈరోజు
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = { $time } సమయంలో
tile-week = గత 7 రోజులు
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] { $count } రోజున
       *[other] { $count } రోజుల్లో
    }
tile-average = సగటు వేగం
tile-average-note = ఈరోజు, పనిలో
tile-peak = గరిష్ఠ వేగం
tile-peak-note = ఈరోజు అత్యధికం
tile-time-left = మిగిలింది
# Stands in for the number when there is none.
tile-none = ఏదీ లేదు
tile-left-idle = ఏదీ లేదు
# { $count } downloads are running.
tile-left-running =

    { $count ->
        [one] { $count } యాక్టివ్
       *[other] { $count } యాక్టివ్
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } యాక్టివ్
       *[other] { $running } యాక్టివ్
    }, { $waiting ->
        [one] { $waiting } వేచి
       *[other] { $waiting } వేచి
    }
# Time saved by downloading each file over several connections at once.
tile-saved = గరిష్ఠంగా ఆదా
tile-saved-note = ఫైల్ విభజనతో
tile-connections = కనెక్షన్‌లు
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = ఒక్కొక్కటి { $speed }
tile-connections-none = ఏవీ తెరిచి లేవు
tile-peers = టొరెంట్ పీర్‌లు
tile-peers-none = టొరెంట్ ఏదీ లేదు
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] { $count } టొరెంట్‌లో
       *[other] { $count } టొరెంట్‌లలో
    }
tile-uploaded = ఈరోజు అప్‌లోడ్
tile-uploaded-note = టొరెంట్ పీర్‌లకు
# Uploaded against downloaded, such as "0.25".
tile-ratio = తిరిగి ఇచ్చింది
tile-ratio-note = అందిన ప్రతి 1కి
# The number is a time of day, such as "14:00".
tile-busiest = రద్దీ గంట
# Under "None" when nothing was downloaded.
tile-busiest-none = గత 24 గంటల్లో
tile-added = ఈరోజు కొత్తవి
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] జాబితాలో { $count }
       *[other] జాబితాలో { $count }
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = ఇప్పుడు
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } క్రితం
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = ఏదీ జోడించలేదు
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } డౌన్‌లోడ్
       *[other] { $count } డౌన్‌లోడ్‌లు
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = ప్రారంభం
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $speed }  ({ $time } వద్ద)

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = వేగ చరిత్ర
history-hint = గ్రాఫ్ కోసం ఒకదాన్ని క్లిక్ చేయండి
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = అత్యధికంగా { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = అత్యధికం
# { $time } such as "4 min".
history-ran = { $time } రన్ అయింది

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = స్ట్రీమ్ చేయి
details-stream-photos = ఫోటోలను స్ట్రీమ్ చేయి
details-stream-tip = Wi-Fi ద్వారా మీ టీవీలో లేదా ఫోన్‌లో చూడండి
details-close-tip = వివరాలను మూసివేయి
# Tabs.
details-tab-overview = అవలోకనం
details-tab-flow = ప్రవాహం
details-tab-files = ఫైల్‌లు
details-tab-trackers = ట్రాకర్‌లు
# The download's state, beside its name.
details-state-queued = వరుసలో వేచి ఉంది
details-state-connecting = కనెక్ట్ అవుతోంది
details-state-downloading = డౌన్‌లోడ్ అవుతోంది
details-state-paused = పాజ్ అయింది
details-state-finished = పూర్తయింది
details-state-failed = లోపంతో ఆగిపోయింది
# Key under the strip that shows which parts of the file are done.
details-legend-done = పూర్తయినవి
details-legend-arriving = ఇప్పుడు వస్తున్నవి
details-legend-missing = లేనివి
details-legend-not-yet = ఇంకా రానివి
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $count } భాగం, { $size }
       *[other] { $count } భాగాలు, ఒక్కొక్కటి { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] { $count } కనెక్షన్‌లో విభజించబడింది
       *[other] { $count } కనెక్షన్‌లలో విభజించబడింది
    }
details-map-resumable = పాజ్ చేసి కొనసాగించవచ్చు
# Said in place of the strip.
details-map-no-size = ఫైల్ ఎంత పెద్దదో సర్వర్ చెప్పలేదు, కాబట్టి దానికి భాగాల మ్యాప్ లేదు.
details-map-waiting = డేటా రావడం మొదలవగానే భాగాల మ్యాప్ కనిపిస్తుంది.
details-map-idle = ఈ డౌన్‌లోడ్ రన్ అయినప్పుడు భాగాల మ్యాప్ కనిపిస్తుంది.
# Labels over the numbers under the strip.
details-downloaded = డౌన్‌లోడ్ అయినది
details-download-speed = డౌన్‌లోడ్ వేగం
details-upload-speed = అప్‌లోడ్ వేగం
details-speed = వేగం
details-time-left = మిగిలిన సమయం
details-peers = పీర్‌లు
details-seeds = సీడ్‌లు
details-peers-found = కనుగొన్న పీర్‌లు
details-uploaded = అప్‌లోడ్ అయినది
details-connections = కనెక్షన్‌లు
details-networks = నెట్‌వర్క్‌లు
# The web server the file comes from.
details-server = సర్వర్
details-resume = పాజ్ చేసి కొనసాగించడం
# When the download was added.
details-added = జోడించబడింది
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (పరిమితి { $limit })
details-checking = ఫైల్‌లను తనిఖీ చేస్తోంది
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } కనెక్ట్ అయింది
       *[other] { $count } కనెక్ట్ అయ్యాయి
    }
# Under "Pause and resume".
details-supported = సపోర్ట్ చేస్తుంది
details-not-supported = సపోర్ట్ చేయదు
# Under "Added".
details-added-now = ఇప్పుడే
details-added-minutes =
    { $count ->
        [one] { $count } నిమిషం క్రితం
       *[other] { $count } నిమిషాల క్రితం
    }
details-added-hours =
    { $count ->
        [one] { $count } గంట క్రితం
       *[other] { $count } గంటల క్రితం
    }
details-added-days =
    { $count ->
        [one] { $count } రోజు క్రితం
       *[other] { $count } రోజుల క్రితం
    }
details-files-empty = టొరెంట్ వివరాలు ఇతర పీర్‌ల నుండి వచ్చినప్పుడు ఫైల్ జాబితా కూడా వస్తుంది.
details-trackers-empty = ఈ టొరెంట్‌లో ట్రాకర్‌లు లేవు, కాబట్టి Rustium Downloader బదులుగా DHT నెట్‌వర్క్ ద్వారా పీర్‌లను కనుగొంటుంది.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = నెట్‌వర్క్‌లు
flow-caption-connections = కనెక్షన్‌లు
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] తెరిచి ఉంది
       *[other] తెరిచి ఉన్నాయి
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] వాడబడింది
       *[other] వాడబడ్డాయి
    }
flow-caption-file = ఫైల్
flow-caption-files = ఫైల్‌లు
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = { $size }లో
flow-caption-peers = పీర్‌లు
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] కనెక్ట్ అయింది
       *[other] కనెక్ట్ అయ్యాయి
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] డేటా పంపింది
       *[other] డేటా పంపాయి
    }
flow-caption-pieces = భాగాలు
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = { $total }లో
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = కనెక్షన్ { $number }
flow-earlier-connections = మునుపటి కనెక్షన్‌లు
flow-other-connections = ఇతర కనెక్షన్‌లు
# Peers grouped together after the busiest few.
flow-other-peers = ఇతర పీర్‌లు
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] మరో { $count } ఫైల్
       *[other] మరో { $count } ఫైల్‌లు
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = భాగాలు
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = పంపుతోంది
flow-sent = పంపబడింది
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } పీర్
       *[other] { $figure } · { $count } పీర్‌లు
    }
flow-nothing-received = పీర్‌ల నుండి ఇంకా ఏమీ రాలేదు
flow-nothing-sent = ఇతర పీర్‌లకు ఇంకా ఏమీ పంపలేదు
# Said in place of the picture.
flow-empty-torrent = పీర్‌లు డేటా పంపడం మొదలుపెట్టగానే ప్రవాహం కనిపిస్తుంది.
flow-empty-web = డేటా రావడం మొదలవగానే ప్రవాహం కనిపిస్తుంది.
flow-empty-video = వీడియో డౌన్‌లోడ్‌లు ఒకే నెట్‌వర్క్‌ను వాడతాయి, కాబట్టి చూపడానికి విభజన లేదు.
flow-empty-idle = ఈ డౌన్‌లోడ్ రన్ అవుతున్నప్పుడు ప్రవాహం కనిపిస్తుంది.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader సెట్టింగ్‌లు
# The title at the top of the Settings window.
settings-title = సెట్టింగ్‌లు
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = వెర్షన్ { $version }
settings-section-general = సాధారణం
settings-section-downloads = డౌన్‌లోడ్‌లు
settings-section-networks = నెట్‌వర్క్‌లు
settings-section-browser = బ్రౌజర్
settings-section-video-sites = వీడియో సైట్‌లు
settings-section-torrents = టొరెంట్‌లు
settings-section-sharing = టీవీ, ఫోన్
settings-section-shortcuts = షార్ట్‌కట్‌లు
settings-section-help = సహాయం, టూర్
settings-section-updates = అప్‌డేట్‌లు
settings-section-about = పరిచయం
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = షార్ట్‌కట్‌లను వెతకండి
# Row title, shared by the torrent port and the home sharing port.
settings-port = పోర్ట్

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = మార్చు
# Tooltip of the Change button.
settings-folder-change-tip = వేరే ఫోల్డర్‌ను ఎంచుకోండి
# Tooltip of the folder icon button.
settings-folder-open-tip = ఈ ఫోల్డర్‌ను తెరువు
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = మళ్లీ ప్రధాన ఫోల్డర్‌ను వాడు
# Button in the system's folder picker.
settings-folder-pick = ఈ ఫోల్డర్‌ను వాడు

## Settings > General

settings-general-line = Rustium Downloader ఎలా ప్రారంభమవుతుంది, ఎలా మూసుకుంటుంది, మీకు ఎలా తెలియజేస్తుంది
# Card title.
settings-general-starting = ప్రారంభం, మూసివేత
# Switch on a Mac.
settings-general-start-mac = Macతో పాటు ప్రారంభించు
# Switch on Windows.
settings-general-start-computer = కంప్యూటర్‌తో పాటు ప్రారంభించు
settings-general-start-note = మీరు సైన్ ఇన్ చేసినప్పుడు నేపథ్యంలో నిశ్శబ్దంగా తెరుచుకుంటుంది, కాబట్టి డౌన్‌లోడ్‌లు మళ్లీ కొనసాగుతాయి
settings-general-tray = మూసినప్పుడు ట్రేలో ఉంచు
settings-general-tray-note = విండోను మూసినా యాప్, దాని డౌన్‌లోడ్‌లు రన్ అవుతూనే ఉంటాయి
# Card title.
settings-general-notifications = నోటిఫికేషన్‌లు
settings-general-notify = డౌన్‌లోడ్ పూర్తయినప్పుడు నాకు తెలియజేయి
settings-general-notify-note = విండో మూలలో ఒక చిన్న సందేశం
settings-general-language = భాష
settings-general-language-note = యాప్‌లోని పదాలు

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] డౌన్‌లోడ్ పూర్తయింది
       *[other] { $count } డౌన్‌లోడ్‌లు పూర్తయ్యాయి
    }

## Settings > Downloads

settings-downloads-line = పూర్తయిన ఫైల్‌లు ఎక్కడ సేవ్ అవుతాయి, Rustium వాటిని ఎంత వేగంగా తెస్తుంది
# Card title.
settings-downloads-where = ఫైల్‌లు ఎక్కడికి వెళ్తాయి
settings-downloads-main = ప్రధాన ఫోల్డర్
settings-downloads-main-note = ఒక రకానికి సొంత ఫోల్డర్ లేకపోతే, అన్నీ ఇక్కడికే వెళ్తాయి
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = ప్రధాన ఫోల్డర్ లాగానే
# Card title.
settings-downloads-speed = వేగం, నిలకడ
# How many downloads run at the same time.
settings-downloads-at-once = ఒకేసారి డౌన్‌లోడ్‌లు
settings-downloads-at-once-note = మిగతావి వరుసలో తమ వంతు కోసం వేచి ఉంటాయి
settings-downloads-connections = ప్రతి నెట్‌వర్క్‌లో కనెక్షన్‌లు
settings-downloads-connections-note = ప్రతి వెబ్ డౌన్‌లోడ్ ఆన్‌లో ఉన్న ప్రతి నెట్‌వర్క్‌లో ఇన్ని కనెక్షన్‌లు తెరుస్తుంది
settings-downloads-retries = మళ్లీ ప్రయత్నాలు
settings-downloads-retries-note = తెగిన కనెక్షన్ వదిలేసే ముందు ఎన్నిసార్లు మళ్లీ ప్రయత్నిస్తుంది
settings-downloads-apply-note = మార్పులు వెంటనే అమలవుతాయి. ఇప్పటికే రన్ అవుతున్న డౌన్‌లోడ్‌లు కొన్ని సెకన్లలో కొత్త కనెక్షన్ సంఖ్యను తీసుకుంటాయి.

## Settings > Video sites (only in editions with video sites)

settings-video-line = YouTube, Instagram, Facebook, TikTok, X లింక్‌ల కోసం
# Card title.
settings-video-saving = వీడియోలను సేవ్ చేయడం
settings-video-folder = ఫోల్డర్
settings-video-folder-own = సైట్‌ల నుండి వీడియోలు ఇక్కడికి వెళ్తాయి
settings-video-folder-same = మీ వీడియోల ఫోల్డర్ లాగానే
settings-video-quality = క్వాలిటీ
settings-video-quality-note = లింక్‌లో అనేక క్వాలిటీలు ఉన్నప్పుడు వాడబడుతుంది. ఒక్క వీడియోకు వేరేదాన్ని ఎంచుకోవచ్చు
settings-video-rights = మీకు ఉంచుకునే హక్కు ఉన్నవాటిని మాత్రమే డౌన్‌లోడ్ చేయండి. కొన్ని సైట్‌లు తమ నిబంధనలలో డౌన్‌లోడ్‌లను అనుమతించవు.

## Settings > Networks

settings-networks-line = మీకున్న ప్రతి కనెక్షన్ ద్వారా Rustium ఒకే ఫైల్‌ను తేగలదు
# Card title.
settings-networks-all = అన్ని నెట్‌వర్క్‌లు ఒకేసారి
# Switch.
settings-networks-combine = నెట్‌వర్క్‌లను కలుపు
settings-networks-combine-note = ప్రతి వెబ్ డౌన్‌లోడ్‌ను Wi-Fi, ఈథర్‌నెట్, కనెక్ట్ చేసిన ఫోన్ మధ్య కలిపి విభజిస్తుంది
# Row title, before a choice of networks.
settings-networks-only = ఒకే నెట్‌వర్క్ వాడు
settings-networks-only-note = డౌన్‌లోడ్‌లు ఈ నెట్‌వర్క్ ద్వారా మాత్రమే జరుగుతాయి
# Card title.
settings-networks-yours = మీ నెట్‌వర్క్‌లు
settings-networks-none = ఇంకా నెట్‌వర్క్‌లు కనుగొనబడలేదు. డౌన్‌లోడ్‌లు ఈ కంప్యూటర్ సాధారణ కనెక్షన్‌ను వాడతాయి.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } బదిలీ అయింది
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count } డౌన్‌లోడ్ జరుగుతోంది
       *[other] { $ip }  ·  { $count } డౌన్‌లోడ్‌లు జరుగుతున్నాయి
    }
settings-networks-last-on = ఆన్‌లో ఉన్న చివరి నెట్‌వర్క్ ఎప్పుడూ ఆన్‌లోనే ఉంటుంది, కాబట్టి డౌన్‌లోడ్‌లకు ఒక దారి ఉంటుంది. టొరెంట్‌లు కంప్యూటర్ సాధారణ మార్గాన్ని వాడతాయి.

## Settings > Browser

settings-browser-line = ఏ లింక్‌పైనైనా కుడి-క్లిక్ చేసి, “Rustium Downloaderతో డౌన్‌లోడ్ చేయి” ఎంచుకోండి
# Card title.
settings-browser-card = ప్రతి బ్రౌజర్‌లో ఎక్స్‌టెన్షన్
# A browser's state.
settings-browser-connected = కనెక్ట్ అయింది
settings-browser-not-connected = కనెక్ట్ కాలేదు
settings-browser-not-installed = ఈ కంప్యూటర్‌లో లేదు
# The extension worked in this browser before and something broke since.
settings-browser-broken = పని చేయడం లేదు
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } ఇక Rustium Downloader‌ను చేరుకోలేకపోతోంది.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = త్వరలో వస్తోంది
settings-browser-firefox-note = Mozilla తనిఖీ చేసిన యాడ్-ఆన్‌లను మాత్రమే Firefox జోడిస్తుంది. మాది త్వరలో వస్తుంది.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = కనెక్ట్ చేయి
settings-browser-connect-tip = { $browser }ను సెటప్ చేసి ఎక్స్‌టెన్షన్‌ను జోడించు
settings-browser-reinstall = మళ్లీ ఇన్‌స్టాల్ చేయి
settings-browser-reinstall-tip = { $browser }ను మళ్లీ సెటప్ చేసి ఎక్స్‌టెన్షన్‌ను మళ్లీ జోడించు
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Chromium ఆధారిత మరో బ్రౌజర్
settings-browser-other-note = ఎక్స్‌టెన్షన్‌ను మీరే జోడించండి. వాటిలో చాలావాటిలో ఇది పని చేస్తుంది.
settings-browser-get-file = ఎక్స్‌టెన్షన్ ఫైల్‌ను పొందు
settings-browser-get-file-tip = ఎక్స్‌టెన్షన్‌ను సేవ్ చేసి, దాన్ని ఎలా జోడించాలో చూడు
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = ఫైల్‌లపై కుడి-క్లిక్
# Button beside the right-click entry when it is missing.
settings-browser-add-again = మళ్లీ జోడించు
settings-browser-privacy = ఎక్స్‌టెన్షన్ లింక్‌లను నేరుగా ఈ కంప్యూటర్‌లోని యాప్‌కు అందిస్తుంది. ఇది ఏ నెట్‌వర్క్ పోర్ట్‌నూ తెరవదు, మరెక్కడికీ ఏమీ పంపదు.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = { $browser }కు ఎక్స్‌టెన్షన్‌ను జోడించండి
ext-steps-title-other = మీ బ్రౌజర్‌కు ఎక్స్‌టెన్షన్‌ను జోడించండి
ext-steps-open = { $browser }లో { $page }ను తెరవండి.
ext-steps-open-other = మీ బ్రౌజర్ ఎక్స్‌టెన్షన్‌ల పేజీని తెరవండి. చాలా బ్రౌజర్‌లలో అది { $page }.
ext-steps-open-button = పేజీని తెరువు
ext-steps-open-tip = { $browser }లో { $page }ను తెరువు
ext-steps-developer = డెవలపర్ మోడ్‌ను ఆన్ చేయండి.
ext-steps-load = “ప్యాక్ చేయబడని ఎక్స్‌టెన్షన్‌లను లోడ్ చేయండి” ఎంచుకుని, ఆపై ఈ ఫోల్డర్‌ను ఎంచుకోండి:
ext-steps-show-folder = ఫోల్డర్‌ను చూపు
ext-steps-show-folder-tip = ఎక్స్‌టెన్షన్ ఉన్న ఫోల్డర్‌ను తెరువు
ext-steps-done = ఆ తర్వాత ఇక్కడికి తిరిగి రండి: ఎక్స్‌టెన్షన్ చేరగానే { $browser } పక్కన “కనెక్ట్ అయింది” అని కనిపిస్తుంది.
ext-steps-done-other = ఆ తర్వాత మీ బ్రౌజర్‌లో ఎక్స్‌టెన్షన్ బటన్‌ను క్లిక్ చేయండి: Rustium Downloaderను చేరుకోగానే అది “కనెక్ట్ అయింది” అని చూపిస్తుంది.
ext-steps-github = ఇదే ఎక్స్‌టెన్షన్ GitHubలోని ప్రతి రిలీజ్‌తో, దాని SHA-256 చెక్‌సమ్‌తో వస్తుంది.
ext-steps-github-button = రిలీజ్ పేజీ
ext-steps-github-tip = GitHubలో రిలీజ్ పేజీని తెరువు
# { $error } is the computer's own reason, in English.
ext-save-failed = ఎక్స్‌టెన్షన్‌ను సేవ్ చేయడం సాధ్యపడలేదు: { $error }
ext-open-failed = { $browser }ను తెరవడం సాధ్యపడలేదు: { $error }

## Settings > Torrents

settings-torrents-line = Magnet లింక్‌లు, .torrent ఫైల్‌లు
# Card title.
settings-torrents-peers = పీర్‌లను కనుగొనడం
# Switch.
settings-torrents-incoming = పీర్‌లు మీకు కనెక్ట్ అయ్యేలా అనుమతించు
settings-torrents-incoming-note = పీర్‌లు తక్కువగా ఉన్న టొరెంట్‌లకు సహాయపడుతుంది. నెట్‌వర్క్‌లో దీన్ని అనుమతించమని మీ కంప్యూటర్ అడగవచ్చు
# Note under the port.
settings-torrents-later = Rustium Downloader తదుపరిసారి ప్రారంభమైనప్పుడు అమలవుతుంది
settings-torrents-dht = DHT
settings-torrents-dht-note = ట్రాకర్ లేకుండా పీర్‌లను కనుగొంటుంది. Rustium Downloader తదుపరిసారి ప్రారంభమైనప్పుడు అమలవుతుంది
# Card title.
settings-torrents-seeding = పూర్తయిన తర్వాత అప్‌లోడ్
settings-torrents-seeding-note = టొరెంట్ పూర్తవగానే Rustium పీర్‌ల నుండి వైదొలగుతుంది. ఈ పరిమితులు ఇప్పుడే సేవ్ అవుతాయి, పూర్తయిన తర్వాత అప్‌లోడ్ చేసే సౌకర్యం వచ్చాక అమలవుతాయి.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = ఎంత తిరిగి పంపే వరకు అప్‌లోడ్ చేయాలి
settings-torrents-ratio-none = వెంటనే ఆపు
settings-torrents-ratio-half = సగం
settings-torrents-ratio-all = మొత్తం
settings-torrents-ratio-twice = రెండింతలు
# Row title; the choices below are times.
settings-torrents-time = లేదా గరిష్ఠంగా ఎంత సమయం
settings-torrents-time-none = పరిమితి లేదు
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } గంట
       *[other] { $count } గంటలు
    }

## Settings > TV and phone

settings-sharing-line = అదే Wi-Fiలోని ఏ బ్రౌజర్‌లోనైనా మీరు డౌన్‌లోడ్ చేసినవి చూడండి
# Card title.
settings-sharing-home = ఇంట్లో స్ట్రీమింగ్
settings-sharing-name = టీవీలు, ఫోన్‌లలో కనిపించే పేరు
settings-sharing-name-note = ఈ కంప్యూటర్ పేరు వాడాలంటే ఖాళీగా వదిలేయండి
settings-sharing-port-note = అది వాడుకలో ఉంటే, Rustium తర్వాతి కొన్నింటిని ప్రయత్నిస్తుంది
settings-sharing-apply = మీరు తదుపరిసారి స్ట్రీమింగ్ ప్రారంభించినప్పుడు మార్పులు అమలవుతాయి.
# Card title.
settings-sharing-privacy = Wi-Fiలో గోప్యత
settings-sharing-privacy-note = స్ట్రీమింగ్ ఆన్‌లో ఉన్నప్పుడు, అదే Wi-Fiలోని ఎవరైనా మీరు ఎంచుకున్న ఫైల్‌లను, వాటిని మాత్రమే తెరవగలరు. ఇంట్లో లేదా ఆఫీసులో వాడండి, పబ్లిక్ Wi-Fiలో స్ట్రీమింగ్ ఆపండి. ఏదీ మీ నెట్‌వర్క్ దాటి వెళ్లదు.

## Settings > Help and tour

settings-help-line = Rustium Downloaderలోని ప్రతి భాగానికి చిన్న గైడ్‌లు
settings-help-tour = గైడెడ్ టూర్
settings-help-tour-note = ప్రధాన విండోలోని ప్రతి భాగాన్ని ఒక్కొక్కటిగా చూపుతుంది
# Button.
settings-help-tour-button = టూర్ చూడు
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = ప్రధాన విండోలో ఒక నిమిషం పర్యటన  { $key }
# Button above a guide.
settings-help-back = అన్ని గైడ్‌లు
settings-help-back-tip = గైడ్‌ల జాబితాకు వెనుకకు
# Settings > Help: a card for when something goes wrong.
settings-help-report = ఏదైనా సమస్య వచ్చిందా?
settings-help-report-note = ఈ మధ్య యాప్ ఏమి చేసిందో దాని నివేదికను కాపీ చేసి, ఈమెయిల్ లేదా మెసేజ్‌లో అతికించండి. అందులో సైట్‌లు, వేగాలు మాత్రమే ఉంటాయి; పూర్తి లింక్‌లు, ఫైల్ పేర్లు, ఫోల్డర్‌లు ఎప్పుడూ ఉండవు.
# Button.
settings-help-report-button = నివేదికను కాపీ చేయి
# The button's label for a moment after it is pressed.
settings-help-report-copied = కాపీ అయింది
# Tooltip of the button.
settings-help-report-tip = నివేదికను క్లిప్‌బోర్డ్‌లో ఉంచుతుంది. దానంతట అదే ఏదీ పంపబడదు.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = డౌన్‌లోడ్‌ను జోడించండి
help-add-line = లింక్‌లు, అతికించిన లింక్‌లు, వదిలిన ఫైల్‌లు
help-add-step-1 = ఎక్కడైనా డౌన్‌లోడ్ లింక్‌ను కాపీ చేసి, యాప్‌లో Ctrl+V నొక్కండి. అది వెంటనే మొదలవుతుంది.
help-add-step-2 = లేదా + టైల్ (Ctrl+N) నొక్కి, లింక్‌ను అతికించి, డౌన్‌లోడ్ చేయి నొక్కండి.
help-add-step-3 = .torrent ఫైల్‌లను విండోపైకి లాగి వదలండి, లేదా Ctrl+Oతో తెరవండి.
help-add-step-4 = పూర్తయిన ఫైల్‌లు మీ డౌన్‌లోడ్‌లు ఫోల్డర్‌లోకి వెళ్తాయి. సెట్టింగ్‌లు > డౌన్‌లోడ్‌లలో ప్రతి రకానికి సొంత ఫోల్డర్ ఇవ్వవచ్చు.
help-pause-title = పాజ్, కొనసాగింపు, మళ్లీ ప్రయత్నం
help-pause-line = డౌన్‌లోడ్‌లు ఆగిన చోటు నుండే కొనసాగుతాయి
help-pause-step-1 = ఒక డౌన్‌లోడ్‌ను దాని పాజ్ బటన్‌తో పాజ్ చేయండి, లేదా పాయింటర్ దానిపై ఉండగా Ctrl+P నొక్కండి.
help-pause-step-2 = అన్నీ పాజ్ చేయి (Ctrl+Shift+P), అన్నీ కొనసాగించు (Ctrl+Shift+R) బటన్‌లు టైటిల్ బార్‌లో ఉంటాయి.
help-pause-step-3 = విఫలమైన డౌన్‌లోడ్‌కు మళ్లీ ప్రయత్నించు బటన్ కనిపిస్తుంది. Rustiumను ఎప్పుడైనా మూసివేయవచ్చు: పూర్తి కాని డౌన్‌లోడ్‌లు పాజ్ అయి తిరిగి వస్తాయి.
help-networks-title = అన్ని నెట్‌వర్క్‌లు ఒకేసారి
help-networks-line = ఒకే ఫైల్‌పై Wi-Fi, ఈథర్‌నెట్, ఫోన్
help-networks-step-1 = రెండో నెట్‌వర్క్‌ను కనెక్ట్ చేయండి: ఈథర్‌నెట్, లేదా USB టెథరింగ్ ద్వారా మీ ఫోన్.
help-networks-step-2 = Rustium కొన్ని సెకన్లలో దాన్ని గుర్తించి, ప్రతి వెబ్ డౌన్‌లోడ్‌ను వాటన్నింటిలో విభజిస్తుంది.
help-networks-step-3 = సైడ్‌బార్‌లో ఒక నెట్‌వర్క్‌ను ఆఫ్ చేయండి, లేదా ఒక్కటే వాడటానికి సెట్టింగ్‌లు > నెట్‌వర్క్‌లలో నెట్‌వర్క్‌లను కలుపు ఆఫ్ చేయండి.
help-networks-step-4 = స్టేటస్ బార్ ప్రతి నెట్‌వర్క్ రంగును, వేగాన్ని చూపుతుంది.
help-tv-title = మీ టీవీలో లేదా ఫోన్‌లో చూడండి
help-tv-line = పూర్తయిన వీడియోలు, పాటలు, ఫోటోలను స్ట్రీమ్ చేయండి
help-tv-step-1 = టీవీ టైల్ (Ctrl+T) నొక్కండి. స్ట్రీమ్ చేయగలవి జాబితాలో కనిపిస్తాయి.
help-tv-step-2 = ఒక వీడియో లేదా పాట, లేదా 20 వరకు ఫోటోలను టిక్ చేసి, స్ట్రీమింగ్ ప్రారంభించు నొక్కండి.
help-tv-step-3 = మీ ఫోన్‌తో QR కోడ్‌ను స్కాన్ చేయండి, లేదా మీ టీవీ బ్రౌజర్‌లో చిరునామాను తెరవండి. రెండూ ఒకే Wi-Fiలో ఉండాలి.
help-tv-step-4 = స్ట్రీమింగ్ ఆపడానికి టీవీ టైల్‌ను మళ్లీ నొక్కండి.
help-torrents-title = టొరెంట్‌లు
help-torrents-line = Magnet లింక్‌లు, .torrent ఫైల్‌లు
help-torrents-step-1 = Magnet లింక్‌ను ఇతర లింక్‌ల లాగే అతికించండి, లేదా .torrent ఫైల్‌ను తెరవండి.
help-torrents-step-2 = టొరెంట్‌పై కుడి-క్లిక్ చేసి, దాని పీర్‌లకు మళ్లీ కనెక్ట్ చేయండి, దాని డేటాను మళ్లీ తనిఖీ చేయండి లేదా వెంటనే ప్రారంభించండి.
help-torrents-step-3 = వివరాల ప్యానెల్ దాని పీర్‌లు, ఫైల్‌లు, ట్రాకర్‌లను చూపుతుంది.
help-limits-title = వేగ పరిమితులు
help-limits-line = మిగతా పనులకు కొంత చోటు ఉంచండి
help-limits-step-1 = అన్ని డౌన్‌లోడ్‌లు, అప్‌లోడ్‌లకు పరిమితి పెట్టడానికి స్టేటస్ బార్‌లో వేగ పరిమితులు (Ctrl+L) నొక్కండి.
help-limits-step-2 = ఒక డౌన్‌లోడ్‌కు సొంత పరిమితి ఇవ్వడానికి, లేదా అది ఎన్ని కనెక్షన్‌లు వాడాలో మార్చడానికి దానిపై కుడి-క్లిక్ చేయండి.
help-dashboard-title = డాష్‌బోర్డ్
help-dashboard-line = ఎంత, ఎంత వేగంగా, ఎక్కడి నుండి
help-dashboard-step-1 = సైడ్‌బార్ పైభాగం నుండి దీన్ని తెరవండి (Ctrl+0).
help-dashboard-step-2 = మొత్తం ప్రోగ్రెస్, గత కొన్ని నిమిషాల వేగం, రోజు లేదా గంట వారీగా మీరు డౌన్‌లోడ్ చేసినవి చూడండి.
help-extension-title = బ్రౌజర్ ఎక్స్‌టెన్షన్
help-extension-line = మీ బ్రౌజర్‌లో ఏ లింక్‌పైనైనా కుడి-క్లిక్ చేయండి
help-extension-step-1 = సెట్టింగ్‌లు > బ్రౌజర్‌లో, మీ బ్రౌజర్ పక్కన ఉన్న కనెక్ట్ చేయి నొక్కండి.
help-extension-step-2 = లింక్, చిత్రం లేదా వీడియోపై కుడి-క్లిక్ చేసి, “Rustium Downloaderతో డౌన్‌లోడ్ చేయి” ఎంచుకోండి.
help-extension-step-3 = బ్రౌజర్ పని చేయడం ఆగిపోతే, అక్కడ మళ్లీ ఇన్‌స్టాల్ చేయి నొక్కండి.
help-video-title = సైట్‌ల నుండి వీడియోలు
help-video-line = YouTube, Instagram, Facebook, TikTok, X
help-video-step-1 = పేజీ లింక్‌ను కాపీ చేసి Rustiumలో అతికించండి.
help-video-step-2 = క్వాలిటీని, లేదా ఆడియో మాత్రమే ఎంచుకోండి. సాధారణ ఎంపికను సెట్టింగ్‌లు > వీడియో సైట్‌లలో సెట్ చేయవచ్చు.
help-video-step-3 = ప్లేలిస్ట్ అయితే, మీకు కావలసిన వీడియోలను టిక్ చేయండి.
help-keys-title = కీబోర్డ్ షార్ట్‌కట్‌లు
help-keys-line = అన్ని కీలు, అవి ఎక్కడ దొరుకుతాయో
help-keys-step-1 = ఏ బటన్ ఏం చేస్తుందో, దాని కీ ఏమిటో చూడటానికి దానిపై పాయింటర్ ఉంచండి.
help-keys-step-2 = పూర్తి జాబితా కోసం Ctrl+/ నొక్కండి, లేదా సెట్టింగ్‌లు > షార్ట్‌కట్‌లు తెరిచి వెతకండి.

## Settings > Updates

updates-line = కొత్త వెర్షన్‌లు GitHubలోని Rustium Downloader రిలీజ్‌ల నుండి వస్తాయి
# Before the version number, such as "This version 0.1.0".
updates-this-version = ఈ వెర్షన్
updates-not-checked = ఇంకా తనిఖీ చేయలేదు
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = చివరి తనిఖీ: ఈరోజు { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = చివరి తనిఖీ: { $date }
updates-checked-earlier = చివరి తనిఖీ: కొంత కాలం క్రితం
# While it asks GitHub.
updates-checking = తనిఖీ చేస్తోంది
updates-latest = మీ దగ్గర తాజా వెర్షన్ ఉంది
# { $version } is the new version, such as "0.2.0".
updates-newer = వెర్షన్ { $version } వచ్చింది
# Button.
updates-get = పొందు
updates-get-tip = రిలీజ్ పేజీని తెరుస్తుంది
# Button.
updates-check-now = ఇప్పుడే తనిఖీ చేయి
updates-check-now-tip = తాజా వెర్షన్ కోసం GitHubను అడుగు
# Switch.
updates-automatic = ఆటోమేటిక్‌గా తనిఖీ చేయి
updates-automatic-note = Rustium Downloader ప్రారంభమైనప్పుడు రోజుకు ఒకసారి. మీ గురించి ఏదీ పంపబడదు
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = కొత్త వెర్షన్ వచ్చింది
# { $version } is the new version, such as "0.2.0".
updates-ready = వెర్షన్ { $version } సిద్ధంగా ఉంది. సెట్టింగ్‌లు, అప్‌డేట్‌లలో చూడండి.
# When a check fails.
updates-error-unreadable = GitHub పంపిన జవాబును Rustium చదవలేకపోయింది
updates-error-no-curl = తనిఖీ చేయడానికి ఈ కంప్యూటర్‌లో curl లేదు
updates-error-none-published = ఇంకా ఏ రిలీజ్ ప్రచురించబడలేదు
updates-error-unreachable = Rustium GitHubను చేరుకోలేకపోయింది. కనెక్షన్‌ను తనిఖీ చేసి మళ్లీ ప్రయత్నించండి

## Settings > About

about-tagline = Mac, Windows కోసం Rustలో రాసిన ఉచిత, ఓపెన్ సోర్స్ డౌన్‌లోడ్ మేనేజర్
# Card title.
about-this-build = ఈ బిల్డ్
about-version = వెర్షన్
# The day this copy was built.
about-built = బిల్డ్ తేదీ
about-commit = కమిట్
# When the build has no commit.
about-not-recorded = నమోదు కాలేదు
about-licence = లైసెన్స్
about-licence-note = వాడటానికి, మార్చడానికి, ఇతరులకు ఇవ్వడానికి ఉచితం
about-open-source = ఓపెన్ సోర్స్ భాగాలు
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } క్రేట్, దాని సొంత లైసెన్స్‌తో
       *[other] { $count } క్రేట్‌లు, ఒక్కొక్కటి దాని సొంత లైసెన్స్‌తో
    }
# Buttons that open and close the list of open-source parts.
about-show = చూపు
about-hide = దాచు
about-notices-tip = మూడవ పక్ష నోటీసులు
# Card title.
about-find-us = మమ్మల్ని కనుగొనండి
about-website = వెబ్‌సైట్
about-source = సోర్స్ కోడ్, సమస్యలు
# Label beside "Rustium Browser".
about-coming-soon = త్వరలో వస్తోంది
about-browser-note = ఈ కుటుంబంలో తర్వాతి యాప్. rustium.appలో అప్‌డేట్‌లు చూడండి.
about-support-title = Rustiumకు సపోర్ట్ చేయండి
about-support-note = Rustium Downloader ఉచితం. మీ విరాళం దాన్ని అలాగే ఉంచడంలో సహాయపడుతుంది
# Button.
about-support = సపోర్ట్ చేయి

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = తర్వాత రానున్నవి
about-coming-01 = వరుసలు, షెడ్యూల్: రాత్రి మొదలుపెట్టడం, నిర్ణీత సమయానికి ఆపడం, పూర్తయ్యాక కంప్యూటర్ ఆపేయడం
about-coming-02 = ఒక పేజీలోని అన్ని లింక్‌లను సేకరించే లింక్ గ్రాబర్
about-coming-03 = పూర్తయిన ఫైల్ చెక్కుచెదరలేదని నిరూపించే చెక్‌సమ్‌లు
about-coming-04 = మీరు పని చేస్తున్నప్పుడు పైనే ఉండే చిన్న విండో
about-coming-05 = సైట్ వారీ నియమాలు: హెడర్‌లు, కుకీలు, ప్రాక్సీ
about-coming-06 = ఇతర డౌన్‌లోడ్ మేనేజర్‌ల నుండి మీ జాబితాను తెచ్చుకోవడం
about-coming-07 = Macలో అన్ని నెట్‌వర్క్‌లు ఒకేసారి
about-coming-08 = మరిన్ని భాషలు
about-coming-09 = స్క్రిప్ట్‌లు, అసిస్టెంట్‌ల కోసం కమాండ్ లైన్, లోకల్ API
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = ఉత్తమం
prefs-quality-audio-only = ఆడియో మాత్రమే

## The speed test page.

speed-title = స్పీడ్ టెస్ట్
speed-subtitle = మీ నెట్‌వర్క్‌ల అసలు వేగం
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = పింగ్
speed-stage-download = డౌన్‌లోడ్
speed-stage-upload = అప్‌లోడ్
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = వేగవంతమైనది: { $name }
speed-choose-then-start = ఎలా టెస్ట్ చేయాలో ఎంచుకుని, ప్రారంభించండి
speed-press-start = కొలవడానికి ప్రారంభించు నొక్కండి
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = డౌన్‌లోడ్‌లకు { $speed }
speed-caption-uploads = అప్‌లోడ్‌లకు { $speed }
speed-caption-idle = పింగ్, డౌన్‌లోడ్, అప్‌లోడ్, నెట్‌వర్క్ వారీగా
# Buttons and their tooltips.
speed-stop = ఆపు
speed-stop-tip = టెస్ట్‌ను ఆపు
speed-start = ప్రారంభించు
speed-test-again = మళ్లీ టెస్ట్ చేయి
speed-start-tip = స్పీడ్ టెస్ట్‌ను ప్రారంభించు
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = మొబైల్ డేటాపై టెస్ట్ చేస్తే మీ ప్లాన్ నుండి { $mb } MB వరకు ఖర్చవుతుంది.
# The two ways to test, each a title with a line under it.
speed-mode-every = అన్ని నెట్‌వర్క్‌లు
speed-mode-every-sub = ఒక్కొక్కటిగా, తర్వాత అన్నీ కలిపి
speed-mode-one = ఒక నెట్‌వర్క్
speed-mode-one-sub = ఏదో ఎంచుకోండి
# Title of the card for all networks at once.
speed-all-together = అన్నీ కలిపి
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = వేగవంతమైన ఒక్క నెట్‌వర్క్ కంటే
speed-failed = ఈ నెట్‌వర్క్‌లో స్పీడ్ టెస్ట్ సర్వర్‌ను చేరుకోలేకపోయింది
# Labels over each figure in a network's card.
speed-result-download = డౌన్‌లోడ్
speed-result-upload = అప్‌లోడ్
speed-result-ping = పింగ్
speed-result-for-downloads = డౌన్‌లోడ్‌లకు
# In place of a figure that is not there yet.
speed-measuring = కొలుస్తోంది
speed-not-measured = కొలవలేదు
speed-waiting = వేచి ఉంది
# Button that makes the share picture, and its tooltip.
speed-share = ఫలితాన్ని షేర్ చేయి
speed-share-tip = సోషల్ మీడియా కోసం చిత్రాన్ని తయారు చేయి: సేవ్ చేసి, అతికించడానికి కాపీ చేస్తుంది
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = { $folder } ఫోల్డర్‌లో సేవ్ అయి, కాపీ అయింది
speed-show-in-folder = ఫోల్డర్‌లో చూపు
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Cloudflare స్పీడ్ టెస్ట్ సర్వర్‌లతో కొలవబడింది. ఇప్పుడు రన్ అవుతున్న డౌన్‌లోడ్‌లు టెస్ట్‌తో పాటు అవే నెట్‌వర్క్‌లను వాడుతున్నాయి.
speed-footnote = Cloudflare స్పీడ్ టెస్ట్ సర్వర్‌లతో కొలవబడింది. ఫలితాలు కంప్యూటర్, దాని నెట్‌వర్క్‌లు, రోజులోని సమయంపై ఆధారపడి ఉంటాయి.

## The speed test's share picture: notifications once it is made.

picture-ready = మీ వేగం చిత్రం సిద్ధంగా ఉంది
picture-copied = కాపీ కూడా అయింది: పోస్ట్‌లో లేదా చాట్‌లో అతికించండి.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = దాన్ని కాపీ చేయడం సాధ్యపడలేదు ({ $error }). పోస్ట్ చేయడానికి ఫోల్డర్ నుండి తెరవండి.
picture-failed = చిత్రాన్ని తయారు చేయడం సాధ్యపడలేదు

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = వేరే ప్రోగ్రామ్ క్లిప్‌బోర్డ్‌ను వాడుతోంది
clip-not-cleared = క్లిప్‌బోర్డ్‌ను క్లియర్ చేయడం సాధ్యపడలేదు
clip-no-memory = చిత్రానికి సరిపడా మెమరీ లేదు
clip-not-taken = క్లిప్‌బోర్డ్ చిత్రాన్ని తీసుకోలేదు

## The speed limits dialog.

limits-title = వేగ పరిమితులు
# In place of a file name when the limits are for everything.
limits-all-downloads = అన్ని డౌన్‌లోడ్‌లు కలిపి
limits-download = డౌన్‌లోడ్
limits-upload = అప్‌లోడ్
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = సెకనుకు కిలోబైట్‌లు
limits-unit-mb-tip = సెకనుకు మెగాబైట్‌లు
# { $note } is one of the three limits-note messages below.
limits-help = 0 అంటే పరిమితి లేదు. బాణాలు, పైకి, కిందికి బాణం కీలు లేదా మౌస్ వీల్ వాడండి. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = టొరెంట్‌లో ఎంచుకోవడానికి విభజనలు ఉండవు: అది కనుగొన్న ప్రతి పీర్ నుండి, ఒకేసారి 128 వరకు భాగాలు తీసుకుంటుంది. దాని పరిమితులు { $least } కంటే తగ్గవు.
limits-note-web = ఈ డౌన్‌లోడ్ కనెక్షన్‌లన్నీ కలిపి ఈ పరిమితి లోపలే ఉంటాయి.
limits-note-all = వెబ్ డౌన్‌లోడ్‌లు, టొరెంట్‌లు అన్నీ కలిపి ఒకే డౌన్‌లోడ్ పరిమితి లోపల ఉంటాయి. అప్‌లోడ్ పరిమితి టొరెంట్‌ల కోసం, అవి డౌన్‌లోడ్ అవుతూనే తమ దగ్గర ఉన్నది అప్‌లోడ్ చేస్తాయి.
limits-connections = కనెక్షన్‌లు
# Button: the app picks the number of connections.
limits-connections-auto = ఆటోమేటిక్
limits-connections-auto-tip = Rustiumను ఎంచుకోనివ్వు
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] ఈ డౌన్‌లోడ్‌కు { $count } కనెక్షన్
       *[other] ఈ డౌన్‌లోడ్‌కు { $count } కనెక్షన్‌లు
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] ఫైల్ ఒకేసారి ఎన్ని భాగాలుగా వస్తుందో. ఆటోమేటిక్ ప్రతి నెట్‌వర్క్‌లో { $count } వాడుతుంది.
       *[other] ఫైల్ ఒకేసారి ఎన్ని భాగాలుగా వస్తుందో. ఆటోమేటిక్ ప్రతి నెట్‌వర్క్‌లో { $count } వాడుతుంది.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = పరిమితి లేదు
limits-no-limit-tip = రెండు పరిమితులనూ క్లియర్ చేసి, వర్తింపజేయి నొక్కండి
# Buttons; each is also its own tooltip.
limits-cancel = రద్దు చేయి
limits-apply = వర్తింపజేయి

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = మీ టీవీలో Rustium
tv-open-address = ఈ చిరునామాను మీ టీవీ, ఫోన్ లేదా ల్యాప్‌టాప్‌లోని బ్రౌజర్‌లో తెరవండి. అవి ఈ కంప్యూటర్ ఉన్న అదే Wi-Fiలో ఉండాలి.
tv-files-shared =
    { $count ->
        [one] { $count } ఫైల్ అందుబాటులో ఉంది.
       *[other] { $count } ఫైల్‌లు అందుబాటులో ఉన్నాయి.
    }
tv-stop-sharing = స్ట్రీమింగ్ ఆపు
tv-stop-sharing-tip = మీ Wi-Fiలో స్ట్రీమింగ్ ఆపు
tv-choose-files = ఫైల్‌లను ఎంచుకో
tv-choose-files-tip = ఏవి స్ట్రీమ్ చేయాలో ఎంచుకోండి
# Button; also its own tooltip.
tv-done = పూర్తయింది

## Watch on your TV or phone: the address of one shared file.

home-title = మీ టీవీలో లేదా ఫోన్‌లో చూడండి
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = { $title } స్లైడ్‌షోగా చూడటానికి, మీ ఫోన్‌తో స్కాన్ చేయండి, లేదా అదే Wi-Fiలోని ఏ బ్రౌజర్‌లోనైనా ఈ చిరునామాను తెరవండి.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = “{ $title }” ప్లే చేయడానికి, మీ ఫోన్‌తో స్కాన్ చేయండి, లేదా అదే Wi-Fiలోని ఏ బ్రౌజర్‌లోనైనా ఈ చిరునామాను తెరవండి.
# { $title } is what plays, such as "4 files".
home-scan-in-order = { $title } ఎంచుకున్న క్రమంలో ప్లే చేయడానికి, మీ ఫోన్‌తో స్కాన్ చేయండి, లేదా అదే Wi-Fiలోని ఏ బ్రౌజర్‌లోనైనా ఈ చిరునామాను తెరవండి.
home-tvs = మీ నెట్‌వర్క్‌లోని టీవీలు
home-play-on-tv = టీవీలో ప్లే చేయి
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = { $name }లో ప్లే చేయి
home-play-started = ఇది కొద్ది క్షణాల్లో టీవీలో మొదలవుతుంది.
home-play-failed = టీవీ దాన్ని అంగీకరించలేదు

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = ఇంకా ఏదీ ఎంచుకోలేదు
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } ఫైల్ ఎంచుకోబడింది, ఈ క్రమంలో ప్లే అవుతుంది
       *[other] { $count } ఫైళ్లు ఎంచుకోబడ్డాయి, ఈ క్రమంలో ప్లే అవుతాయి
    }
stream-selected-video = 1 వీడియో ఎంచుకోబడింది
stream-selected-song = 1 పాట ఎంచుకోబడింది
stream-selected-file = 1 ఫైల్ ఎంచుకోబడింది
stream-selected-photos =
    { $count ->
        [one] { $count } ఫోటో ఎంచుకోబడింది
       *[other] { $count } ఫోటోలు ఎంచుకోబడ్డాయి
    }
# The Stream button, with what it will stream.
stream-start = స్ట్రీమ్ చేయి
stream-start-video = వీడియోను స్ట్రీమ్ చేయి
stream-start-song = పాటను స్ట్రీమ్ చేయి
stream-start-file = ఫైల్‌ను స్ట్రీమ్ చేయి
stream-start-photos =
    { $count ->
        [one] { $count } ఫోటోను స్ట్రీమ్ చేయి
       *[other] { $count } ఫోటోలను స్ట్రీమ్ చేయి
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] { $count } ఫైల్‌ను స్ట్రీమ్ చేయి
       *[other] { $count } ఫైళ్లను స్ట్రీమ్ చేయి
    }
stream-start-tip = స్ట్రీమింగ్ ప్రారంభించు
stream-cancel = రద్దు చేయి
stream-cancel-tip = స్ట్రీమ్ మోడ్ నుండి బయటకు వెళ్లు
# Notification titles.
stream-share-failed = స్ట్రీమింగ్ ప్రారంభించడం సాధ్యపడలేదు
# { $name } is a file name.
stream-share-file-failed = { $name }: స్ట్రీమ్ చేయడం సాధ్యపడలేదు
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } ఫోటో
       *[other] { $count } ఫోటోలు
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } ఫైల్
       *[other] { $count } ఫైళ్లు
    }

## The Add dialog's video part.

video-look-for = ఈ పేజీలో వీడియో కోసం వెతుకు
video-look-for-tip = ఈ పేజీలో డౌన్‌లోడ్ చేయగల వీడియో ఉందేమో yt-dlpను అడుగు
video-looking = వీడియో కోసం వెతుకుతోంది
video-try-again = మళ్లీ ప్రయత్నించు
video-try-again-tip = లింక్‌ను మళ్లీ పరిశీలించు
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } వీడియో
       *[other] { $count } వీడియోలు
    }
video-live = లైవ్ స్ట్రీమ్‌లను ఇంకా డౌన్‌లోడ్ చేయలేరు.
video-needs-sign-in = ఈ వీడియో కోసం { $site } లో సైన్ ఇన్ అయి ఉండాలి. కింద సైన్ ఇన్‌లో మీరు దాన్ని వాడే బ్రౌజర్‌ను ఎంచుకుని మళ్లీ ప్రయత్నించండి.
video-setup-needed = వీడియో డౌన్‌లోడ్‌లకు కొన్ని ఉచిత సహాయక ప్రోగ్రామ్‌లు (yt-dlp మరియు దాని సాధనాలు) ఒకసారి డౌన్‌లోడ్ కావాలి: { $size }. వాడే ముందు ప్రతి ఫైల్ తనిఖీ అవుతుంది.
video-setup-get = వీడియో సాధనాలు పొందు
video-setup-tip = ఇప్పుడే డౌన్‌లోడ్ చేసి, ప్రతి ఫైల్‌ను ప్రచురించిన చెక్‌సమ్‌తో సరిపోల్చుతుంది
video-setup-running = వీడియో సాధనాలను పొందుతోంది
video-setup-progress = { $total } లో { $done }
video-setup-starting = ప్రారంభమవుతోంది
video-setup-failed = వీడియో సాధనాలను సిద్ధం చేయలేకపోయింది: { $reason }
video-setup-first = ముందుగా వీడియో సాధనాలు పొంది, తర్వాత వీడియోను జోడించండి.
video-setup-first-title = ముందుగా ఒక అడుగు
# Labels in front of each row of choices.
video-quality = క్వాలిటీ
video-sound-only = ఆడియో మాత్రమే
video-subtitles = సబ్‌టైటిల్‌లు
video-sign-in = సైన్ ఇన్
# The first quality button; the others are "1080p" and the like.
video-quality-best = ఉత్తమం
video-quality-best-tip = అందుబాటులో ఉన్న అత్యుత్తమ చిత్రం, శబ్దం
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] గరిష్ఠంగా { $count } లైన్ చిత్రం
       *[other] గరిష్ఠంగా { $count } లైన్‌ల చిత్రం
    }
video-quality-unreachable-tip = ఈ వీడియో అంత స్పష్టంగా లేదు
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = ffmpeg అవసరం, అది లేదు; శబ్దం సైట్‌లో ఉన్నట్లే ఉంచబడుతుంది
video-mp3-tip = ఆడియో మాత్రమే, mp3 ఫైల్‌గా
video-m4a-tip = ఆడియో మాత్రమే, m4a ఫైల్‌గా (క్వాలిటీ తగ్గదు)
# Subtitle choice: none.
video-subtitles-off = ఆఫ్
video-subtitles-off-tip = సబ్‌టైటిల్‌లు వద్దు
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = సైట్ స్పీచ్ రికగ్నిషన్ ద్వారా తయారైనవి
video-subtitles-file-tip = వీడియో ఫైల్‌లోనే చేర్చబడతాయి
# The subtitle choice for a playlist.
video-subtitles-english = ఇంగ్లీష్, ఉన్నప్పుడు
# Sign-in choice: no browser.
video-sign-in-off = ఆఫ్
video-sign-in-tip = సైన్ ఇన్ అవసరమైన వీడియోల కోసం. ఆ బ్రౌజర్ సైన్ ఇన్‌ను వాడుతుంది, అది ఈ కంప్యూటర్‌లో మాత్రమే చదవబడుతుంది. మీరు బ్రౌజర్‌ను ఎంచుకుంటేనే ఆన్ అవుతుంది.
# The playlist checklist.
video-select-all = అన్నీ ఎంచుకో
video-select-all-tip = జాబితాలోని అన్ని వీడియోలను టిక్ చేయి లేదా తీసివేయి
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $total }లో { $count } ఎంచుకోబడింది
       *[other] { $total }లో { $count } ఎంచుకోబడ్డాయి
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (డౌన్‌లోడ్ చేయలేరు)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = ఒక నెట్‌వర్క్
video-one-network-tip = వీడియో సైట్‌లు ప్రతి లింక్‌ను ఒక ఇంటర్నెట్ చిరునామాకే సైన్ చేస్తాయి, కాబట్టి వీడియో అన్ని నెట్‌వర్క్‌ల ద్వారా కాకుండా ఒక నెట్‌వర్క్ ద్వారా డౌన్‌లోడ్ అవుతుంది.
video-no-ffmpeg = ffmpeg లేదు: ఒకే ఫైల్ ఫార్మాట్‌లు మాత్రమే
video-ytdlp-checking = కొత్త yt-dlp కోసం తనిఖీ చేస్తోంది
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp { $version }కు అప్‌డేట్ అయింది
video-ytdlp-up-to-date = yt-dlp { $version }, తాజాగా ఉంది
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = అప్‌డేట్ విఫలమైంది: { $error }
video-check-update = అప్‌డేట్ కోసం తనిఖీ చేయి
video-update-tip = కొత్త yt-dlp కోసం ఇప్పుడే చూడు. సైట్‌లు తరచూ మారుతుంటాయి, కాబట్టి ఇది రోజుకు ఒకసారి కూడా తనిఖీ చేస్తుంది.
# Notifications: each title, then its text.
video-still-looking-title = ఇంకా వెతుకుతోంది
video-still-looking = వీడియో కోసం వెతుకుతోంది, ఒక్క క్షణం ఆగండి.
video-cannot-download-title = ఆ వీడియోను డౌన్‌లోడ్ చేయడం సాధ్యం కాదు
video-nothing-chosen-title = ఏదీ ఎంచుకోలేదు
video-nothing-chosen = కనీసం ఒక వీడియోను టిక్ చేయండి.
video-add-failed-title = వీడియోను జోడించడం సాధ్యపడలేదు
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } వీడియో లింక్ వదిలివేయబడింది
       *[other] { $count } వీడియో లింక్‌లు వదిలివేయబడ్డాయి
    }
video-links-left-out = వీడియో లింక్‌లు ఒక్కొక్కటిగా తెరుచుకుంటాయి, కాబట్టి ప్రతి దాని క్వాలిటీని మీరు ఎంచుకోవచ్చు.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = బ్రౌజర్‌లు
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = బ్రౌజర్ ఎక్స్‌టెన్షన్ డౌన్‌లోడ్‌లను, వీడియోలను Rustium Downloaderకు అందిస్తుంది. ఏదైనా బ్రౌజర్ పక్కన “సరిచేయాలి” అని కనిపిస్తే, సరిచేయి నొక్కండి.
integrations-no-browser = సపోర్ట్ ఉన్న బ్రౌజర్ ఏదీ కనుగొనబడలేదు. Rustium Chrome, Edge, Brave, Opera, Vivaldi, Firefoxతో పని చేస్తుంది.
integrations-get-extension = ఎక్స్‌టెన్షన్ పొందు
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = { $browser } కోసం ఎక్స్‌టెన్షన్ ఉన్న పేజీని తెరువు
integrations-repair = సరిచేయి
integrations-repair-tip = { $browser }ను మళ్లీ సెటప్ చేసి, కనెక్షన్‌ను పరీక్షించు
integrations-repaired-title = సరిచేయబడింది
integrations-repaired = { $browser } ఇప్పుడు Rustium Downloaderను చేరుకోగలదు.
integrations-not-connected = { $browser } ఇంకా కనెక్ట్ కాలేదు
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader తనను తాను కనుగొనలేకపోతోంది
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder Quick Action
integrations-shell-explorer = ఎక్స్‌ప్లోరర్ కుడి-క్లిక్ ఎంట్రీ
integrations-shell-finder-repair-tip = Finder Quick Actionను మళ్లీ జోడించు
integrations-shell-explorer-repair-tip = ఎక్స్‌ప్లోరర్ కుడి-క్లిక్ ఎంట్రీని మళ్లీ జోడించు
integrations-shell-ready = సిద్ధంగా ఉంది
integrations-shell-not-added = జోడించలేదు
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = వీడియో లేదా పాటపై కుడి-క్లిక్ చేసి “{ $label }” ఎంచుకోండి.
integrations-shell-added-title = జోడించబడింది
integrations-shell-added = స్ట్రీమ్ చేయడానికి వీడియో లేదా పాటపై కుడి-క్లిక్ చేయండి.
# { $error } is the reason, from the system.
integrations-shell-failed = ఎంట్రీలను జోడించడం సాధ్యపడలేదు ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = స్ట్రీమ్ చేయడానికి ఏమీ లేదు
integrations-file-gone = ఆ ఫైల్ ఇప్పుడు అక్కడ లేదు.
integrations-share-failed = స్ట్రీమింగ్ ప్రారంభించడం సాధ్యపడలేదు
# { $name } is a file name.
integrations-share-file-failed = { $name }: స్ట్రీమ్ చేయడం సాధ్యపడలేదు

## Updates: the button in the status bar.

update-restart = అప్‌డేట్ కోసం రీస్టార్ట్ చేయి
# { $version } is a version such as "0.5.0".
update-ready-tip = వెర్షన్ { $version } సిద్ధంగా ఉంది: ఇన్‌స్టాల్ చేయడానికి రీస్టార్ట్ చేయండి
update-available = వెర్షన్ { $version } వచ్చింది
update-available-tip = రిలీజ్ పేజీని తెరువు

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = మీ వేగాన్ని షేర్ చేయండి
# The two shapes of the picture, as on social apps.
picture-story = స్టోరీ
picture-square = చతురస్రం
# Shown in place of the picture while it is drawn.
picture-making = చిత్రాన్ని తయారు చేస్తోంది
picture-note = మీ చిత్రాలు ఫోల్డర్‌లో సేవ్ అయి, కాపీ కూడా అవుతుంది, పోస్ట్‌లో అతికించడానికి సిద్ధంగా.
# Button.
picture-save = సేవ్ చేసి కాపీ చేయి
# Button.
picture-cancel = రద్దు చేయి
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = ఫోన్ (మొబైల్ డేటా)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = స్పీడ్ టెస్ట్
# Above the big figure when every network was measured together.
card-all-networks = అన్ని నెట్‌వర్క్‌లు కలిపి
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = ఈథర్‌నెట్
card-net-phone = మొబైల్ డేటా
card-net-other = నెట్‌వర్క్
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = అన్నీ కలిపి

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
ask-placeholder = ఇంగ్లీష్‌లో కమాండ్ టైప్ చేయండి, ఉదా. { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = మాట్లాడటానికి నొక్కండి  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = వింటోంది
# Shown beside the orb while spoken words are turned into text.
ask-thinking = ఆలోచిస్తోంది

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = అన్నీ పాజ్ చేయి
ask-cmd-resume-all = అన్నీ కొనసాగించు
ask-cmd-pause = { $name } పాజ్ చేయి
ask-cmd-resume = { $name } కొనసాగించు
ask-cmd-cancel = { $name } రద్దు చేయి
ask-cmd-finish-one = { $name } ఎప్పుడు పూర్తవుతుంది
ask-cmd-finish-all = అన్నీ ఎప్పుడు పూర్తవుతాయి
ask-cmd-left = ఇంకా ఎంత మిగిలి ఉంది
ask-cmd-download-copied = నేను కాపీ చేసినదాన్ని డౌన్‌లోడ్ చేయి
ask-cmd-stream = { $name } టీవీకి స్ట్రీమ్ చేయి
ask-cmd-pick-stream = టీవీలో లేదా ఫోన్‌లో ఏం చూడాలో ఎంచుకో
ask-cmd-show-in-folder = { $name } ఫోల్డర్‌లో చూపు
ask-cmd-open-folder = డౌన్‌లోడ్‌ల ఫోల్డర్‌ను తెరువు
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = వేగాన్ని { $speed }కు పరిమితం చేయి
ask-cmd-no-limit = వేగ పరిమితిని తీసివేయి
ask-cmd-only-wifi = Wi-Fi మాత్రమే వాడు
ask-cmd-every-network = అన్ని నెట్‌వర్క్‌లను వాడు
ask-cmd-help = నేను ఏం చెప్పవచ్చు
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = ఆ డౌన్‌లోడ్
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = ఏ కమాండ్‌తోనూ సరిపోలలేదు
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = ఏ కమాండ్‌తోనూ సరిపోలలేదు. "{ $first }" లేదా "{ $second }" ప్రయత్నించండి

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = "{ $words }" అనే డౌన్‌లోడ్ జాబితాలో లేదు
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = వేగం కూడా చెప్పండి, ఉదా. "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = దేన్ని రద్దు చేయాలో చెప్పండి, ఉదా. "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = ఏం చేయాలో అర్థం కాలేదు. "{ $first }" లేదా "{ $second }" ప్రయత్నించండి

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = ఆ డౌన్‌లోడ్ ఇప్పుడు జాబితాలో లేదు
ask-nothing-downloading = ఏదీ డౌన్‌లోడ్ కావడం లేదు
ask-paused-count =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ పాజ్ చేయబడింది
       *[other] { $count } డౌన్‌లోడ్‌లు పాజ్ చేయబడ్డాయి
    }
ask-nothing-paused = ఏదీ పాజ్ అయి లేదు
ask-resumed-count =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ కొనసాగించబడింది
       *[other] { $count } డౌన్‌లోడ్‌లు కొనసాగించబడ్డాయి
    }
ask-already-done = { $name } ఇప్పటికే పూర్తయింది
ask-already-paused = { $name } ఇప్పటికే పాజ్ అయింది
ask-already-downloading = { $name } ఇప్పటికే డౌన్‌లోడ్ అవుతోంది
ask-paused-one = { $name } పాజ్ చేయబడింది
ask-resumed-one = { $name } కొనసాగించబడింది
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } ఇప్పటికే పూర్తయింది. దాని మెనూ నుండి తీసివేయవచ్చు
ask-cancelled = { $name } రద్దు చేయబడింది
ask-finish-done = { $name } పూర్తయింది
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } పూర్తి కావడానికి సుమారు { $time }
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } పాజ్ అయింది, ఇంకా { $size } మిగిలి ఉంది
ask-finish-paused = { $name } పాజ్ అయింది
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } ఆగిపోయింది: { $reason }
ask-finish-queued = { $name } తన వంతు కోసం వేచి ఉంది
ask-finish-starting = { $name } ప్రారంభమవుతోంది, ఇంకా సమయం తెలియదు
# { $time } is a time from "About a time" below.
ask-all-finish-in = అన్నీ పూర్తి కావడానికి సుమారు { $time }
ask-all-no-time =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ జరుగుతోంది, ఇంకా సమయం తెలియదు
       *[other] { $count } డౌన్‌లోడ్‌లు జరుగుతున్నాయి, ఇంకా సమయం తెలియదు
    }
ask-nothing-left = ఏమీ మిగల్లేదు. అన్నీ పూర్తయ్యాయి
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ మిగిలి ఉంది
       *[other] { $count } డౌన్‌లోడ్‌లు మిగిలి ఉన్నాయి
    }
ask-left-size =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ మిగిలి ఉంది, ఇంకా { $size }
       *[other] { $count } డౌన్‌లోడ్‌లు మిగిలి ఉన్నాయి, ఇంకా { $size }
    }
ask-left-time =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ మిగిలి ఉంది, సుమారు { $time }
       *[other] { $count } డౌన్‌లోడ్‌లు మిగిలి ఉన్నాయి, సుమారు { $time }
    }
ask-left-size-time =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ మిగిలి ఉంది, ఇంకా { $size }, సుమారు { $time }
       *[other] { $count } డౌన్‌లోడ్‌లు మిగిలి ఉన్నాయి, ఇంకా { $size }, సుమారు { $time }
    }
ask-no-link = క్లిప్‌బోర్డ్‌లో డౌన్‌లోడ్ లింక్ లేదు
ask-bad-link = ఆ లింక్‌ను డౌన్‌లోడ్ చేయడం సాధ్యం కాదు
ask-started-count =
    { $count ->
        [one] { $count } డౌన్‌లోడ్ ప్రారంభమైంది
       *[other] { $count } డౌన్‌లోడ్‌లు ప్రారంభమయ్యాయి
    }
ask-still-downloading = { $name } ఇంకా డౌన్‌లోడ్ అవుతోంది
ask-cant-play = { $name } టీవీలో ప్లే కాదు
ask-streaming = { $name } స్ట్రీమ్ అవుతోంది
ask-nothing-to-watch = చూడటానికి ఇంకా ఏదీ పూర్తి కాలేదు
ask-pick-watch = ఏం చూడాలో ఎంచుకోండి
# The download's file was shown in its folder.
ask-showing = { $name } చూపిస్తోంది
ask-opened-folder = డౌన్‌లోడ్‌ల ఫోల్డర్ తెరవబడింది
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = వేగ పరిమితి { $speed }
ask-limit-off = వేగ పరిమితి లేదు
ask-no-wifi = ఈ కంప్యూటర్‌లో Wi-Fi నెట్‌వర్క్ లేదు
ask-only-wifi-done = Wi-Fi మాత్రమే వాడుతోంది
# Every network was turned on, and the computer has only one.
ask-one-network = మీ ఒక్క నెట్‌వర్క్‌ను వాడుతోంది
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] మొత్తం { $count } నెట్‌వర్క్‌లను వాడుతోంది
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = "{ $first }", "{ $second }" లేదా "{ $third }" ప్రయత్నించండి

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = ఒక నిమిషం
ask-about-minutes =
    { $count ->
        [one] { $count } నిమిషం
       *[other] { $count } నిమిషాలు
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = అది వినిపించలేదు. గోళాన్ని నొక్కి మాట్లాడండి
# Words were heard but no command in them.
ask-heard-no-command = కమాండ్ ఏదీ వినిపించలేదు
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = { $name } రద్దు చేయడానికి { $key } నొక్కండి
ask-mic-off = సిస్టమ్ సెట్టింగ్‌లలో Rustiumకు మైక్రోఫోన్ యాక్సెస్ ఆఫ్‌లో ఉంది
ask-no-mic = మైక్రోఫోన్ కనుగొనబడలేదు
# { $error } is the reason, from the system, in English.
ask-hear-failed = వినడం సాధ్యపడలేదు: { $error }
ask-voice-busy = వాయిస్ మోడల్ బిజీగా ఉంది
ask-voice-load-failed = వాయిస్ మోడల్‌ను లోడ్ చేయడం సాధ్యపడలేదు

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Rustiumతో మాట్లాడండి
ask-offer-text = వాయిస్ ఈ కంప్యూటర్‌లోనే పని చేస్తుంది. Rustium ఒక చిన్న ఇంగ్లీష్ స్పీచ్ మోడల్‌ను ({ $size }, Moonshine Tiny, MIT లైసెన్స్) GitHubలోని sherpa-onnx ప్రాజెక్ట్ నుండి ఒకసారి తెచ్చి, తనిఖీ చేసి, తన సొంత ఫోల్డర్‌లో ఉంచుతుంది. మీరు చెప్పేది ఎప్పుడూ సేవ్ కాదు, ఎక్కడికీ పంపబడదు.
# Button. Two spaces before the size.
ask-offer-turn-on = వాయిస్ ఆన్ చేయి  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = మళ్లీ ప్రయత్నించు  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = వాయిస్ మోడల్‌ను ఒకసారి డౌన్‌లోడ్ చేయి
# Button that closes the card.
ask-offer-not-now = ఇప్పుడు కాదు
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = కమాండ్‌లను టైప్ చేస్తూ ఉండండి  { $key } బార్‌ను మూసివేస్తుంది
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = వాయిస్ ఆన్ చేయి  { $size }, ఈ కంప్యూటర్‌లోనే ఉంటుంది
# Tooltip on that link.
ask-voice-on-tip = ఆఫ్‌లైన్‌లో మీ కమాండ్‌లను చెప్పండి
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = మాట్లాడటానికి గోళాన్ని లేదా { $keys } నొక్కండి
ask-voice-stop = మాట్లాడటం అయ్యాక గోళాన్ని మళ్లీ నొక్కండి
# Link at the foot of the bar.
ask-voice-off = వాయిస్ ఆఫ్ చేయి
# Tooltip on that link.
ask-voice-off-tip = వాయిస్ మోడల్‌ను తొలగించు
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = వాయిస్ మోడల్‌ను తెస్తోంది  { $percent }%
ask-voice-checking = వాయిస్ మోడల్‌ను తనిఖీ చేస్తోంది
# Beside the orb once the voice model is in place.
ask-voice-ready = వాయిస్ సిద్ధంగా ఉంది. గోళాన్ని నొక్కి మాట్లాడండి
# After Turn voice off.
ask-voice-removed = వాయిస్ ఆఫ్ అయింది. మోడల్ తొలగించబడింది

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } ఎంచుకో
# { $key } is the Enter key's name.
ask-keys-run = { $key } రన్ చేయి
# { $key } is the Esc key's name.
ask-keys-close = { $key } మూసివేయి
ask-keys-cancel = { $key } రద్దు చేయి

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = డేటా ఫోల్డర్ లేదు
ask-model-folder-failed = వాయిస్ ఫోల్డర్‌ను సృష్టించడం సాధ్యపడలేదు: { $error }
ask-model-start-failed = డౌన్‌లోడ్ ప్రారంభించడం సాధ్యపడలేదు: { $error }
ask-model-unreachable = GitHubను చేరుకోవడం సాధ్యపడలేదు: { $error }
ask-model-save-failed = వాయిస్ మోడల్‌ను సేవ్ చేయడం సాధ్యపడలేదు: { $error }
ask-model-stopped = డౌన్‌లోడ్ ఆగిపోయింది: { $error }
ask-model-too-big = వాయిస్ మోడల్ ఉండాల్సిన దాని కంటే ఫైల్ పెద్దగా ఉంది
ask-model-bad-fingerprint = ఫైల్ వాయిస్ మోడల్ ఫింగర్‌ప్రింట్‌తో సరిపోలలేదు, కాబట్టి అది తొలగించబడింది
ask-model-unpack-failed = వాయిస్ మోడల్‌ను అన్‌ప్యాక్ చేయడం సాధ్యపడలేదు: { $error }
ask-model-open-failed = వాయిస్ మోడల్‌ను తెరవడం సాధ్యపడలేదు: { $error }
ask-model-read-failed = వాయిస్ మోడల్‌ను చదవడం సాధ్యపడలేదు: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = వాయిస్ మోడల్‌లోని { $file } పరిమాణం సరిగ్గా లేదు
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = వాయిస్ మోడల్‌లోని { $file } దాని ఫింగర్‌ప్రింట్‌తో సరిపోలలేదు
ask-model-missing-file = వాయిస్ మోడల్‌లో ఒక ఫైల్ లేదు
ask-model-place-failed = వాయిస్ మోడల్‌ను దాని స్థానంలో ఉంచడం సాధ్యపడలేదు: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = కనెక్ట్ అయింది
handoff-state-add = ఎక్స్‌టెన్షన్ జోడించండి
handoff-state-repair = సరిచేయాలి
handoff-detail-cant-reach = { $browser } Rustium Downloaderను చేరుకోలేకపోతోంది: { $why }.
handoff-detail-version = ఎక్స్‌టెన్షన్ { $version }, చివరి సంప్రదింపు: { $ago }.
handoff-detail-heard = చివరి సంప్రదింపు: { $ago }.
handoff-detail-still-added = చివరి సంప్రదింపు: { $ago }. ఎక్స్‌టెన్షన్ ఇంకా { $browser }లో ఉందా?
handoff-detail-ready = Rustium Downloader { $browser } కోసం సిద్ధంగా ఉంది. పూర్తి చేయడానికి ఎక్స్‌టెన్షన్ జోడించండి.
handoff-ago-now = ఇప్పుడే
handoff-ago-minutes =
    { $count ->
        [one] { $count } నిమిషం క్రితం
       *[other] { $count } నిమిషాల క్రితం
    }
handoff-ago-hours =
    { $count ->
        [one] { $count } గంట క్రితం
       *[other] { $count } గంటల క్రితం
    }
handoff-ago-days =
    { $count ->
        [one] { $count } రోజు క్రితం
       *[other] { $count } రోజుల క్రితం
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = మీ ఫోన్
phone-menu-line = మీ ఫోన్ నుండి ఈ కంప్యూటర్‌కు లింక్‌లు పంపి, అవి డౌన్‌లోడ్ అవ్వడాన్ని గమనించండి.
phone-none = ఇంకా ఏ ఫోన్‌నూ జత చేయలేదు.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = ఫోన్‌ను జత చేయి
phone-pair-another = మరో ఫోన్‌ను జత చేయి
phone-pair-tip = మీ ఫోన్‌తో స్కాన్ చేయడానికి కోడ్‌ను చూపించు
phone-remove = తీసివేయి
phone-remove-tip = ఈ ఫోన్‌ను తీసివేయి. లింక్‌లు పంపడానికి దీన్ని మళ్లీ జత చేయాలి.
phone-where = ఫోన్‌లో: Rustium Downloader, సెట్టింగ్‌లు, మీ కంప్యూటర్.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = చివరి ఉపయోగం: ఇప్పుడే
phone-used-minutes =
    { $count ->
        [one] చివరి ఉపయోగం: { $count } నిమిషం క్రితం
       *[other] చివరి ఉపయోగం: { $count } నిమిషాల క్రితం
    }
phone-used-hours =
    { $count ->
        [one] చివరి ఉపయోగం: { $count } గంట క్రితం
       *[other] చివరి ఉపయోగం: { $count } గంటల క్రితం
    }
phone-used-days =
    { $count ->
        [one] చివరి ఉపయోగం: నిన్న
       *[other] చివరి ఉపయోగం: { $count } రోజుల క్రితం
    }
# The pairing screen.
phone-pair-title = మీ ఫోన్‌ను జత చేయండి
phone-pair-scan = మీ ఫోన్‌లో Rustium Downloaderను తెరిచి, సెట్టింగ్‌లు, మీ కంప్యూటర్‌కు వెళ్లి, ఈ కోడ్‌ను స్కాన్ చేయండి. ఫోన్ కెమెరా కూడా పనిచేస్తుంది.
phone-pair-once = ఈ కోడ్ ఒక్కసారి మాత్రమే, 10 నిమిషాల పాటు పనిచేస్తుంది. మీ ఫోన్, ఈ కంప్యూటర్ ఒకే Wi-Fiలో ఉండాలి.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = ఈ ఫోన్‌ను గుర్తుంచుకో
phone-remember-line = లేకపోతే Rustium Downloader మూసినప్పుడు ఈ కంప్యూటర్ ఫోన్‌ను మర్చిపోతుంది.
# Under a phone paired without that tick.
phone-session = Rustium Downloader మూసినప్పుడు మర్చిపోతుంది
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = మీరు నమ్మే ఇంటి నెట్‌వర్క్ కోసం: మీ సొంత Wi-Fiలో ఈ కనెక్షన్ ఎన్‌క్రిప్ట్ కాదు.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = { $phone }తో జత అయింది
phone-paired-line = దాని నుండి మీరు పంపే లింక్‌లు ఇక్కడ డౌన్‌లోడ్ అవ్వడం మొదలవుతాయి.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = { $phone } నుండి
phone-no-network = ఈ కంప్యూటర్ ఇంటి నెట్‌వర్క్‌లో లేదు. దీన్ని మీ ఫోన్ ఉన్న అదే Wi-Fiకి కనెక్ట్ చేయండి.
# { $error } is the computer's own reason, in English.
phone-link-failed = ఫోన్‌ల కోసం కనెక్షన్‌ను ప్రారంభించడం సాధ్యపడలేదు: { $error }
phone-no-data-folder = Rustium Downloader దాని డేటా ఫోల్డర్‌ను కనుగొనలేకపోతోంది.
