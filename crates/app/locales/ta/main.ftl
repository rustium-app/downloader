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
time-seconds = { $s } வி.
time-minutes = { $m } நிமி.
time-minutes-seconds = { $m } நிமி. { $s } வி.
time-hours = { $h } ம.நே.
time-hours-minutes = { $h } ம.நே. { $m } நிமி.
# "12.4 MB of 340 MB"
format-progress = { $total } இல் { $done }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = ஞாயி.
weekday-mon = திங்.
weekday-tue = செவ்.
weekday-wed = புத.
weekday-thu = வியா.
weekday-fri = வெள்.
weekday-sat = சனி
month-1 = ஜன.
month-2 = பிப்.
month-3 = மார்.
month-4 = ஏப்.
month-5 = மே
month-6 = ஜூன்
month-7 = ஜூலை
month-8 = ஆக.
month-9 = செப்.
month-10 = அக்.
month-11 = நவ.
month-12 = டிச.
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
key-left = இடது
key-right = வலது
key-space = ஸ்பேஸ்

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = கணினியின் மொழி ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = வேக வரம்புகள்
status-speed-limits-tip = மொத்தப் பதிவிறக்க, பதிவேற்ற வேகத்திற்கு வரம்பு அமை
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = வரம்பு ↓ { $down }
status-limit-up = வரம்பு ↑ { $up }
status-limit-both = வரம்பு ↓ { $down }  ↑ { $up }
status-no-network = இணைய இணைப்பு எதுவும் இல்லை

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = லிங்கைச் சேர்
shortcut-paste-link = லிங்கை ஒட்டு
shortcut-open-torrent = .torrent கோப்பைத் திற
shortcut-pause-all = அனைத்தையும் இடைநிறுத்து
shortcut-resume-all = அனைத்தையும் தொடர்
shortcut-speed-limits = வேக வரம்புகள்
shortcut-stream-mode = டிவி அல்லது ஃபோனில் பார்
# Opens the command bar where you type or say what you want.
shortcut-ask = கேளுங்கள்
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = இடைநிறுத்து அல்லது தொடர்
shortcut-open = திற
shortcut-reveal = கோப்புறையில் காட்டு
shortcut-remove = பட்டியலிலிருந்து அகற்று
shortcut-stream = டிவி அல்லது ஃபோனுக்கு ஸ்ட்ரீம் செய்
# Tabs of the details panel.
shortcut-tab-overview = விவரங்கள்: மேலோட்டம்
shortcut-tab-flow = விவரங்கள்: ஓட்டம்
shortcut-tab-files = விவரங்கள்: கோப்புகள்
shortcut-tab-trackers = விவரங்கள்: டிராக்கர்கள்
shortcut-dashboard = டாஷ்போர்டு
shortcut-speed-test = வேகச் சோதனை
shortcut-all = எல்லாப் பதிவிறக்கங்களும்
shortcut-active = செயலில்
shortcut-completed = முடிந்தவை
shortcut-videos = வீடியோக்கள்
shortcut-music = இசை
shortcut-documents = ஆவணங்கள்
shortcut-archives = காப்பகங்கள்
shortcut-programs = நிரல்கள்
shortcut-images = படங்கள்
shortcut-search = தேடு
# The time range of the dashboard's charts.
shortcut-range-24h = டாஷ்போர்டு: கடந்த 24 மணிநேரம்
shortcut-range-7d = டாஷ்போர்டு: கடந்த 7 நாட்கள்
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = நெட்வொர்க் 1: ஆன் / ஆஃப்
shortcut-network-2 = நெட்வொர்க் 2: ஆன் / ஆஃப்
shortcut-network-3 = நெட்வொர்க் 3: ஆன் / ஆஃப்
shortcut-network-4 = நெட்வொர்க் 4: ஆன் / ஆஃப்
shortcut-network-5 = நெட்வொர்க் 5: ஆன் / ஆஃப்
# The Esc key.
shortcut-back = விவரங்களை மூடு, ஸ்ட்ரீம் பயன்முறை அல்லது அறிமுகச் சுற்றிலிருந்து வெளியேறு
# Switches between the light and the dark look.
shortcut-theme = வெளிர் / இருண்ட தோற்றம்
shortcut-settings = அமைப்புகள்
shortcut-shortcuts = விசைப்பலகைக் குறுக்குவழிகள்
shortcut-tour = அறிமுகச் சுற்றைத் தொடங்கு
shortcut-close-settings = அமைப்புகளை மூடு
shortcut-mac-hide = Rustium Downloader-ஐ மறை (Mac)
shortcut-mac-quit = Rustium Downloader-இலிருந்து வெளியேறு (Mac)
shortcut-win-minimise = சாளரத்தைச் சிறிதாக்கு
shortcut-win-maximise = சாளரத்தைப் பெரிதாக்கு
shortcut-win-close = சாளரத்தை மூடு
shortcut-confirm = உரையாடல் பெட்டியில் உறுதிசெய்
shortcut-cancel = உரையாடல் பெட்டியை ரத்துசெய்
shortcut-tour-next = அறிமுகச் சுற்று: அடுத்து
shortcut-tour-back = அறிமுகச் சுற்று: பின்செல்
shortcut-start-stream = ஸ்ட்ரீம் பயன்முறை: ஸ்ட்ரீமிங்கைத் தொடங்கு

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = பதிவிறக்கங்கள்
# Shortcuts that act on one download.
shortcut-group-selected = சுட்டியின் கீழ் உள்ள அல்லது நீங்கள் தேர்ந்தெடுத்த பதிவிறக்கம்
shortcut-group-view = வழிசெலுத்தல்
shortcut-group-window = சாளரமும் ஆப்ஸும்
shortcut-group-dialogs = உரையாடல் பெட்டிகள், அறிமுகச் சுற்று, ஸ்ட்ரீம் பயன்முறை

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = விசைப்பலகைக் குறுக்குவழிகள்
# Placeholder in the sheet's search field.
sheet-search-placeholder = குறுக்குவழிகளைத் தேடுங்கள்
# Shown when the search finds nothing.
sheet-no-match = பொருந்தும் குறுக்குவழி எதுவும் இல்லை
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = எல்லா விசைகளும் ஒரே இடத்தில். ஒரு பட்டனின் விசையைக் காண, அதன் மேல் சுட்டியை வையுங்கள்
# The same line on a Mac.
sheet-page-note-mac = எல்லா விசைகளும் ஒரே இடத்தில். ⌘ என்பது Command விசை
# Button that opens the sheet over the main window.
sheet-page-open = பட்டியலைத் திற
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = இந்தப் பட்டியலை முதன்மைச் சாளரத்தின் மேல் காட்டும்  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = புதுப்பிப்புகளைச் சரிபார்…
menu-hide-app = Rustium Downloader-ஐ மறை
menu-hide-others = மற்றவற்றை மறை
menu-show-all = அனைத்தையும் காட்டு
menu-quit = Rustium Downloader-இலிருந்து வெளியேறு

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = பதிவிறக்கங்களைத் தேடுங்கள்
# Placeholder in the link field of the Add dialog.
app-link-placeholder = இணைய லிங்க் அல்லது Magnet லிங்கை ஒட்டுங்கள்
# Notification title; the reason comes below it.
app-link-failed-title = அந்த லிங்கைப் பதிவிறக்க முடியாது
# Notification when the last network that is on is switched off.
app-only-network-title = இது உங்கள் ஒரே நெட்வொர்க்
app-only-network = பதிவிறக்க, Rustium Downloader-க்குக் குறைந்தது ஒரு நெட்வொர்க் தேவை.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = கிளிப்போர்டில் லிங்க் இல்லை
app-no-link = ஒரு பதிவிறக்க லிங்கை நகலெடுத்து, இங்கே Ctrl+V அழுத்துங்கள்.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = இங்கே ஸ்ட்ரீம் செய்ய எதுவும் இல்லை
app-cannot-stream = முடிந்த வீடியோக்கள், பாடல்கள், படங்களை மட்டுமே ஸ்ட்ரீம் செய்ய முடியும்.

## Sidebar rows and the list's title for each view.

filter-all = அனைத்தும்
filter-active = செயலில்
filter-completed = முடிந்தவை

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = வீடியோக்கள்
kind-music = இசை
kind-documents = ஆவணங்கள்
kind-archives = காப்பகங்கள்
kind-programs = நிரல்கள்
kind-images = படங்கள்
kind-other = மற்றவை

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = வெளிர் தோற்றம்
# Tooltip of the same button in the light look.
toolbar-dark-appearance = இருண்ட தோற்றம்
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = தேர்ந்தெடுப்பதை நிறுத்து
toolbar-tv-sharing = உங்கள் வைஃபையில் ஸ்ட்ரீம் ஆகிறது. முகவரிக்குக் கிளிக் செய்யுங்கள்
toolbar-tv-choose = டிவி அல்லது ஃபோனில் பார்க்க வேண்டியதைத் தேர்ந்தெடு
toolbar-stream = ஸ்ட்ரீம்

## Sidebar.

# Group headings.
sidebar-library = நூலகம்
sidebar-kinds = வகைகள்
sidebar-networks = நெட்வொர்க்குகள்
sidebar-dashboard = டாஷ்போர்டு
sidebar-speed-test = வேகச் சோதனை
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = பதிவிறக்கங்களுக்கு { $name } பயன்படுத்து

## The download list.

# Title of the list in stream mode.
list-stream-title = ஸ்ட்ரீம் செய்ய வேண்டியதைத் தேர்ந்தெடுங்கள்
# Line under the title in stream mode.
list-stream-order-hint = உங்கள் டிவி அல்லது ஃபோனில் இயக்க வேண்டியவற்றை, இயக்க வேண்டிய வரிசையில் கிளிக் செய்யுங்கள். நீக்க மீண்டும் கிளிக் செய்யுங்கள்.
# Line under the title before anything was added.
list-ready = தொடங்கத் தயார்
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } பதிவிறக்கம்
       *[other] { $count } பதிவிறக்கங்கள்
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $speed } வேகத்தில் { $count } பதிவிறக்குகிறது
       *[other] { $speed } வேகத்தில் { $count } பதிவிறக்குகின்றன
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = இன்னும் பதிவிறக்கங்கள் இல்லை
list-empty = எங்கேனும் ஒரு லிங்கை நகலெடுத்து Ctrl+V அழுத்துங்கள், அல்லது நீங்களே ஒன்றைச் சேருங்கள்.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = இங்கே எதுவும் இல்லை
list-empty-filtered = இந்தப் பார்வைக்குப் பொருந்தும் பதிவிறக்கங்கள் இங்கே தோன்றும்.
# Empty list in stream mode.
list-empty-stream-title = இங்கே ஸ்ட்ரீம் செய்ய எதுவும் இல்லை
list-empty-stream = முடிந்த வீடியோக்கள், பாடல்கள், படங்களை ஸ்ட்ரீம் செய்யலாம். அவை இங்கே தோன்றும்.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = லிங்கை ஒட்டு
list-add-link = லிங்கைச் சேர்
list-open-torrent = .torrent திற
# Tooltip of the Open .torrent button.
list-open-torrent-tip = .torrent கோப்பைத் திற

## One download in the list.

# Badges next to the name.
row-paused = இடைநிறுத்தப்பட்டது
row-queued = காத்திருக்கிறது
row-failed = தோல்வி
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] { $count } நெட்வொர்க் வழியாக
       *[other] { $count } நெட்வொர்க்குகள் வழியாக
    }
row-torrent-details = டொரன்ட் விவரங்களைப் பெறுகிறது
row-video-details = வீடியோ விவரங்களைப் பெறுகிறது
row-video-needs-sign-in = உள்நுழைவு தேவை: பதிவிறக்கத்தைச் சேர் பகுதியில் உள்நுழைவில் உங்கள் உலாவியைத் தேர்ந்தெடுத்து மீண்டும் முயலவும்
row-connecting = இணைக்கிறது
row-checking = சேமித்த கோப்புகளைச் சரிபார்க்கிறது
row-finding-peers = இதை வைத்திருப்பவர்களைத் தேடுகிறது
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } பியர்
       *[other] { $count } பியர்கள்
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } மீதம்
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = வரம்பு { $limit }
# Button for a finished file (its tooltip says the same).
row-open = திற
# Tooltips of the row's small buttons.
row-reveal-tip = கோப்புறையில் காட்டு
row-resume-tip = தொடர்
row-retry-tip = மீண்டும் முயல்
row-pause-tip = இடைநிறுத்து
row-remove-tip = பட்டியலிலிருந்து அகற்று (கோப்பு அப்படியே இருக்கும்)

## A download's right-click menu.

rowmenu-open = திற
rowmenu-pause = இடைநிறுத்து
rowmenu-resume = தொடர்
# Resume for a download that failed.
rowmenu-retry = மீண்டும் முயல்
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = உடனே தொடங்கு
rowmenu-reconnect = பியர்களுடன் மீண்டும் இணை
# Checks a torrent's files on disk again.
rowmenu-recheck = மீண்டும் சரிபார்
# Submenus for this download's own speed limits.
rowmenu-download-limit = பதிவிறக்க வரம்பு
rowmenu-upload-limit = பதிவேற்ற வரம்பு
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = பதிவிறக்க வரம்பு: { $limit }
rowmenu-upload-limit-set = பதிவேற்ற வரம்பு: { $limit }
rowmenu-no-limit = வரம்பு இல்லை
# Opens the speed limits dialog for this download.
rowmenu-set-number = எண்ணை அமை...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = இணைப்புகள்
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = இணைப்புகள்: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] தானியங்கு (ஒவ்வொரு நெட்வொர்க்கிலும் { $count })
       *[other] தானியங்கு (ஒவ்வொரு நெட்வொர்க்கிலும் { $count })
    }
rowmenu-reveal = கோப்புறையில் காட்டு
rowmenu-copy-link = லிங்கை நகலெடு
rowmenu-copy-magnet = Magnet லிங்கை நகலெடு
# Opens the details panel.
rowmenu-details = விவரங்கள்
rowmenu-remove-from-list = பட்டியலிலிருந்து அகற்று
rowmenu-remove-delete = அகற்றி, கோப்பையும் நீக்கு
# Takes an unfinished download off the list.
rowmenu-remove = அகற்று
# Notification after Copy link.
rowmenu-link-copied = லிங்க் நகலெடுக்கப்பட்டது.

## The dialog that asks before a finished file is deleted.

remove-title = இந்தக் கோப்பை நீக்கவா?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" இந்தக் கணினியிலிருந்து நீக்கப்பட்டு, பட்டியலிலிருந்தும் அகற்றப்படும். இதைச் செயல்தவிர்க்க முடியாது.
# Button that closes the dialog (its tooltip says the same).
remove-keep = கோப்பை வைத்திரு
# Button that deletes the file.
remove-delete = நீக்கு
remove-delete-tip = கோப்பை நீக்கு

## The Add link dialog.

add-title = பதிவிறக்கத்தைச் சேர்
# Note under the link field.
add-help = இணைய லிங்குகள், நீங்கள் இணைந்துள்ள எல்லா நெட்வொர்க்குகளிலும் பிரித்துப் பதிவிறக்கப்படும். Magnet லிங்குகளும் .torrent கோப்புகளும் டொரன்ட்களாகப் பதிவிறக்கப்படும். .torrent கோப்புகளைச் சாளரத்தில் இழுத்தும் விடலாம்.
# The same note in editions that download from video sites.
add-help-video = இணைய லிங்குகள், நீங்கள் இணைந்துள்ள எல்லா நெட்வொர்க்குகளிலும் பிரித்துப் பதிவிறக்கப்படும். YouTube, Instagram, TikTok போன்ற வீடியோ தளங்களின் லிங்குகளுக்கு, அவற்றின் தேர்வுகள் இங்கே தோன்றும். Magnet லிங்குகளும் .torrent கோப்புகளும் டொரன்ட்களாகப் பதிவிறக்கப்படும்.
# Button.
add-open-torrent = .torrent கோப்பைத் திற
add-open-torrent-tip = இந்தக் கணினியில் உள்ள .torrent கோப்புகளைத் தேர்ந்தெடு
# Buttons (each tooltip says the same).
add-cancel = ரத்துசெய்
add-download = பதிவிறக்கு

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = திற
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name }-ஐப் பதிவிறக்க முடியாது
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] அது .torrent கோப்பு அல்ல
       *[other] சில கோப்புகள் .torrent கோப்புகள் அல்ல
    }
torrent-not-torrent = இங்கே .torrent கோப்புகளை மட்டுமே திறக்க முடியும். இணைய லிங்க் அல்லது Magnet லிங்குக்கு, லிங்கைச் சேர் என்பதைப் பயன்படுத்துங்கள்.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = சிறிதாக்கு
window-maximise = பெரிதாக்கு
window-restore = மீட்டமை
window-close = மூடு

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $total } இல் { $step }
tour-welcome-title = Rustium Downloader-க்கு வரவேற்கிறோம்
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = இதோ ஒரு விரைவான அறிமுகம். சுமார் ஒரு நிமிடம் ஆகும்; ? பட்டனிலிருந்து எப்போது வேண்டுமானாலும் மீண்டும் பார்க்கலாம்.
tour-add-title = பதிவிறக்கத்தைச் சேர்
tour-add = இணைய லிங்க் அல்லது Magnet லிங்கை இங்கே ஒட்டுங்கள், அல்லது இங்கிருந்து .torrent கோப்பைத் திறங்கள். Ctrl+N, Ctrl+O ஆகியவை இதன் குறுக்குவழிகள்; .torrent கோப்புகளைச் சாளரத்தில் இழுத்தும் விடலாம்.
tour-pause-title = அனைத்தையும் இடைநிறுத்து அல்லது தொடர்
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = மஞ்சள் பட்டன் எல்லாப் பதிவிறக்கங்களையும் இடைநிறுத்தும். பச்சைப் பட்டன் அவை நின்ற இடத்திலிருந்தே எல்லாவற்றையும் மீண்டும் தொடரும்.
tour-tv-title = உங்கள் டிவி அல்லது ஃபோனில் பாருங்கள்
tour-tv = டிவி என்பதை அழுத்தி, பட்டியலில் ஒரு வீடியோவையோ 20 படங்கள் வரையோ தேர்வுசெய்யுங்கள். பிறகு உங்கள் ஃபோனால் QR குறியீட்டை ஸ்கேன் செய்யுங்கள், அல்லது டிவியின் உலாவியில் முகவரியைத் திறங்கள்.
tour-search-title = பதிவிறக்கத்தைக் கண்டறி
tour-search = பட்டியலை வடிகட்ட, பெயரின் ஒரு பகுதியை உள்ளிடுங்கள். Ctrl+F அழுத்தினால் நேராக இங்கே வரலாம்.
tour-sidebar-title = உங்கள் பதிவிறக்கங்களைப் பாருங்கள்
tour-sidebar = பதிவிறக்கத்தில் உள்ளவை, முடிந்தவை, அல்லது உங்கள் வீடியோக்கள், இசை, படங்கள் போன்றவற்றை மட்டும் காட்டலாம். கீழே உங்கள் நெட்வொர்க்குகள் உள்ளன: Rustium Downloader ஓர் இணையப் பதிவிறக்கத்தை அவை அனைத்திலும் பிரிக்கும்; அவற்றில் ஒன்றை ஆஃப் செய்யவும் முடியும்.
tour-details-title = பதிவிறக்க விவரங்கள்
tour-details = ஏதேனும் ஒரு பதிவிறக்கத்தைக் கிளிக் செய்தால், அதன் பகுதி வரைபடம், வேகம், பியர்கள், கோப்புகளைக் காணலாம்.
tour-replay-title = இந்த அறிமுகச் சுற்றை மீண்டும் பார்
tour-replay = இந்த அறிமுகச் சுற்றை மீண்டும் பார்க்க, எப்போது வேண்டுமானாலும் ? அழுத்துங்கள். Rustium Downloader-ஐ ரசித்துப் பயன்படுத்துங்கள்!
# Buttons on the cards (each tooltip says the same).
tour-start = அறிமுகச் சுற்றைத் தொடங்கு
tour-finish = முடி
tour-next = அடுத்து
tour-not-now = இப்போது வேண்டாம்
tour-skip = தவிர்
tour-back = பின்செல்

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = டாஷ்போர்டு
# Under the title while nothing downloads.
dash-summary-idle = இப்போது எதுவும் பதிவிறக்கப்படவில்லை
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $speed } வேகத்தில் { $count } பதிவிறக்குகிறது
       *[other] { $speed } வேகத்தில் { $count } பதிவிறக்குகின்றன
    }
# Button that opens the speed test.
dash-speed-test = வேகச் சோதனை

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = மொத்த முன்னேற்றம்
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } மீதம்
dash-progress-working-out-size = அளவைக் கணக்கிடுகிறது
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = டேட்டாவுக்காகக் காத்திருக்கிறது
dash-progress-all-finished = எல்லாம் முடிந்தது
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = பதிவிறக்க எதுவும் மீதமில்லை
dash-progress-nothing-running = எதுவும் இயங்கவில்லை
# "it" is the glass ball.
dash-progress-start-hint = ஒன்றைத் தொடங்குங்கள்

## Dashboard card: live speed.

dash-speed-title = வேகம்
# Under the title: what the chart covers.
dash-speed-span = கடந்த 3 நிமிடங்கள்
# Above the live download and upload speeds.
dash-speed-download = பதிவிறக்கம்
dash-speed-upload = பதிவேற்றம்

## Dashboard card: downloaded over time.

dash-history-title = பதிவிறக்க வரலாறு
# Buttons that pick what the chart covers.
dash-range-24h = 24 மணிநேரம்
dash-range-7d = 7 நாட்கள்
# Tooltips on those buttons.
dash-range-24h-tip = கடந்த 24 மணிநேரம்
dash-range-7d-tip = கடந்த 7 நாட்கள்
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = கடந்த 24 மணிநேரத்தில் { $size }
dash-history-total-7d = கடந்த 7 நாட்களில் { $size }

## Dashboard card: results (finished against failed or stuck).

dash-results-title = முடிவுகள்
# Under the number of finished downloads.
dash-results-finished = முடிந்தவை
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = சிக்கல்கள்
dash-results-none-finished = இன்னும் எதுவும் முடியவில்லை
dash-results-none-stuck = எதுவும் முடங்கவில்லை
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } பதிவிறக்கத்தைப் பாருங்கள்
       *[other] { $count } பதிவிறக்கங்களைப் பாருங்கள்
    }

## Dashboard card: downloaded and left.

dash-left-title = பெற்றதும் மீதியும்
# Under the amount on disk.
dash-left-downloaded = பெற்றது
# Under the amount still to come.
dash-left-to-go = மீதமுள்ளது
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } மீதம்
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } இடைநிறுத்தப்பட்டது
       *[other] { $count } இடைநிறுத்தப்பட்டன
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = நாள்தோறும் சேர்த்தவை
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = டொரன்ட்கள்

## Dashboard card: the hours grid.

dash-busy-title = நீங்கள் பதிவிறக்கும் நேரம்
dash-busy-note = பிரகாசமான மணிநேரங்களில் அதிக டேட்டா வந்தது

## Dashboard card: the 3D speed ridges.

dash-ridges-title = கடந்த 10 நிமிடங்களின் வேகம்
dash-ridges-empty = ஏதேனும் பதிவிறக்கும்போது முகடுகள் உருவாகும்
dash-ridges-note = உயரமாக இருந்தால், அந்த வேகத்தில் அதிக நேரம்

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = எங்கிருந்து வந்தது
dash-sources-empty = தளங்கள் இங்கே தோன்றும்
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = டொரன்ட் பியர்கள்
dash-networks-title = நெட்வொர்க் வாரியாக
dash-networks-empty = நெட்வொர்க் எதுவும் இல்லை
dash-biggest-title = மிகப் பெரிய பதிவிறக்கங்கள்

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = இன்று
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = { $time } நேரத்தில்
tile-week = கடந்த 7 நாள்
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] { $count } நாளில்
       *[other] { $count } நாட்களில்
    }
tile-average = சராசரி
tile-average-note = இன்று ஓடியது
tile-peak = உச்ச வேகம்
tile-peak-note = இன்று உச்சம்
tile-time-left = மீதி நேரம்
# Stands in for the number when there is none.
tile-none = இல்லை
tile-left-idle = இயங்கவில்லை
# { $count } downloads are running.
tile-left-running =

    { $count ->
        [one] { $count } ஓடுகிறது
       *[other] { $count } ஓடுகின்றன
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } ஓடும்
       *[other] { $running } ஓடும்
    }, { $waiting ->
        [one] { $waiting } வரிசை
       *[other] { $waiting } வரிசை
    }
# Time saved by downloading each file over several connections at once.
tile-saved = சேமிப்பு
tile-saved-note = பிரித்ததால்
tile-connections = இணைப்புகள்
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = தலா { $speed }
tile-connections-none = திறக்கவில்லை
tile-peers = பியர்கள்
tile-peers-none = ஓடவில்லை
# { $count } torrents the peers are in.
tile-peers-note =

    { $count ->
        [one] { $count } டொரன்டில்
       *[other] { $count } டொரன்டில்
    }
tile-uploaded = பதிவேற்றம்
tile-uploaded-note = பியர்களுக்கு
# Uploaded against downloaded, such as "0.25".
tile-ratio = கொடுத்தது
tile-ratio-note = பெற்ற 1-க்கு
# The number is a time of day, such as "14:00".
tile-busiest = உச்ச நேரம்
# Under "None" when nothing was downloaded.
tile-busiest-none = 24 மணி நேரம்
tile-added = புதியவை
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] பட்டியலில் { $count }
       *[other] பட்டியலில் { $count }
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = இப்போது
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } முன்பு
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = எதுவும் சேர்க்கப்படவில்லை
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } பதிவிறக்கம்
       *[other] { $count } பதிவிறக்கங்கள்
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = தொடக்கம்
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $time } ஆனபோது { $speed }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = வேக வரலாறு
history-hint = வரைபடம் காண ஒன்றைக் கிளிக் செய்யுங்கள்
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = அதிகபட்சம் { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = அதிகபட்சம்
# { $time } such as "4 min".
history-ran = { $time } இயங்கியது

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = ஸ்ட்ரீம் செய்
details-stream-photos = படங்களை ஸ்ட்ரீம் செய்
details-stream-tip = வைஃபை வழியாக உங்கள் டிவி அல்லது ஃபோனில் பாருங்கள்
details-close-tip = விவரங்களை மூடு
# Tabs.
details-tab-overview = மேலோட்டம்
details-tab-flow = ஓட்டம்
details-tab-files = கோப்புகள்
details-tab-trackers = டிராக்கர்கள்
# The download's state, beside its name.
details-state-queued = வரிசையில் காத்திருக்கிறது
details-state-connecting = இணைக்கிறது
details-state-downloading = பதிவிறக்குகிறது
details-state-paused = இடைநிறுத்தப்பட்டது
details-state-finished = முடிந்தது
details-state-failed = பிழையால் நின்றுவிட்டது
# Key under the strip that shows which parts of the file are done.
details-legend-done = முடிந்தது
details-legend-arriving = இப்போது வருகிறது
details-legend-missing = விடுபட்டவை
details-legend-not-yet = இன்னும் இல்லை
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $size } அளவுள்ள { $count } பகுதி
       *[other] தலா { $size } அளவுள்ள { $count } பகுதிகள்
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] { $count } இணைப்பு வழியாக
       *[other] { $count } இணைப்புகளாகப் பிரிக்கப்பட்டது
    }
details-map-resumable = இடைநிறுத்தித் தொடரலாம்
# Said in place of the strip.
details-map-no-size = சர்வர் கோப்பின் அளவைச் சொல்லவில்லை, அதனால் இதற்குப் பகுதி வரைபடம் இல்லை.
details-map-waiting = டேட்டா வரத் தொடங்கியதும் பகுதி வரைபடம் தோன்றும்.
details-map-idle = இந்தப் பதிவிறக்கம் இயங்கும்போது பகுதி வரைபடம் தோன்றும்.
# Labels over the numbers under the strip.
details-downloaded = பதிவிறக்கியது
details-download-speed = பதிவிறக்க வேகம்
details-upload-speed = பதிவேற்ற வேகம்
details-speed = வேகம்
details-time-left = மீதமுள்ள நேரம்
details-peers = பியர்கள்
details-seeds = முழுதும் உள்ளவர்கள்
details-peers-found = கண்டறிந்த பியர்கள்
details-uploaded = பதிவேற்றியது
details-connections = இணைப்புகள்
details-networks = நெட்வொர்க்குகள்
# The web server the file comes from.
details-server = சர்வர்
details-resume = இடைநிறுத்தித் தொடர்தல்
# When the download was added.
details-added = சேர்க்கப்பட்டது
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (வரம்பு { $limit })
details-checking = கோப்புகளைச் சரிபார்க்கிறது
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } பேர் இணைப்பில்
       *[other] { $count } பேர் இணைப்பில்
    }
# Under "Pause and resume".
details-supported = ஆதரிக்கப்படுகிறது
details-not-supported = ஆதரிக்கப்படவில்லை
# Under "Added".
details-added-now = இப்போது
details-added-minutes =
    { $count ->
        [one] { $count } நிமிடத்திற்கு முன்பு
       *[other] { $count } நிமிடங்களுக்கு முன்பு
    }
details-added-hours =
    { $count ->
        [one] { $count } மணிநேரத்திற்கு முன்பு
       *[other] { $count } மணிநேரத்திற்கு முன்பு
    }
details-added-days =
    { $count ->
        [one] { $count } நாளுக்கு முன்பு
       *[other] { $count } நாட்களுக்கு முன்பு
    }
details-files-empty = மற்ற பியர்களிடமிருந்து டொரன்ட் விவரங்கள் வந்ததும் கோப்புப் பட்டியல் தோன்றும்.
details-trackers-empty = இந்த டொரன்டில் டிராக்கர்கள் இல்லை, அதனால் Rustium Downloader, DHT நெட்வொர்க் வழியாகப் பியர்களைக் கண்டறியும்.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = நெட்வொர்க்குகள்
flow-caption-connections = இணைப்புகள்
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] திறந்துள்ளது
       *[other] திறந்துள்ளன
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] பயன்பட்டது
       *[other] பயன்பட்டன
    }
flow-caption-file = கோப்பு
flow-caption-files = கோப்புகள்
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = மொத்தம் { $size }
flow-caption-peers = பியர்கள்
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] இணைப்பில்
       *[other] இணைப்பில்
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] டேட்டா அனுப்பியவர்
       *[other] டேட்டா அனுப்பியவர்கள்
    }
flow-caption-pieces = பகுதிகள்
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = மொத்தம் { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = இணைப்பு { $number }
flow-earlier-connections = முந்தைய இணைப்புகள்
flow-other-connections = மற்ற இணைப்புகள்
# Peers grouped together after the busiest few.
flow-other-peers = மற்ற பியர்கள்
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] மேலும் { $count } கோப்பு
       *[other] மேலும் { $count } கோப்புகள்
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = பகுதிகள்
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = அனுப்புகிறது
flow-sent = அனுப்பியது
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } பியர்
       *[other] { $figure } · { $count } பியர்கள்
    }
flow-nothing-received = பியர்களிடமிருந்து இன்னும் எதுவும் வரவில்லை
flow-nothing-sent = மற்ற பியர்களுக்கு இன்னும் எதுவும் அனுப்பவில்லை
# Said in place of the picture.
flow-empty-torrent = பியர்கள் டேட்டா அனுப்பத் தொடங்கியதும் ஓட்டம் தோன்றும்.
flow-empty-web = டேட்டா வரத் தொடங்கியதும் ஓட்டம் தோன்றும்.
flow-empty-video = வீடியோ பதிவிறக்கங்கள் ஒரு நெட்வொர்க்கை மட்டுமே பயன்படுத்தும், அதனால் காட்டுவதற்குப் பிரிவு எதுவும் இல்லை.
flow-empty-idle = இந்தப் பதிவிறக்கம் இயங்கும்போது ஓட்டம் தெரியும்.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader அமைப்புகள்
# The title at the top of the Settings window.
settings-title = அமைப்புகள்
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = பதிப்பு { $version }
settings-section-general = பொது
settings-section-downloads = பதிவிறக்கங்கள்
settings-section-networks = நெட்வொர்க்குகள்
settings-section-browser = உலாவி
settings-section-video-sites = வீடியோ தளங்கள்
settings-section-torrents = டொரன்ட்கள்
settings-section-sharing = டிவியும் ஃபோனும்
settings-section-shortcuts = குறுக்குவழிகள்
settings-section-help = உதவி
settings-section-updates = புதுப்பிப்புகள்
settings-section-about = அறிமுகம்
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = குறுக்குவழிகளைத் தேடுங்கள்
# Row title, shared by the torrent port and the home sharing port.
settings-port = போர்ட்

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = மாற்று
# Tooltip of the Change button.
settings-folder-change-tip = வேறு கோப்புறையைத் தேர்ந்தெடு
# Tooltip of the folder icon button.
settings-folder-open-tip = இந்தக் கோப்புறையைத் திற
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = மீண்டும் முதன்மைக் கோப்புறையைப் பயன்படுத்து
# Button in the system's folder picker.
settings-folder-pick = இந்தக் கோப்புறையைப் பயன்படுத்து

## Settings > General

settings-general-line = Rustium Downloader எப்படித் தொடங்குகிறது, மூடுகிறது, உங்களுக்குத் தகவல் தருகிறது
# Card title.
settings-general-starting = தொடக்கமும் மூடுதலும்
# Switch on a Mac.
settings-general-start-mac = Mac-உடன் தொடங்கு
# Switch on Windows.
settings-general-start-computer = கணினியுடன் தொடங்கு
settings-general-start-note = நீங்கள் உள்நுழையும்போது பின்னணியில் அமைதியாகத் திறக்கும், அதனால் பதிவிறக்கங்கள் மீண்டும் தொடரும்
settings-general-tray = மூடும்போது ட்ரேயில் வை
settings-general-tray-note = சாளரத்தை மூடினாலும், ஆப்ஸும் அதன் பதிவிறக்கங்களும் இயங்கிக்கொண்டே இருக்கும்
# Card title.
settings-general-notifications = அறிவிப்புகள்
settings-general-notify = பதிவிறக்கம் முடிந்ததும் எனக்குத் தெரிவி
settings-general-notify-note = சாளரத்தின் மூலையில் ஒரு சிறு குறிப்பு
settings-general-language = மொழி
settings-general-language-note = ஆப்ஸில் உள்ள சொற்கள்

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] பதிவிறக்கம் முடிந்தது
       *[other] { $count } பதிவிறக்கங்கள் முடிந்தன
    }

## Settings > Downloads

settings-downloads-line = முடிந்த கோப்புகள் எங்கே சேமிக்கப்படும், Rustium அவற்றுக்காக எவ்வளவு முனைப்பாக உழைக்கும்
# Card title.
settings-downloads-where = கோப்புகள் சேமிக்கப்படும் இடம்
settings-downloads-main = முதன்மைக் கோப்புறை
settings-downloads-main-note = ஒரு வகைக்குத் தனிக் கோப்புறை இல்லையென்றால், எல்லாம் இங்கே சேமிக்கப்படும்
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = முதன்மைக் கோப்புறையே
# Card title.
settings-downloads-speed = வேகமும் உறுதியும்
# How many downloads run at the same time.
settings-downloads-at-once = ஒரே நேரத்தில் பதிவிறக்கங்கள்
settings-downloads-at-once-note = மற்றவை வரிசையில் தங்கள் முறைக்குக் காத்திருக்கும்
settings-downloads-connections = ஒவ்வொரு நெட்வொர்க்கிலும் இணைப்புகள்
settings-downloads-connections-note = ஒவ்வொரு இணையப் பதிவிறக்கமும், ஆனில் உள்ள ஒவ்வொரு நெட்வொர்க்கிலும் இத்தனை இணைப்புகளைத் திறக்கும்
settings-downloads-retries = மறுமுயற்சிகள்
settings-downloads-retries-note = துண்டிக்கப்பட்ட இணைப்பு கைவிடுவதற்கு முன் எத்தனை முறை மீண்டும் முயலும்
settings-downloads-apply-note = மாற்றங்கள் உடனே நடைமுறைக்கு வரும். ஏற்கெனவே இயங்கும் பதிவிறக்கங்கள், புதிய இணைப்பு எண்ணிக்கையைச் சில வினாடிகளில் பயன்படுத்தத் தொடங்கும்.

## Settings > Video sites (only in editions with video sites)

settings-video-line = YouTube, Instagram, Facebook, TikTok, X லிங்குகளுக்கு
# Card title.
settings-video-saving = வீடியோக்களைச் சேமித்தல்
settings-video-folder = கோப்புறை
settings-video-folder-own = தளங்களிலிருந்து வரும் வீடியோக்கள் இங்கே சேமிக்கப்படும்
settings-video-folder-same = உங்கள் வீடியோக்கள் கோப்புறையே
settings-video-quality = தரம்
settings-video-quality-note = ஒரு லிங்கில் பல தரங்கள் இருந்தால் இது பயன்படும். ஒரு வீடியோவுக்கு மட்டும் வேறொன்றைத் தேர்ந்தெடுக்கலாம்
settings-video-rights = வைத்திருக்க உங்களுக்கு உரிமை உள்ளவற்றை மட்டும் பதிவிறக்குங்கள். சில தளங்கள் தங்கள் விதிமுறைகளில் பதிவிறக்கத்தை அனுமதிப்பதில்லை.

## Settings > Networks

settings-networks-line = உங்களிடம் உள்ள எல்லா இணைப்புகள் வழியாகவும் Rustium ஒரு கோப்பைப் பதிவிறக்கும்
# Card title.
settings-networks-all = எல்லா நெட்வொர்க்குகளும் ஒரே நேரத்தில்
# Switch.
settings-networks-combine = நெட்வொர்க்குகளை இணை
settings-networks-combine-note = ஒவ்வொரு இணையப் பதிவிறக்கத்தையும் வைஃபை, ஈதர்நெட், இணைக்கப்பட்ட ஃபோன் ஆகியவற்றில் ஒன்றாகப் பிரிக்கும்
# Row title, before a choice of networks.
settings-networks-only = இதை மட்டும் பயன்படுத்து
settings-networks-only-note = பதிவிறக்கங்கள் இந்த நெட்வொர்க்கில் மட்டுமே நடக்கும்
# Card title.
settings-networks-yours = உங்கள் நெட்வொர்க்குகள்
settings-networks-none = இன்னும் நெட்வொர்க் எதுவும் கிடைக்கவில்லை. பதிவிறக்கங்கள் இந்தக் கணினியின் வழக்கமான இணைப்பைப் பயன்படுத்தும்.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } பரிமாற்றம்
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count } பதிவிறக்கத்தைக் கொண்டுவருகிறது
       *[other] { $ip }  ·  { $count } பதிவிறக்கங்களைக் கொண்டுவருகிறது
    }
settings-networks-last-on = ஆனில் உள்ள கடைசி நெட்வொர்க் எப்போதும் ஆனிலேயே இருக்கும், அதனால் பதிவிறக்கங்களுக்கு ஒரு வழி இருக்கும். டொரன்ட்கள் கணினியின் வழக்கமான வழியைப் பயன்படுத்தும்.

## Settings > Browser

settings-browser-line = எந்த லிங்கையும் வலது கிளிக் செய்து, Rustium Downloader மூலம் பதிவிறக்கு என்பதைத் தேர்ந்தெடுங்கள்
# Card title.
settings-browser-card = ஒவ்வொரு உலாவியிலும் நீட்டிப்பு
# A browser's state.
settings-browser-connected = இணைக்கப்பட்டது
settings-browser-not-connected = இணைக்கப்படவில்லை
settings-browser-not-installed = இந்தக் கணினியில் இல்லை
# The extension worked in this browser before and something broke since.
settings-browser-broken = வேலை செய்யவில்லை
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } இனி Rustium Downloader-ஐ அணுக முடியவில்லை.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = விரைவில்
settings-browser-firefox-note = Mozilla சரிபார்த்த ஆட்-ஆன்களை மட்டுமே Firefox சேர்க்கும். எங்களுடையது விரைவில் வரும்.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = இணை
settings-browser-connect-tip = { $browser }-ஐ அமைத்து நீட்டிப்பைச் சேர்
settings-browser-reinstall = மீண்டும் நிறுவு
settings-browser-reinstall-tip = { $browser }-ஐ மீண்டும் அமைத்து நீட்டிப்பை மீண்டும் சேர்
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Chromium அடிப்படையிலான வேறு உலாவி
settings-browser-other-note = நீட்டிப்பை நீங்களே சேருங்கள். பெரும்பாலானவற்றில் இது வேலை செய்யும்.
settings-browser-get-file = நீட்டிப்புக் கோப்பைப் பெறு
settings-browser-get-file-tip = நீட்டிப்பைச் சேமித்து, அதை எப்படிச் சேர்ப்பது எனப் பார்
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = கோப்புகளில் வலது கிளிக்
# Button beside the right-click entry when it is missing.
settings-browser-add-again = மீண்டும் சேர்
settings-browser-privacy = நீட்டிப்பு, லிங்குகளை நேரடியாக இந்தக் கணினியில் உள்ள ஆப்ஸுக்குக் கொடுக்கும். அது எந்த நெட்வொர்க் போர்ட்டையும் திறக்காது, வேறெங்கும் எதையும் அனுப்பாது.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = { $browser }-இல் நீட்டிப்பைச் சேருங்கள்
ext-steps-title-other = உங்கள் உலாவியில் நீட்டிப்பைச் சேருங்கள்
ext-steps-open = { $browser }-இல் { $page }-ஐத் திறங்கள்.
ext-steps-open-other = உங்கள் உலாவியின் நீட்டிப்புகள் பக்கத்தைத் திறங்கள். பெரும்பாலான உலாவிகளில் அது { $page }.
ext-steps-open-button = பக்கத்தைத் திற
ext-steps-open-tip = { $browser }-இல் { $page }-ஐத் திற
ext-steps-developer = டெவெலப்பர் பயன்முறையை இயக்குங்கள்.
ext-steps-load = தொகுக்கப்படாத நீட்டிப்பை ஏற்று என்பதைத் தேர்ந்தெடுத்து, இந்தக் கோப்புறையைத் தேர்ந்தெடுங்கள்:
ext-steps-show-folder = கோப்புறையைக் காட்டு
ext-steps-show-folder-tip = நீட்டிப்பு உள்ள கோப்புறையைத் திற
ext-steps-done = பிறகு இங்கே திரும்பி வாருங்கள்: நீட்டிப்பு சேர்ந்ததும் { $browser } இணைக்கப்பட்டது எனக் காட்டும்.
ext-steps-done-other = பிறகு உங்கள் உலாவியில் நீட்டிப்பின் பட்டனைக் கிளிக் செய்யுங்கள்: Rustium Downloader-ஐ அடைந்ததும் அது இணைக்கப்பட்டது எனக் காட்டும்.
ext-steps-github = இதே நீட்டிப்பு GitHub-இல் ஒவ்வொரு வெளியீட்டுடனும், அதன் SHA-256 சரிபார்ப்புடன் வருகிறது.
ext-steps-github-button = வெளியீட்டுப் பக்கம்
ext-steps-github-tip = GitHub-இல் வெளியீட்டுப் பக்கத்தைத் திற
# { $error } is the computer's own reason, in English.
ext-save-failed = நீட்டிப்பைச் சேமிக்க முடியவில்லை: { $error }
ext-open-failed = { $browser }-ஐத் திறக்க முடியவில்லை: { $error }

## Settings > Torrents

settings-torrents-line = Magnet லிங்குகளும் .torrent கோப்புகளும்
# Card title.
settings-torrents-peers = பியர்களைக் கண்டறிதல்
# Switch.
settings-torrents-incoming = பியர்கள் உங்களுடன் இணைய அனுமதி
settings-torrents-incoming-note = குறைவான பியர்கள் உள்ள டொரன்ட்களுக்கு உதவும். நெட்வொர்க்கில் இதை அனுமதிக்க உங்கள் கணினி கேட்கலாம்
# Note under the port.
settings-torrents-later = அடுத்த முறை Rustium Downloader தொடங்கும்போது நடைமுறைக்கு வரும்
settings-torrents-dht = DHT
settings-torrents-dht-note = டிராக்கர் இல்லாமலே பியர்களைக் கண்டறியும். அடுத்த முறை Rustium Downloader தொடங்கும்போது நடைமுறைக்கு வரும்
# Card title.
settings-torrents-seeding = முடிந்த பிறகும் பதிவேற்றுதல்
settings-torrents-seeding-note = டொரன்ட் முடிந்த உடனே Rustium மற்ற பியர்களிடமிருந்து விலகிவிடும். இந்த வரம்புகள் இப்போதே சேமிக்கப்படும்; முடிந்த பிறகு பதிவேற்றும் வசதி சேர்க்கப்பட்டதும் நடைமுறைக்கு வரும்.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = எவ்வளவு திருப்பி அனுப்பும் வரை பதிவேற்றுவது
settings-torrents-ratio-none = உடனே நிறுத்து
settings-torrents-ratio-half = அதில் பாதி
settings-torrents-ratio-all = முழுவதும்
settings-torrents-ratio-twice = இரு மடங்கு
# Row title; the choices below are times.
settings-torrents-time = அல்லது அதிகபட்சம் இவ்வளவு நேரம்
settings-torrents-time-none = வரம்பு இல்லை
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } மணிநேரம்
       *[other] { $count } மணிநேரம்
    }

## Settings > TV and phone

settings-sharing-line = அதே வைஃபையில் உள்ள எந்த உலாவியிலும், நீங்கள் பதிவிறக்கியதைப் பாருங்கள்
# Card title.
settings-sharing-home = வீட்டு ஸ்ட்ரீமிங்
settings-sharing-name = டிவிகளிலும் ஃபோன்களிலும் தெரியும் பெயர்
settings-sharing-name-note = இந்தக் கணினியின் பெயரைப் பயன்படுத்த, இதைக் காலியாக விடுங்கள்
settings-sharing-port-note = இது ஏற்கெனவே பயன்பாட்டில் இருந்தால், Rustium அடுத்த சில போர்ட்களை முயலும்
settings-sharing-apply = அடுத்த முறை ஸ்ட்ரீமிங்கைத் தொடங்கும்போது மாற்றங்கள் நடைமுறைக்கு வரும்.
# Card title.
settings-sharing-privacy = வைஃபையில் தனியுரிமை
settings-sharing-privacy-note = ஸ்ட்ரீமிங் ஆனில் இருக்கும்போது, அதே வைஃபையில் உள்ள எவரும் நீங்கள் தேர்ந்தெடுத்த கோப்புகளைத் திறக்கலாம், அவற்றை மட்டுமே. வீட்டிலோ அலுவலகத்திலோ ஸ்ட்ரீம் செய்யுங்கள், பொது வைஃபையில் ஸ்ட்ரீமிங்கை நிறுத்துங்கள். உங்கள் நெட்வொர்க்கை விட்டு எதுவும் வெளியே செல்லாது.

## Settings > Help and tour

settings-help-line = Rustium Downloader-இன் ஒவ்வொரு பகுதிக்கும் சுருக்கமான வழிகாட்டிகள்
settings-help-tour = அறிமுகச் சுற்று
settings-help-tour-note = முதன்மைச் சாளரத்தின் ஒவ்வொரு பகுதியையும் ஒவ்வொன்றாகக் காட்டும்
# Button.
settings-help-tour-button = அறிமுகச் சுற்றைத் தொடங்கு
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = முதன்மைச் சாளரத்தை ஒரு நிமிடத்தில் சுற்றிப் பாருங்கள்  { $key }
# Button above a guide.
settings-help-back = எல்லா வழிகாட்டிகளும்
settings-help-back-tip = வழிகாட்டிகளின் பட்டியலுக்குத் திரும்பு
# Settings > Help: a card for when something goes wrong.
settings-help-report = ஏதோ தவறாகிவிட்டதா?
settings-help-report-note = சமீபத்தில் ஆப் என்ன செய்தது என்பதன் அறிக்கையை நகலெடுத்து, மின்னஞ்சலிலோ மெசேஜிலோ ஒட்டுங்கள். அதில் தளங்களும் வேகங்களும் மட்டுமே இருக்கும்; முழு லிங்க்குகள், கோப்புப் பெயர்கள், கோப்புறைகள் ஒருபோதும் இருக்காது.
# Button.
settings-help-report-button = அறிக்கையை நகலெடு
# The button's label for a moment after it is pressed.
settings-help-report-copied = நகலெடுக்கப்பட்டது
# Tooltip of the button.
settings-help-report-tip = அறிக்கையை கிளிப்போர்டில் வைக்கும். தானாக எதுவும் அனுப்பப்படாது.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = பதிவிறக்கத்தைச் சேர்
help-add-line = லிங்குகள், ஒட்டிய லிங்குகள், இழுத்துவிட்ட கோப்புகள்
help-add-step-1 = எங்கேனும் ஒரு பதிவிறக்க லிங்கை நகலெடுத்து, ஆப்ஸில் Ctrl+V அழுத்துங்கள். உடனே தொடங்கும்.
help-add-step-2 = அல்லது + டைலை (Ctrl+N) அழுத்தி, லிங்கை ஒட்டி, பதிவிறக்கு என்பதை அழுத்துங்கள்.
help-add-step-3 = .torrent கோப்புகளைச் சாளரத்தில் இழுத்துவிடுங்கள், அல்லது Ctrl+O மூலம் திறங்கள்.
help-add-step-4 = முடிந்த கோப்புகள் உங்கள் பதிவிறக்கங்கள் கோப்புறையில் சேமிக்கப்படும். அமைப்புகள் > பதிவிறக்கங்கள் என்பதில் ஒவ்வொரு வகைக்கும் தனிக் கோப்புறை அமைக்கலாம்.
help-pause-title = இடைநிறுத்து, தொடர், மீண்டும் முயல்
help-pause-line = பதிவிறக்கங்கள் நின்ற இடத்திலிருந்தே தொடரும்
help-pause-step-1 = ஒரு பதிவிறக்கத்தை அதன் இடைநிறுத்து பட்டனால் இடைநிறுத்துங்கள், அல்லது சுட்டி அதன் மேல் இருக்கும்போது Ctrl+P அழுத்துங்கள்.
help-pause-step-2 = அனைத்தையும் இடைநிறுத்து (Ctrl+Shift+P), அனைத்தையும் தொடர் (Ctrl+Shift+R) இரண்டும் தலைப்புப் பட்டியில் உள்ளன.
help-pause-step-3 = தோல்வியடைந்த பதிவிறக்கத்தில் மீண்டும் முயல் பட்டன் தெரியும். Rustium-ஐ எப்போது வேண்டுமானாலும் மூடலாம்: முடியாத பதிவிறக்கங்கள் இடைநிறுத்தப்பட்ட நிலையில் திரும்ப வரும்.
help-networks-title = எல்லா நெட்வொர்க்குகளும் ஒரே நேரத்தில்
help-networks-line = வைஃபை, ஈதர்நெட், ஃபோன் மூன்றும் ஒரே கோப்பில்
help-networks-step-1 = இரண்டாவது நெட்வொர்க்கை இணையுங்கள்: ஈதர்நெட், அல்லது USB டெதரிங் மூலம் உங்கள் ஃபோன்.
help-networks-step-2 = Rustium சில வினாடிகளில் அதைக் கண்டறிந்து, ஒவ்வொரு இணையப் பதிவிறக்கத்தையும் அவை அனைத்திலும் பிரிக்கும்.
help-networks-step-3 = பக்கப்பட்டியில் ஒரு நெட்வொர்க்கை ஆஃப் செய்யுங்கள். அல்லது ஒன்றை மட்டும் பயன்படுத்த, அமைப்புகள் > நெட்வொர்க்குகள் என்பதில் நெட்வொர்க்குகளை இணை என்பதை ஆஃப் செய்யுங்கள்.
help-networks-step-4 = ஒவ்வொரு நெட்வொர்க்கின் நிறத்தையும் வேகத்தையும் நிலைப் பட்டி காட்டும்.
help-tv-title = உங்கள் டிவி அல்லது ஃபோனில் பாருங்கள்
help-tv-line = முடிந்த வீடியோக்கள், பாடல்கள், படங்களை ஸ்ட்ரீம் செய்யுங்கள்
help-tv-step-1 = டிவி டைலை (Ctrl+T) அழுத்துங்கள். ஸ்ட்ரீம் செய்யக்கூடியவற்றைப் பட்டியல் காட்டும்.
help-tv-step-2 = ஒரு வீடியோ அல்லது பாடலை, அல்லது 20 படங்கள் வரை தேர்வுசெய்து, ஸ்ட்ரீமிங்கைத் தொடங்கு என்பதை அழுத்துங்கள்.
help-tv-step-3 = உங்கள் ஃபோனால் QR குறியீட்டை ஸ்கேன் செய்யுங்கள், அல்லது டிவியின் உலாவியில் முகவரியைத் திறங்கள். இரண்டும் அதே வைஃபையில் இருக்க வேண்டும்.
help-tv-step-4 = ஸ்ட்ரீமிங்கை நிறுத்த, டிவி டைலை மீண்டும் அழுத்துங்கள்.
help-torrents-title = டொரன்ட்கள்
help-torrents-line = Magnet லிங்குகளும் .torrent கோப்புகளும்
help-torrents-step-1 = மற்ற லிங்குகளைப் போலவே Magnet லிங்கை ஒட்டுங்கள், அல்லது .torrent கோப்பைத் திறங்கள்.
help-torrents-step-2 = ஒரு டொரன்டை வலது கிளிக் செய்து, அதன் பியர்களுடன் மீண்டும் இணையலாம், அதன் டேட்டாவை மீண்டும் சரிபார்க்கலாம், அல்லது உடனே தொடங்கச் செய்யலாம்.
help-torrents-step-3 = அதன் பியர்கள், கோப்புகள், டிராக்கர்களை விவரங்கள் பலகம் காட்டும்.
help-limits-title = வேக வரம்புகள்
help-limits-line = மற்ற எல்லாவற்றுக்கும் இடம் விடுங்கள்
help-limits-step-1 = எல்லாப் பதிவிறக்கங்களுக்கும் பதிவேற்றங்களுக்கும் உச்சவரம்பு அமைக்க, நிலைப் பட்டியில் உள்ள வேக வரம்புகள் (Ctrl+L) என்பதை அழுத்துங்கள்.
help-limits-step-2 = ஒரு பதிவிறக்கத்திற்குத் தனி வரம்பு அமைக்க, அல்லது அது பயன்படுத்தும் இணைப்புகளின் எண்ணிக்கையை மாற்ற, அதை வலது கிளிக் செய்யுங்கள்.
help-dashboard-title = டாஷ்போர்டு
help-dashboard-line = எவ்வளவு, எவ்வளவு வேகமாக, எங்கிருந்து
help-dashboard-step-1 = பக்கப்பட்டியின் மேலிருந்து இதைத் திறங்கள் (Ctrl+0).
help-dashboard-step-2 = மொத்த முன்னேற்றம், கடந்த சில நிமிடங்களின் வேகம், நாள் வாரியாக அல்லது மணிநேர வாரியாக நீங்கள் பதிவிறக்கியவை ஆகியவற்றைப் பாருங்கள்.
help-extension-title = உலாவி நீட்டிப்பு
help-extension-line = உங்கள் உலாவியில் எந்த லிங்கையும் வலது கிளிக் செய்யுங்கள்
help-extension-step-1 = அமைப்புகள் > உலாவி என்பதில், உங்கள் உலாவிக்கு அருகில் உள்ள இணை என்பதை அழுத்துங்கள்.
help-extension-step-2 = ஒரு லிங்க், படம் அல்லது வீடியோவை வலது கிளிக் செய்து, Rustium Downloader மூலம் பதிவிறக்கு என்பதைத் தேர்ந்தெடுங்கள்.
help-extension-step-3 = ஓர் உலாவி வேலை செய்வது நின்றுவிட்டால், அங்கே மீண்டும் நிறுவு என்பதை அழுத்துங்கள்.
help-video-title = தளங்களிலிருந்து வீடியோக்கள்
help-video-line = YouTube, Instagram, Facebook, TikTok, X
help-video-step-1 = பக்கத்தின் லிங்கை நகலெடுத்து Rustium-இல் ஒட்டுங்கள்.
help-video-step-2 = ஒரு தரத்தைத் தேர்ந்தெடுங்கள், அல்லது ஆடியோ மட்டும். வழக்கமான தேர்வை அமைப்புகள் > வீடியோ தளங்கள் என்பதில் அமைக்கலாம்.
help-video-step-3 = பிளேலிஸ்ட் என்றால், உங்களுக்கு வேண்டிய வீடியோக்களைத் தேர்வுசெய்யுங்கள்.
help-keys-title = விசைப்பலகைக் குறுக்குவழிகள்
help-keys-line = எல்லா விசைகளும், அவற்றை எங்கே காணலாம் என்பதும்
help-keys-step-1 = ஒரு பட்டன் என்ன செய்யும், அதன் விசை எது என்பதைக் காண, அதன் மேல் சுட்டியை வையுங்கள்.
help-keys-step-2 = முழுப் பட்டியலுக்கு Ctrl+/ அழுத்துங்கள், அல்லது அமைப்புகள் > குறுக்குவழிகள் என்பதைத் திறந்து தேடுங்கள்.

## Settings > Updates

updates-line = புதிய பதிப்புகள் GitHub-இல் உள்ள Rustium Downloader வெளியீடுகளிலிருந்து வரும்
# Before the version number, such as "This version 0.1.0".
updates-this-version = இந்தப் பதிப்பு
updates-not-checked = இன்னும் சரிபார்க்கவில்லை
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = கடைசியாகச் சரிபார்த்தது: இன்று { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = கடைசியாகச் சரிபார்த்தது: { $date }
updates-checked-earlier = கடைசியாகச் சரிபார்த்தது: சில காலம் முன்பு
# While it asks GitHub.
updates-checking = சரிபார்க்கிறது
updates-latest = உங்களிடம் சமீபத்திய பதிப்பு உள்ளது
# { $version } is the new version, such as "0.2.0".
updates-newer = பதிப்பு { $version } வெளிவந்துள்ளது
# Button.
updates-get = பெறு
updates-get-tip = வெளியீட்டுப் பக்கத்தைத் திறக்கும்
# Button.
updates-check-now = இப்போது சரிபார்
updates-check-now-tip = சமீபத்திய பதிப்பை GitHub-இடம் கேள்
# Switch.
updates-automatic = தானாகச் சரிபார்
updates-automatic-note = Rustium Downloader தொடங்கும்போது நாளுக்கு ஒருமுறை. உங்களைப் பற்றி எதுவும் அனுப்பப்படாது
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = புதிய பதிப்பு வெளிவந்துள்ளது
# { $version } is the new version, such as "0.2.0".
updates-ready = பதிப்பு { $version } தயார். அமைப்புகள் > புதுப்பிப்புகள் என்பதில் உள்ளது.
# When a check fails.
updates-error-unreadable = Rustium-ஆல் படிக்க முடியாத பதிலை GitHub அனுப்பியது
updates-error-no-curl = சரிபார்க்க, இந்தக் கணினியில் curl இல்லை
updates-error-none-published = இன்னும் எந்த வெளியீடும் இல்லை
updates-error-unreachable = Rustium-ஆல் GitHub-ஐ அணுக முடியவில்லை. இணைப்பைச் சரிபார்த்து மீண்டும் முயலுங்கள்

## Settings > About

about-tagline = Mac, Windows-க்கான இலவச, ஓப்பன் சோர்ஸ் பதிவிறக்க மேலாளர், Rust-இல் உருவாக்கப்பட்டது
# Card title.
about-this-build = இந்தப் பில்ட்
about-version = பதிப்பு
# The day this copy was built.
about-built = உருவாக்கிய நாள்
about-commit = கமிட்
# When the build has no commit.
about-not-recorded = பதிவாகவில்லை
about-licence = உரிமம்
about-licence-note = பயன்படுத்த, மாற்ற, விநியோகிக்க இலவசம்
about-open-source = ஓப்பன் சோர்ஸ் பகுதிகள்
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } தொகுப்பு, அதன் சொந்த உரிமத்தின் கீழ்
       *[other] { $count } தொகுப்புகள், ஒவ்வொன்றும் அதன் சொந்த உரிமத்தின் கீழ்
    }
# Buttons that open and close the list of open-source parts.
about-show = காட்டு
about-hide = மறை
about-notices-tip = மூன்றாம் தரப்பு அறிவிப்புகள்
# Card title.
about-find-us = எங்களைக் கண்டறிய
about-website = இணையதளம்
about-source = மூலக் குறியீடும் சிக்கல்களும்
# Label beside "Rustium Browser".
about-coming-soon = விரைவில்
about-browser-note = இந்தக் குடும்பத்தின் அடுத்த ஆப்ஸ். rustium.app தளத்தில் தொடர்ந்து பாருங்கள்.
about-support-title = Rustium-ஐ ஆதரியுங்கள்
about-support-note = Rustium Downloader இலவசம். உங்கள் நன்கொடை அதை அப்படியே வைத்திருக்க உதவும்
# Button.
about-support = ஆதரி

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = அடுத்து வருவது
about-coming-01 = வரிசைகளும் அட்டவணையும்: இரவில் தொடங்கு, குறித்த நேரத்தில் நிறுத்து, முடிந்ததும் கணினியை அணை
about-coming-02 = ஒரு பக்கத்தில் உள்ள எல்லா லிங்குகளையும் சேகரிக்கும் லிங்க் சேகரிப்பான்
about-coming-03 = முடிந்த கோப்பு முழுமையாக உள்ளதை உறுதிசெய்யும் செக்சம்கள்
about-coming-04 = நீங்கள் வேலை செய்யும்போது மேலேயே இருக்கும் ஒரு சிறிய சாளரம்
about-coming-05 = தளவாரியான விதிகள்: ஹெடர்கள், குக்கீகள், ப்ராக்ஸி
about-coming-06 = மற்ற பதிவிறக்க மேலாளர்களிலிருந்து உங்கள் பட்டியலைக் கொண்டுவருதல்
about-coming-07 = Mac-இலும் எல்லா நெட்வொர்க்குகளும் ஒரே நேரத்தில்
about-coming-08 = மேலும் பல மொழிகள்
about-coming-09 = ஸ்கிரிப்ட்களுக்கும் உதவியாளர்களுக்கும் கட்டளை வரி, உள்ளூர் API
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = சிறந்தது
prefs-quality-audio-only = ஆடியோ மட்டும்

## The speed test page.

speed-title = வேகச் சோதனை
speed-subtitle = உங்கள் நெட்வொர்க்குகளின் உண்மையான வேகம்
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = பிங்
speed-stage-download = பதிவிறக்கம்
speed-stage-upload = பதிவேற்றம்
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = மிக வேகமானது: { $name }
speed-choose-then-start = எப்படிச் சோதிப்பது என்று தேர்ந்தெடுத்து, தொடங்குங்கள்
speed-press-start = அளவிட, தொடங்கு என்பதை அழுத்துங்கள்
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = பதிவிறக்கங்களுக்கு { $speed }
speed-caption-uploads = பதிவேற்றங்களுக்கு { $speed }
speed-caption-idle = பிங், பதிவிறக்கம், பதிவேற்றம், ஒவ்வொரு நெட்வொர்க்காக
# Buttons and their tooltips.
speed-stop = நிறுத்து
speed-stop-tip = சோதனையை நிறுத்து
speed-start = தொடங்கு
speed-test-again = மீண்டும் சோதி
speed-start-tip = வேகச் சோதனையைத் தொடங்கு
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = மொபைல் டேட்டாவில் சோதிக்க, உங்கள் திட்டத்திலிருந்து { $mb } MB வரை செலவாகும்.
# The two ways to test, each a title with a line under it.
speed-mode-every = எல்லா நெட்வொர்க்குகளும்
speed-mode-every-sub = தனித்தனியாக, பிறகு ஒன்றாக
speed-mode-one = ஒரு நெட்வொர்க்
speed-mode-one-sub = எதுவென்று தேர்ந்தெடுங்கள்
# Title of the card for all networks at once.
speed-all-together = அனைத்தும் ஒன்றாக
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = வேகமான தனி நெட்வொர்க்கை விட
speed-failed = இந்த நெட்வொர்க்கில் வேகச் சோதனை சர்வரை அணுக முடியவில்லை
# Labels over each figure in a network's card.
speed-result-download = பதிவிறக்கம்
speed-result-upload = பதிவேற்றம்
speed-result-ping = பிங்
speed-result-for-downloads = பதிவிறக்கங்களுக்கு
# In place of a figure that is not there yet.
speed-measuring = அளவிடுகிறது
speed-not-measured = அளவிடவில்லை
speed-waiting = காத்திருக்கிறது
# Button that makes the share picture, and its tooltip.
speed-share = முடிவைப் பகிர்
speed-share-tip = சமூக ஊடகத்துக்கான படத்தை உருவாக்கு: சேமிக்கப்பட்டு, ஒட்டுவதற்கு நகலெடுக்கப்படும்
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = { $folder }-இல் சேமித்து, நகலெடுக்கப்பட்டது
speed-show-in-folder = கோப்புறையில் காட்டு
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Cloudflare-இன் வேகச் சோதனை சர்வர்களுடன் அளவிடப்பட்டது. இப்போது இயங்கும் பதிவிறக்கங்களும் சோதனையுடன் அதே நெட்வொர்க்குகளைப் பயன்படுத்துகின்றன.
speed-footnote = Cloudflare-இன் வேகச் சோதனை சர்வர்களுடன் அளவிடப்பட்டது. முடிவுகள் கணினி, அதன் நெட்வொர்க்குகள், நாளின் நேரம் ஆகியவற்றைப் பொறுத்தது.

## The speed test's share picture: notifications once it is made.

picture-ready = உங்கள் வேகப் படம் தயார்
picture-copied = நகலும் எடுக்கப்பட்டது: போஸ்டிலோ சாட்டிலோ ஒட்டுங்கள்.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = நகலெடுக்க முடியவில்லை ({ $error }). பதிவிட, கோப்புறையிலிருந்து திறங்கள்.
picture-failed = படத்தை உருவாக்க முடியவில்லை

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = வேறொரு நிரல் கிளிப்போர்டைப் பயன்படுத்துகிறது
clip-not-cleared = கிளிப்போர்டை அழிக்க முடியவில்லை
clip-no-memory = படத்துக்குப் போதுமான நினைவகம் இல்லை
clip-not-taken = கிளிப்போர்டு படத்தை ஏற்கவில்லை

## The speed limits dialog.

limits-title = வேக வரம்புகள்
# In place of a file name when the limits are for everything.
limits-all-downloads = எல்லாப் பதிவிறக்கங்களும் சேர்த்து
limits-download = பதிவிறக்கம்
limits-upload = பதிவேற்றம்
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = வினாடிக்குக் கிலோபைட்டுகள்
limits-unit-mb-tip = வினாடிக்கு மெகாபைட்டுகள்
# { $note } is one of the three limits-note messages below.
limits-help = 0 என்றால் வரம்பு இல்லை. அம்புகள், மேல், கீழ் விசைகள் அல்லது மவுஸ் சக்கரத்தைப் பயன்படுத்துங்கள். { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = டொரன்டில் தேர்ந்தெடுக்கப் பிரிவுகள் இல்லை: அது கண்டறியும் ஒவ்வொரு பியரிடமிருந்தும், ஒரே நேரத்தில் 128 வரை, பகுதிகளைப் பெறும். இதன் வரம்புகள் { $least }-க்குக் கீழே போக முடியாது.
limits-note-web = இந்தப் பதிவிறக்கத்தின் எல்லா இணைப்புகளும் சேர்ந்து இந்த வரம்புக்குள் இருக்கும்.
limits-note-all = இணையப் பதிவிறக்கங்களும் டொரன்ட்களும் சேர்ந்து ஒரே பதிவிறக்க வரம்புக்குள் இருக்கும். பதிவேற்ற வரம்பு டொரன்ட்களுக்கானது; அவை பதிவிறக்கும்போதே தங்களிடம் உள்ளதைப் பதிவேற்றும்.
limits-connections = இணைப்புகள்
# Button: the app picks the number of connections.
limits-connections-auto = தானியங்கு
limits-connections-auto-tip = Rustium தேர்ந்தெடுக்கட்டும்
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] இந்தப் பதிவிறக்கத்திற்கு { $count } இணைப்பு
       *[other] இந்தப் பதிவிறக்கத்திற்கு { $count } இணைப்புகள்
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] ஒரே நேரத்தில் கோப்பு எத்தனை பகுதிகளாகப் பெறப்படும் என்பது இது. தானியங்கு, ஒவ்வொரு நெட்வொர்க்கிலும் { $count } பயன்படுத்தும்.
       *[other] ஒரே நேரத்தில் கோப்பு எத்தனை பகுதிகளாகப் பெறப்படும் என்பது இது. தானியங்கு, ஒவ்வொரு நெட்வொர்க்கிலும் { $count } பயன்படுத்தும்.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = வரம்பு இல்லை
limits-no-limit-tip = இரண்டு வரம்புகளையும் அழித்து, பிறகு பயன்படுத்து என்பதை அழுத்துங்கள்
# Buttons; each is also its own tooltip.
limits-cancel = ரத்துசெய்
limits-apply = பயன்படுத்து

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = உங்கள் டிவியில் Rustium
tv-open-address = உங்கள் டிவி, ஃபோன் அல்லது லேப்டாப்பின் உலாவியில் இந்த முகவரியைத் திறங்கள். அவை இந்தக் கணினி உள்ள அதே வைஃபையில் இருக்க வேண்டும்.
tv-files-shared =
    { $count ->
        [one] { $count } கோப்பு ஸ்ட்ரீம் ஆகிறது.
       *[other] { $count } கோப்புகள் ஸ்ட்ரீம் ஆகின்றன.
    }
tv-stop-sharing = ஸ்ட்ரீமிங்கை நிறுத்து
tv-stop-sharing-tip = உங்கள் வைஃபையில் ஸ்ட்ரீமிங்கை நிறுத்து
tv-choose-files = கோப்புகளைத் தேர்ந்தெடு
tv-choose-files-tip = ஸ்ட்ரீம் செய்ய வேண்டியதைத் தேர்ந்தெடு
# Button; also its own tooltip.
tv-done = முடிந்தது

## Watch on your TV or phone: the address of one shared file.

home-title = உங்கள் டிவி அல்லது ஃபோனில் பாருங்கள்
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = { $title } ஸ்லைடுஷோவாகப் பார்க்க, உங்கள் ஃபோனால் ஸ்கேன் செய்யுங்கள், அல்லது அதே வைஃபையில் உள்ள எந்த உலாவியிலும் இந்த முகவரியைத் திறங்கள்.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = “{ $title }” இயக்க, உங்கள் ஃபோனால் ஸ்கேன் செய்யுங்கள், அல்லது அதே வைஃபையில் உள்ள எந்த உலாவியிலும் இந்த முகவரியைத் திறங்கள்.
# { $title } is what plays, such as "4 files".
home-scan-in-order = { $title } தேர்ந்தெடுத்த வரிசையில் இயக்க, உங்கள் ஃபோனால் ஸ்கேன் செய்யுங்கள், அல்லது அதே வைஃபையில் உள்ள எந்த உலாவியிலும் இந்த முகவரியைத் திறங்கள்.
home-tvs = உங்கள் நெட்வொர்க்கில் உள்ள டிவிகள்
home-play-on-tv = டிவியில் இயக்கு
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = { $name }-இல் இயக்கு
home-play-started = சற்று நேரத்தில் டிவியில் தொடங்கும்.
home-play-failed = டிவி இதை ஏற்கவில்லை

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = இன்னும் எதுவும் தேர்ந்தெடுக்கப்படவில்லை
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } கோப்பு தேர்ந்தெடுக்கப்பட்டது, இந்த வரிசையில் இயங்கும்
       *[other] { $count } கோப்புகள் தேர்ந்தெடுக்கப்பட்டன, இந்த வரிசையில் இயங்கும்
    }
stream-selected-video = 1 வீடியோ தேர்ந்தெடுக்கப்பட்டது
stream-selected-song = 1 பாடல் தேர்ந்தெடுக்கப்பட்டது
stream-selected-file = 1 கோப்பு தேர்ந்தெடுக்கப்பட்டது
stream-selected-photos =
    { $count ->
        [one] { $count } படம் தேர்ந்தெடுக்கப்பட்டது
       *[other] { $count } படங்கள் தேர்ந்தெடுக்கப்பட்டன
    }
# The Stream button, with what it will stream.
stream-start = ஸ்ட்ரீம் செய்
stream-start-video = வீடியோவை ஸ்ட்ரீம் செய்
stream-start-song = பாடலை ஸ்ட்ரீம் செய்
stream-start-file = கோப்பை ஸ்ட்ரீம் செய்
stream-start-photos =
    { $count ->
        [one] { $count } படத்தை ஸ்ட்ரீம் செய்
       *[other] { $count } படங்களை ஸ்ட்ரீம் செய்
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] { $count } கோப்பை ஸ்ட்ரீம் செய்
       *[other] { $count } கோப்புகளை ஸ்ட்ரீம் செய்
    }
stream-start-tip = ஸ்ட்ரீமிங்கைத் தொடங்கு
stream-cancel = ரத்துசெய்
stream-cancel-tip = ஸ்ட்ரீம் பயன்முறையிலிருந்து வெளியேறு
# Notification titles.
stream-share-failed = ஸ்ட்ரீமிங்கைத் தொடங்க முடியவில்லை
# { $name } is a file name.
stream-share-file-failed = { $name }-ஐ ஸ்ட்ரீம் செய்ய முடியவில்லை
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } படம்
       *[other] { $count } படங்கள்
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } கோப்பு
       *[other] { $count } கோப்புகள்
    }

## The Add dialog's video part.

video-look-for = இந்தப் பக்கத்தில் வீடியோவைத் தேடு
video-look-for-tip = இந்தப் பக்கத்தில் பதிவிறக்கக்கூடிய வீடியோ உள்ளதா என்று yt-dlp-இடம் கேள்
video-looking = வீடியோவைத் தேடுகிறது
video-try-again = மீண்டும் முயல்
video-try-again-tip = லிங்கை மீண்டும் தேடு
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } வீடியோ
       *[other] { $count } வீடியோக்கள்
    }
video-live = நேரலை ஸ்ட்ரீம்களை இன்னும் பதிவிறக்க முடியாது.
video-needs-sign-in = இந்த வீடியோவுக்கு { $site } இல் உள்நுழைந்திருக்க வேண்டும். கீழே உள்நுழைவு பகுதியில் அதைப் பயன்படுத்தும் உலாவியைத் தேர்ந்தெடுத்து மீண்டும் முயலவும்.
video-setup-needed = வீடியோ பதிவிறக்கங்களுக்குச் சில இலவச உதவி நிரல்கள் (yt-dlp மற்றும் அதன் கருவிகள்) ஒருமுறை பதிவிறக்கப்பட வேண்டும்: { $size }. பயன்படுத்தும் முன் ஒவ்வொரு கோப்பும் சரிபார்க்கப்படும்.
video-setup-get = வீடியோ கருவிகளைப் பெறு
video-setup-tip = இப்போதே பதிவிறக்கி, ஒவ்வொரு கோப்பையும் வெளியிடப்பட்ட சரிபார்ப்புத் தொகையுடன் ஒப்பிடும்
video-setup-running = வீடியோ கருவிகளைப் பெறுகிறது
video-setup-progress = { $total } இல் { $done }
video-setup-starting = தொடங்குகிறது
video-setup-failed = வீடியோ கருவிகளை அமைக்க முடியவில்லை: { $reason }
video-setup-first = முதலில் வீடியோ கருவிகளைப் பெற்று, பிறகு வீடியோவைச் சேர்க்கவும்.
video-setup-first-title = முதலில் ஒரு படி
# Labels in front of each row of choices.
video-quality = தரம்
video-sound-only = ஒலி மட்டும்
video-subtitles = வசனங்கள்
video-sign-in = உள்நுழைவு
# The first quality button; the others are "1080p" and the like.
video-quality-best = சிறந்தது
video-quality-best-tip = கிடைக்கும் மிகச் சிறந்த படமும் ஒலியும்
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] அதிகபட்சம் { $count } வரி கொண்ட படம்
       *[other] அதிகபட்சம் { $count } வரிகள் கொண்ட படம்
    }
video-quality-unreachable-tip = இந்த வீடியோ இவ்வளவு தெளிவாக இல்லை
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = ffmpeg தேவை, அது இல்லை; ஒலி தளத்தில் உள்ளபடியே சேமிக்கப்படும்
video-mp3-tip = ஒலி மட்டும், mp3 கோப்பாக
video-m4a-tip = ஒலி மட்டும், m4a கோப்பாக (தரம் குறையாது)
# Subtitle choice: none.
video-subtitles-off = ஆஃப்
video-subtitles-off-tip = வசனங்கள் வேண்டாம்
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = தளத்தின் பேச்சு அறிதல் மூலம் உருவாக்கப்பட்டது
video-subtitles-file-tip = வீடியோ கோப்பிலேயே சேர்க்கப்படும்
# The subtitle choice for a playlist.
video-subtitles-english = ஆங்கிலம், இருந்தால்
# Sign-in choice: no browser.
video-sign-in-off = ஆஃப்
video-sign-in-tip = உள்நுழைய வேண்டிய வீடியோக்களுக்கு. அந்த உலாவியின் உள்நுழைவைப் பயன்படுத்தும், இந்தக் கணினியில் மட்டுமே படிக்கப்படும். நீங்கள் ஓர் உலாவியைத் தேர்ந்தெடுக்கும் வரை ஆஃப்.
# The playlist checklist.
video-select-all = அனைத்தையும் தேர்ந்தெடு
video-select-all-tip = பட்டியலில் உள்ள எல்லா வீடியோக்களையும் தேர்வுசெய் அல்லது தேர்வை நீக்கு
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $total } இல் { $count } தேர்ந்தெடுக்கப்பட்டது
       *[other] { $total } இல் { $count } தேர்ந்தெடுக்கப்பட்டன
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (பதிவிறக்க முடியாது)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = ஒரு நெட்வொர்க்
video-one-network-tip = வீடியோ தளங்கள் ஒவ்வொரு லிங்கையும் ஒரே ஒரு இணைய முகவரிக்கு மட்டுமே வழங்குகின்றன, அதனால் வீடியோ எல்லா நெட்வொர்க்குகளிலும் அல்ல, ஒரு நெட்வொர்க்கில் மட்டுமே பதிவிறக்கப்படும்.
video-no-ffmpeg = ffmpeg இல்லை: ஒற்றைக் கோப்பு வடிவங்கள் மட்டும்
video-ytdlp-checking = புதிய yt-dlp உள்ளதா எனச் சரிபார்க்கிறது
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp { $version }-க்குப் புதுப்பிக்கப்பட்டது
video-ytdlp-up-to-date = yt-dlp { $version }, புதுப்பித்த நிலையில் உள்ளது
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = புதுப்பிக்க முடியவில்லை: { $error }
video-check-update = புதுப்பிப்பைச் சரிபார்
video-update-tip = புதிய yt-dlp-ஐ இப்போதே தேடு. தளங்கள் அடிக்கடி மாறுவதால், நாளுக்கு ஒருமுறையும் தானாகச் சரிபார்க்கும்.
# Notifications: each title, then its text.
video-still-looking-title = இன்னும் தேடுகிறது
video-still-looking = வீடியோவைத் தேடும் வரை சற்றுக் காத்திருங்கள்.
video-cannot-download-title = அந்த வீடியோவைப் பதிவிறக்க முடியாது
video-nothing-chosen-title = எதுவும் தேர்ந்தெடுக்கப்படவில்லை
video-nothing-chosen = குறைந்தது ஒரு வீடியோவைத் தேர்வுசெய்யுங்கள்.
video-add-failed-title = ஒரு வீடியோவைச் சேர்க்க முடியவில்லை
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } வீடியோ லிங்க் விடுபட்டது
       *[other] { $count } வீடியோ லிங்குகள் விடுபட்டன
    }
video-links-left-out = ஒவ்வொன்றின் தரத்தையும் நீங்கள் தேர்ந்தெடுக்கும் வகையில், வீடியோ லிங்குகள் ஒவ்வொன்றாகத் திறக்கும்.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = உலாவிகள்
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = உலாவி நீட்டிப்பு, பதிவிறக்கங்களையும் வீடியோக்களையும் Rustium Downloader-க்குக் கொடுக்கும். ஓர் உலாவி சரிசெய்ய வேண்டும் எனக் காட்டினால், சரிசெய் என்பதை அழுத்துங்கள்.
integrations-no-browser = ஆதரிக்கப்படும் உலாவி எதுவும் இல்லை. Rustium, Chrome, Edge, Brave, Opera, Vivaldi, Firefox ஆகியவற்றுடன் வேலை செய்யும்.
integrations-get-extension = நீட்டிப்பைப் பெறு
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = { $browser }-க்கான நீட்டிப்புப் பக்கத்தைத் திற
integrations-repair = சரிசெய்
integrations-repair-tip = { $browser }-ஐ மீண்டும் அமைத்து, இணைப்பைச் சோதி
integrations-repaired-title = சரிசெய்யப்பட்டது
integrations-repaired = { $browser } இப்போது Rustium Downloader-ஐ அணுக முடிகிறது.
integrations-not-connected = { $browser } இன்னும் இணைக்கப்படவில்லை
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader-ஆல் தன்னையே கண்டறிய முடியவில்லை
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder விரைவுச் செயல்
integrations-shell-explorer = எக்ஸ்ப்ளோரர் வலது கிளிக் மெனு
integrations-shell-finder-repair-tip = Finder விரைவுச் செயலை மீண்டும் சேர்
integrations-shell-explorer-repair-tip = எக்ஸ்ப்ளோரர் வலது கிளிக் மெனுவில் மீண்டும் சேர்
integrations-shell-ready = தயார்
integrations-shell-not-added = சேர்க்கப்படவில்லை
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = ஒரு வீடியோ அல்லது பாடலை வலது கிளிக் செய்து, “{ $label }” என்பதைத் தேர்ந்தெடுங்கள்.
integrations-shell-added-title = சேர்க்கப்பட்டது
integrations-shell-added = ஸ்ட்ரீம் செய்ய, ஒரு வீடியோ அல்லது பாடலை வலது கிளிக் செய்யுங்கள்.
# { $error } is the reason, from the system.
integrations-shell-failed = மெனுவில் சேர்க்க முடியவில்லை ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = ஸ்ட்ரீம் செய்ய எதுவும் இல்லை
integrations-file-gone = அந்தக் கோப்பு இப்போது அங்கே இல்லை.
integrations-share-failed = ஸ்ட்ரீமிங்கைத் தொடங்க முடியவில்லை
# { $name } is a file name.
integrations-share-file-failed = { $name }-ஐ ஸ்ட்ரீம் செய்ய முடியவில்லை

## Updates: the button in the status bar.

update-restart = புதுப்பிக்க மீண்டும் தொடங்கு
# { $version } is a version such as "0.5.0".
update-ready-tip = பதிப்பு { $version } தயார்: நிறுவ மீண்டும் தொடங்குங்கள்
update-available = பதிப்பு { $version } வெளிவந்துள்ளது
update-available-tip = வெளியீட்டுப் பக்கத்தைத் திற

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = உங்கள் வேகத்தைப் பகிருங்கள்
# The two shapes of the picture, as on social apps.
picture-story = ஸ்டோரி
picture-square = சதுரம்
# Shown in place of the picture while it is drawn.
picture-making = படம் உருவாகிறது
picture-note = உங்கள் படங்கள் கோப்புறையில் சேமித்து நகலெடுக்கப்படும், போஸ்டில் ஒட்டத் தயார்.
# Button.
picture-save = சேமித்து நகலெடு
# Button.
picture-cancel = ரத்துசெய்
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = ஃபோன் (மொபைல் டேட்டா)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = வேகச் சோதனை
# Above the big figure when every network was measured together.
card-all-networks = எல்லா நெட்வொர்க்குகளும் ஒன்றாக
# Network names on the picture.
card-net-wifi = வைஃபை
card-net-ethernet = ஈதர்நெட்
card-net-phone = மொபைல் டேட்டா
card-net-other = நெட்வொர்க்
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = அனைத்தும் ஒன்றாக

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
ask-placeholder = ஆங்கிலத்தில் கட்டளையை உள்ளிடுங்கள், எ.கா. { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = பேச அழுத்துங்கள்  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = கேட்கிறது
# Shown beside the orb while spoken words are turned into text.
ask-thinking = யோசிக்கிறது

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = அனைத்தையும் இடைநிறுத்து
ask-cmd-resume-all = அனைத்தையும் தொடர்
ask-cmd-pause = இடைநிறுத்து: { $name }
ask-cmd-resume = தொடர்: { $name }
ask-cmd-cancel = ரத்துசெய்: { $name }
ask-cmd-finish-one = { $name } எப்போது முடியும்
ask-cmd-finish-all = எல்லாம் எப்போது முடியும்
ask-cmd-left = என்ன மீதம் உள்ளது
ask-cmd-download-copied = நான் நகலெடுத்ததைப் பதிவிறக்கு
ask-cmd-stream = டிவிக்கு ஸ்ட்ரீம் செய்: { $name }
ask-cmd-pick-stream = டிவி அல்லது ஃபோனில் பார்க்க வேண்டியதைத் தேர்ந்தெடு
ask-cmd-show-in-folder = கோப்புறையில் காட்டு: { $name }
ask-cmd-open-folder = பதிவிறக்கங்கள் கோப்புறையைத் திற
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = வேக வரம்பை { $speed } ஆக அமை
ask-cmd-no-limit = வேக வரம்பை அகற்று
ask-cmd-only-wifi = வைஃபையை மட்டும் பயன்படுத்து
ask-cmd-every-network = எல்லா நெட்வொர்க்குகளையும் பயன்படுத்து
ask-cmd-help = நான் என்ன சொல்லலாம்
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = அந்தப் பதிவிறக்கம்
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = பொருந்தும் கட்டளை இல்லை
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = பொருந்தும் கட்டளை இல்லை. "{ $first }" அல்லது "{ $second }" என்று முயலுங்கள்

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = "{ $words }" என்ற பதிவிறக்கம் பட்டியலில் இல்லை
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = வேகத்தையும் சொல்லுங்கள், எ.கா. "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = எதை ரத்துசெய்ய வேண்டும் என்று சொல்லுங்கள், எ.கா. "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = என்ன செய்வது என்று புரியவில்லை. "{ $first }" அல்லது "{ $second }" என்று முயலுங்கள்

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = அந்தப் பதிவிறக்கம் இப்போது பட்டியலில் இல்லை
ask-nothing-downloading = எதுவும் பதிவிறக்கப்படவில்லை
ask-paused-count =
    { $count ->
        [one] { $count } பதிவிறக்கம் இடைநிறுத்தப்பட்டது
       *[other] { $count } பதிவிறக்கங்கள் இடைநிறுத்தப்பட்டன
    }
ask-nothing-paused = எதுவும் இடைநிறுத்தப்படவில்லை
ask-resumed-count =
    { $count ->
        [one] { $count } பதிவிறக்கம் மீண்டும் தொடங்கியது
       *[other] { $count } பதிவிறக்கங்கள் மீண்டும் தொடங்கின
    }
ask-already-done = { $name } ஏற்கெனவே முடிந்துவிட்டது
ask-already-paused = { $name } ஏற்கெனவே இடைநிறுத்தப்பட்டுள்ளது
ask-already-downloading = { $name } ஏற்கெனவே பதிவிறக்கப்படுகிறது
ask-paused-one = இடைநிறுத்தப்பட்டது: { $name }
ask-resumed-one = மீண்டும் தொடங்கியது: { $name }
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } ஏற்கெனவே முடிந்துவிட்டது. அதன் மெனுவிலிருந்து அகற்றலாம்
ask-cancelled = ரத்துசெய்யப்பட்டது: { $name }
ask-finish-done = { $name } முடிந்துவிட்டது
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } முடிய இன்னும் சுமார் { $time } ஆகும்
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } இடைநிறுத்தப்பட்டுள்ளது, இன்னும் { $size } மீதம்
ask-finish-paused = { $name } இடைநிறுத்தப்பட்டுள்ளது
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } நின்றுவிட்டது: { $reason }
ask-finish-queued = { $name } தன் முறைக்குக் காத்திருக்கிறது
ask-finish-starting = { $name } தொடங்குகிறது, இன்னும் நேரம் தெரியவில்லை
# { $time } is a time from "About a time" below.
ask-all-finish-in = எல்லாம் முடிய இன்னும் சுமார் { $time } ஆகும்
ask-all-no-time =
    { $count ->
        [one] { $count } பதிவிறக்கம் நடக்கிறது, இன்னும் நேரம் தெரியவில்லை
       *[other] { $count } பதிவிறக்கங்கள் நடக்கின்றன, இன்னும் நேரம் தெரியவில்லை
    }
ask-nothing-left = எதுவும் மீதமில்லை. எல்லாம் முடிந்தது
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] { $count } பதிவிறக்கம் மீதம்
       *[other] { $count } பதிவிறக்கங்கள் மீதம்
    }
ask-left-size =
    { $count ->
        [one] { $count } பதிவிறக்கம் மீதம், இன்னும் { $size }
       *[other] { $count } பதிவிறக்கங்கள் மீதம், இன்னும் { $size }
    }
ask-left-time =
    { $count ->
        [one] { $count } பதிவிறக்கம் மீதம், சுமார் { $time }
       *[other] { $count } பதிவிறக்கங்கள் மீதம், சுமார் { $time }
    }
ask-left-size-time =
    { $count ->
        [one] { $count } பதிவிறக்கம் மீதம், இன்னும் { $size }, சுமார் { $time }
       *[other] { $count } பதிவிறக்கங்கள் மீதம், இன்னும் { $size }, சுமார் { $time }
    }
ask-no-link = கிளிப்போர்டில் பதிவிறக்க லிங்க் இல்லை
ask-bad-link = அந்த லிங்கைப் பதிவிறக்க முடியாது
ask-started-count =
    { $count ->
        [one] { $count } பதிவிறக்கம் தொடங்கியது
       *[other] { $count } பதிவிறக்கங்கள் தொடங்கின
    }
ask-still-downloading = { $name } இன்னும் பதிவிறக்கப்படுகிறது
ask-cant-play = { $name } டிவியில் இயங்காது
ask-streaming = ஸ்ட்ரீம் செய்கிறது: { $name }
ask-nothing-to-watch = பார்க்க இன்னும் எதுவும் முடியவில்லை
ask-pick-watch = பார்க்க வேண்டியதைத் தேர்ந்தெடுங்கள்
# The download's file was shown in its folder.
ask-showing = காட்டுகிறது: { $name }
ask-opened-folder = பதிவிறக்கங்கள் கோப்புறை திறக்கப்பட்டது
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = வேக வரம்பு { $speed }
ask-limit-off = வேக வரம்பு இல்லை
ask-no-wifi = இந்தக் கணினியில் வைஃபை நெட்வொர்க் இல்லை
ask-only-wifi-done = வைஃபை மட்டும் பயன்படுகிறது
# Every network was turned on, and the computer has only one.
ask-one-network = உங்கள் ஒரே நெட்வொர்க் பயன்படுகிறது
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] { $count } நெட்வொர்க்குகளும் பயன்படுகின்றன
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = "{ $first }", "{ $second }" அல்லது "{ $third }" என்று முயலுங்கள்

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = ஒரு நிமிடம்
ask-about-minutes =
    { $count ->
        [one] { $count } நிமிடம்
       *[other] { $count } நிமிடங்கள்
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = சரியாகக் கேட்கவில்லை. கோளத்தை அழுத்திப் பேசுங்கள்
# Words were heard but no command in them.
ask-heard-no-command = கட்டளை எதுவும் கேட்கவில்லை
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = { $name }-ஐ ரத்துசெய்ய { $key } அழுத்துங்கள்
ask-mic-off = கணினி அமைப்புகளில் Rustium-க்கான மைக்ரோஃபோன் அனுமதி ஆஃப் ஆக உள்ளது
ask-no-mic = மைக்ரோஃபோன் எதுவும் இல்லை
# { $error } is the reason, from the system, in English.
ask-hear-failed = கேட்க முடியவில்லை: { $error }
ask-voice-busy = குரல் மாடல் இப்போது வேறு வேலையில் உள்ளது
ask-voice-load-failed = குரல் மாடலை ஏற்ற முடியவில்லை

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Rustium-உடன் பேசுங்கள்
ask-offer-text = குரல் வசதி இந்தக் கணினியிலேயே இயங்கும். GitHub-இல் உள்ள sherpa-onnx திட்டத்திலிருந்து ஒரு சிறிய ஆங்கிலப் பேச்சு மாடலை ({ $size }, Moonshine Tiny, MIT உரிமம்) Rustium ஒருமுறை பெற்று, சரிபார்த்து, தன் சொந்தக் கோப்புறையில் வைக்கும். நீங்கள் சொல்வது ஒருபோதும் சேமிக்கப்படாது, எங்கும் அனுப்பப்படாது.
# Button. Two spaces before the size.
ask-offer-turn-on = குரலை ஆன் செய்  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = மீண்டும் முயல்  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = குரல் மாடலை ஒருமுறை பெறு
# Button that closes the card.
ask-offer-not-now = இப்போது வேண்டாம்
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = கட்டளைகளைத் தொடர்ந்து உள்ளிடு  { $key } பட்டியை மூடும்
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = குரலை ஆன் செய்  { $size }, இந்தக் கணினியிலேயே இருக்கும்
# Tooltip on that link.
ask-voice-on-tip = இணையம் இல்லாமலே, உங்கள் கட்டளைகளைப் பேசுங்கள்
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = பேச, கோளத்தை அல்லது { $keys } அழுத்துங்கள்
ask-voice-stop = பேசி முடித்ததும் கோளத்தை மீண்டும் அழுத்துங்கள்
# Link at the foot of the bar.
ask-voice-off = குரலை ஆஃப் செய்
# Tooltip on that link.
ask-voice-off-tip = குரல் மாடலை நீக்கு
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = குரல் மாடலைப் பெறுகிறது  { $percent }%
ask-voice-checking = குரல் மாடலைச் சரிபார்க்கிறது
# Beside the orb once the voice model is in place.
ask-voice-ready = குரல் தயார். கோளத்தை அழுத்திப் பேசுங்கள்
# After Turn voice off.
ask-voice-removed = குரல் ஆஃப். மாடல் நீக்கப்பட்டது

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } தேர்ந்தெடு
# { $key } is the Enter key's name.
ask-keys-run = { $key } இயக்கு
# { $key } is the Esc key's name.
ask-keys-close = { $key } மூடு
ask-keys-cancel = { $key } ரத்து

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = டேட்டா கோப்புறை இல்லை
ask-model-folder-failed = குரல் கோப்புறையை உருவாக்க முடியவில்லை: { $error }
ask-model-start-failed = பதிவிறக்கத்தைத் தொடங்க முடியவில்லை: { $error }
ask-model-unreachable = GitHub-ஐ அணுக முடியவில்லை: { $error }
ask-model-save-failed = குரல் மாடலைச் சேமிக்க முடியவில்லை: { $error }
ask-model-stopped = பதிவிறக்கம் நின்றுவிட்டது: { $error }
ask-model-too-big = குரல் மாடல் இருக்க வேண்டிய அளவை விடக் கோப்பு பெரியதாக இருந்தது
ask-model-bad-fingerprint = கோப்பு குரல் மாடலின் கைரேகையுடன் பொருந்தவில்லை, அதனால் நீக்கப்பட்டது
ask-model-unpack-failed = குரல் மாடலைப் பிரித்தெடுக்க முடியவில்லை: { $error }
ask-model-open-failed = குரல் மாடலைத் திறக்க முடியவில்லை: { $error }
ask-model-read-failed = குரல் மாடலைப் படிக்க முடியவில்லை: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = குரல் மாடலில் உள்ள { $file } தவறான அளவில் உள்ளது
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = குரல் மாடலில் உள்ள { $file } அதன் கைரேகையுடன் பொருந்தவில்லை
ask-model-missing-file = குரல் மாடலில் ஒரு கோப்பு இல்லை
ask-model-place-failed = குரல் மாடலை அதன் இடத்தில் வைக்க முடியவில்லை: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = இணைந்துள்ளது
handoff-state-add = நீட்டிப்பைச் சேர்
handoff-state-repair = சரிசெய்ய வேண்டும்
handoff-detail-cant-reach = { $browser }-ஆல் Rustium Downloader-ஐ அணுக முடியவில்லை: { $why }.
handoff-detail-version = நீட்டிப்பு { $version }, கடைசித் தொடர்பு: { $ago }.
handoff-detail-heard = கடைசித் தொடர்பு: { $ago }.
handoff-detail-still-added = கடைசித் தொடர்பு: { $ago }. நீட்டிப்பு இன்னும் { $browser }-இல் உள்ளதா?
handoff-detail-ready = Rustium Downloader { $browser }-க்குத் தயார். முடிக்க, நீட்டிப்பைச் சேருங்கள்.
handoff-ago-now = இப்போது
handoff-ago-minutes =
    { $count ->
        [one] { $count } நிமி. முன்பு
       *[other] { $count } நிமி. முன்பு
    }
handoff-ago-hours =
    { $count ->
        [one] { $count } ம.நே. முன்பு
       *[other] { $count } ம.நே. முன்பு
    }
handoff-ago-days =
    { $count ->
        [one] { $count } நாள் முன்பு
       *[other] { $count } நாட்கள் முன்பு
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = உங்கள் ஃபோன்
phone-menu-line = உங்கள் ஃபோனிலிருந்து இந்தக் கணினிக்கு லிங்குகளை அனுப்பி, அவை பதிவிறக்கப்படுவதைப் பாருங்கள்.
phone-none = இன்னும் எந்த ஃபோனும் இணைக்கப்படவில்லை.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = ஃபோனை இணை
phone-pair-another = இன்னொரு ஃபோனை இணை
phone-pair-tip = ஃபோனால் ஸ்கேன் செய்ய ஒரு குறியீட்டைக் காட்டு
phone-remove = அகற்று
phone-remove-tip = இந்த ஃபோனை அகற்று. லிங்குகளை அனுப்ப, இதை மீண்டும் இணைக்க வேண்டும்.
phone-where = ஃபோனில்: Rustium Downloader, அமைப்புகள், உங்கள் கணினி.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = கடைசிப் பயன்பாடு: சற்று முன்பு
phone-used-minutes =
    { $count ->
        [one] கடைசிப் பயன்பாடு: { $count } நிமி. முன்பு
       *[other] கடைசிப் பயன்பாடு: { $count } நிமி. முன்பு
    }
phone-used-hours =
    { $count ->
        [one] கடைசிப் பயன்பாடு: { $count } ம.நே. முன்பு
       *[other] கடைசிப் பயன்பாடு: { $count } ம.நே. முன்பு
    }
phone-used-days =
    { $count ->
        [one] கடைசிப் பயன்பாடு: நேற்று
       *[other] கடைசிப் பயன்பாடு: { $count } நாட்கள் முன்பு
    }
# The pairing screen.
phone-pair-title = உங்கள் ஃபோனை இணையுங்கள்
phone-pair-scan = உங்கள் ஃபோனில் Rustium Downloader-ஐத் திறந்து, அமைப்புகள், உங்கள் கணினி என்பதற்குச் சென்று, இந்தக் குறியீட்டை ஸ்கேன் செய்யுங்கள். ஃபோனின் கேமராவும் வேலை செய்யும்.
phone-pair-once = இந்தக் குறியீடு ஒருமுறை மட்டுமே, 10 நிமிடங்களுக்கு வேலை செய்யும். உங்கள் ஃபோனும் இந்தக் கணினியும் அதே வைஃபையில் இருக்க வேண்டும்.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = இந்த ஃபோனை நினைவில் வை
phone-remember-line = இல்லையெனில், Rustium Downloader மூடப்படும்போது இந்தக் கணினி ஃபோனை மறந்துவிடும்.
# Under a phone paired without that tick.
phone-session = Rustium Downloader மூடப்படும்போது மறக்கப்படும்
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = நீங்கள் நம்பும் வீட்டு நெட்வொர்க்கிற்கு: உங்கள் சொந்த வைஃபையில் இந்த இணைப்பு மறைகுறியாக்கப்படவில்லை.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = { $phone } உடன் இணைக்கப்பட்டது
phone-paired-line = அதிலிருந்து நீங்கள் அனுப்பும் லிங்குகள் இங்கே பதிவிறக்கத் தொடங்கும்.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = { $phone }-இலிருந்து
phone-no-network = இந்தக் கணினி வீட்டு நெட்வொர்க்கில் இல்லை. உங்கள் ஃபோன் உள்ள அதே வைஃபையுடன் இதை இணையுங்கள்.
# { $error } is the computer's own reason, in English.
phone-link-failed = ஃபோன்களுக்கான இணைப்பைத் தொடங்க முடியவில்லை: { $error }
phone-no-data-folder = Rustium Downloader-ஆல் அதன் டேட்டா கோப்புறையைக் கண்டறிய முடியவில்லை.
