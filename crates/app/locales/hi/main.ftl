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
time-seconds = { $s } सेकंड
time-minutes = { $m } मिनट
time-minutes-seconds = { $m } मि॰ { $s } से॰
time-hours = { $h } घं॰
time-hours-minutes = { $h } घं॰ { $m } मि॰
# "12.4 MB of 340 MB"
format-progress = { $total } में से { $done }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = रवि
weekday-mon = सोम
weekday-tue = मंगल
weekday-wed = बुध
weekday-thu = गुरु
weekday-fri = शुक्र
weekday-sat = शनि
month-1 = जन॰
month-2 = फ़र॰
month-3 = मार्च
month-4 = अप्रैल
month-5 = मई
month-6 = जून
month-7 = जुल॰
month-8 = अग॰
month-9 = सित॰
month-10 = अक्तू॰
month-11 = नव॰
month-12 = दिस॰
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
settings-language-system = कंप्यूटर की भाषा ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = स्पीड सीमा
status-speed-limits-tip = तय करें कि सब कुछ कितनी तेज़ी से डाउनलोड और अपलोड हो
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = सीमा ↓ { $down }
status-limit-up = सीमा ↑ { $up }
status-limit-both = सीमा ↓ { $down }  ↑ { $up }
status-no-network = कोई इंटरनेट कनेक्शन नहीं मिला

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = लिंक जोड़ें
shortcut-paste-link = लिंक चिपकाएं
shortcut-open-torrent = .torrent फ़ाइल खोलें
shortcut-pause-all = सभी रोकें
shortcut-resume-all = सभी फिर से शुरू करें
shortcut-speed-limits = स्पीड सीमा
shortcut-stream-mode = टीवी या फ़ोन पर देखें
# Opens the command bar where you type or say what you want.
shortcut-ask = बस पूछें
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = रोकें या फिर से शुरू करें
shortcut-open = खोलें
shortcut-reveal = फ़ोल्डर में दिखाएं
shortcut-remove = सूची से हटाएं
shortcut-stream = टीवी या फ़ोन पर स्ट्रीम करें
# Tabs of the details panel.
shortcut-tab-overview = जानकारी: सारांश
shortcut-tab-flow = जानकारी: फ़्लो
shortcut-tab-files = जानकारी: फ़ाइलें
shortcut-tab-trackers = जानकारी: ट्रैकर
shortcut-dashboard = डैशबोर्ड
shortcut-speed-test = स्पीड टेस्ट
shortcut-all = सभी डाउनलोड
shortcut-active = डाउनलोड हो रहे
shortcut-completed = पूरे हुए
shortcut-videos = वीडियो
shortcut-music = म्यूज़िक
shortcut-documents = दस्तावेज़
shortcut-archives = आर्काइव
shortcut-programs = प्रोग्राम
shortcut-images = फ़ोटो
shortcut-search = खोजें
# The time range of the dashboard's charts.
shortcut-range-24h = डैशबोर्ड: पिछले 24 घंटे
shortcut-range-7d = डैशबोर्ड: पिछले 7 दिन
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = नेटवर्क 1 चालू या बंद
shortcut-network-2 = नेटवर्क 2 चालू या बंद
shortcut-network-3 = नेटवर्क 3 चालू या बंद
shortcut-network-4 = नेटवर्क 4 चालू या बंद
shortcut-network-5 = नेटवर्क 5 चालू या बंद
# The Esc key.
shortcut-back = जानकारी बंद करें, स्ट्रीम मोड या टूर से बाहर निकलें
# Switches between the light and the dark look.
shortcut-theme = हल्की या काली थीम
shortcut-settings = सेटिंग
shortcut-shortcuts = कीबोर्ड शॉर्टकट
shortcut-tour = टूर देखें
shortcut-close-settings = सेटिंग बंद करें
shortcut-mac-hide = Rustium Downloader छिपाएं (Mac)
shortcut-mac-quit = Rustium Downloader से बाहर निकलें (Mac)
shortcut-win-minimise = विंडो छोटी करें
shortcut-win-maximise = विंडो बड़ी करें
shortcut-win-close = विंडो बंद करें
shortcut-confirm = डायलॉग की पुष्टि करें
shortcut-cancel = डायलॉग रद्द करें
shortcut-tour-next = टूर: आगे
shortcut-tour-back = टूर: पीछे
shortcut-start-stream = स्ट्रीम मोड: स्ट्रीमिंग शुरू करें

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = डाउनलोड
# Shortcuts that act on one download.
shortcut-group-selected = पॉइंटर के नीचे वाला या आपका चुना हुआ डाउनलोड
shortcut-group-view = नेविगेशन
shortcut-group-window = विंडो और ऐप
shortcut-group-dialogs = डायलॉग, टूर और स्ट्रीम मोड

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = कीबोर्ड शॉर्टकट
# Placeholder in the sheet's search field.
sheet-search-placeholder = शॉर्टकट खोजें
# Shown when the search finds nothing.
sheet-no-match = इससे मेल खाता कोई शॉर्टकट नहीं
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = सभी कुंजियां एक जगह। किसी बटन की कुंजी देखने के लिए उस पर पॉइंटर रखें
# The same line on a Mac.
sheet-page-note-mac = सभी कुंजियां एक जगह। ⌘ Command कुंजी है
# Button that opens the sheet over the main window.
sheet-page-open = सूची खोलें
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = यह सूची मुख्य विंडो के ऊपर दिखाता है  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = अपडेट देखें…
menu-hide-app = Rustium Downloader छिपाएं
menu-hide-others = अन्य छिपाएं
menu-show-all = सभी दिखाएं
menu-quit = Rustium Downloader से बाहर निकलें

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = डाउनलोड खोजें
# Placeholder in the link field of the Add dialog.
app-link-placeholder = वेब या Magnet लिंक चिपकाएं
# Notification title; the reason comes below it.
app-link-failed-title = यह लिंक डाउनलोड नहीं हो सकता
# Notification when the last network that is on is switched off.
app-only-network-title = यह आपका इकलौता नेटवर्क है
app-only-network = डाउनलोड के लिए Rustium Downloader को कम से कम एक नेटवर्क चाहिए।
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = क्लिपबोर्ड पर कोई लिंक नहीं है
app-no-link = डाउनलोड लिंक कॉपी करें, फिर यहां Ctrl+V दबाएं।
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = यहां स्ट्रीम करने को कुछ नहीं है
app-cannot-stream = सिर्फ़ पूरे हो चुके वीडियो, गाने और फ़ोटो स्ट्रीम हो सकते हैं।

## Sidebar rows and the list's title for each view.

filter-all = सभी डाउनलोड
filter-active = डाउनलोड हो रहे
filter-completed = पूरे हुए

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = वीडियो
kind-music = म्यूज़िक
kind-documents = दस्तावेज़
kind-archives = आर्काइव
kind-programs = प्रोग्राम
kind-images = फ़ोटो
kind-other = अन्य

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = हल्की थीम
# Tooltip of the same button in the light look.
toolbar-dark-appearance = काली थीम
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = स्ट्रीम के लिए चुनना बंद करें
toolbar-tv-sharing = आपके वाई-फ़ाई पर स्ट्रीमिंग चालू है। पता देखने के लिए क्लिक करें
toolbar-tv-choose = चुनें कि टीवी या फ़ोन पर क्या देखना है
toolbar-stream = स्ट्रीम

## Sidebar.

# Group headings.
sidebar-library = लाइब्रेरी
sidebar-kinds = प्रकार
sidebar-networks = नेटवर्क
sidebar-dashboard = डैशबोर्ड
sidebar-speed-test = स्पीड टेस्ट
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = डाउनलोड के लिए { $name } इस्तेमाल करें

## The download list.

# Title of the list in stream mode.
list-stream-title = चुनें कि क्या स्ट्रीम करना है
# Line under the title in stream mode.
list-stream-order-hint = टीवी या फ़ोन पर जो चलाना है, उसे उसी क्रम में चुनें जिसमें चलाना है। हटाने के लिए फिर से क्लिक करें।
# Line under the title before anything was added.
list-ready = जब आप चाहें, तैयार
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } आइटम
       *[other] { $count } आइटम
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $count } डाउनलोड हो रहा, { $speed }
       *[other] { $count } डाउनलोड हो रहे, { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = अभी कोई डाउनलोड नहीं
list-empty = कहीं भी लिंक कॉपी करके Ctrl+V दबाएं, या खुद जोड़ें।
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = यहां कुछ नहीं है
list-empty-filtered = इस तरह के डाउनलोड यहां दिखेंगे।
# Empty list in stream mode.
list-empty-stream-title = यहां स्ट्रीम करने को कुछ नहीं है
list-empty-stream = पूरे हो चुके वीडियो, गाने और फ़ोटो स्ट्रीम हो सकते हैं। वे यहां दिखेंगे।
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = लिंक चिपकाएं
list-add-link = लिंक जोड़ें
list-open-torrent = .torrent खोलें
# Tooltip of the Open .torrent button.
list-open-torrent-tip = .torrent फ़ाइल खोलें

## One download in the list.

# Badges next to the name.
row-paused = रुका हुआ
row-queued = इंतज़ार में
row-failed = नहीं हो सका
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] { $count } नेटवर्क से
       *[other] { $count } नेटवर्क से
    }
row-torrent-details = टॉरेंट की जानकारी ले रहा है
row-video-details = वीडियो की जानकारी ले रहा है
row-video-needs-sign-in = साइन इन ज़रूरी: डाउनलोड जोड़ें में साइन इन के नीचे अपना ब्राउज़र चुनें, फिर से कोशिश करें
row-connecting = कनेक्ट हो रहा है
row-checking = डिस्क पर फ़ाइलों की जांच हो रही है
row-finding-peers = पीयर ढूंढ रहा है
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } पीयर
       *[other] { $count } पीयर
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } बाकी
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = सीमा { $limit }
# Button for a finished file (its tooltip says the same).
row-open = खोलें
# Tooltips of the row's small buttons.
row-reveal-tip = फ़ोल्डर में दिखाएं
row-resume-tip = फिर से शुरू करें
row-retry-tip = फिर से कोशिश करें
row-pause-tip = रोकें
row-remove-tip = सूची से हटाएं (फ़ाइल रहेगी)

## A download's right-click menu.

rowmenu-open = खोलें
rowmenu-pause = रोकें
rowmenu-resume = फिर से शुरू करें
# Resume for a download that failed.
rowmenu-retry = फिर से कोशिश करें
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = अभी शुरू करें
rowmenu-reconnect = पीयर से फिर से जुड़ें
# Checks a torrent's files on disk again.
rowmenu-recheck = दोबारा जांचें
# Submenus for this download's own speed limits.
rowmenu-download-limit = डाउनलोड सीमा
rowmenu-upload-limit = अपलोड सीमा
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = डाउनलोड सीमा: { $limit }
rowmenu-upload-limit-set = अपलोड सीमा: { $limit }
rowmenu-no-limit = कोई सीमा नहीं
# Opens the speed limits dialog for this download.
rowmenu-set-number = संख्या सेट करें...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = कनेक्शन
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = कनेक्शन: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] ऑटो (हर नेटवर्क पर { $count })
       *[other] ऑटो (हर नेटवर्क पर { $count })
    }
rowmenu-reveal = फ़ोल्डर में दिखाएं
rowmenu-copy-link = लिंक कॉपी करें
rowmenu-copy-magnet = Magnet लिंक कॉपी करें
# Opens the details panel.
rowmenu-details = जानकारी
rowmenu-remove-from-list = सूची से हटाएं
rowmenu-remove-delete = हटाएं और फ़ाइल मिटाएं
# Takes an unfinished download off the list.
rowmenu-remove = हटाएं
# Notification after Copy link.
rowmenu-link-copied = लिंक क्लिपबोर्ड पर कॉपी हो गया।

## The dialog that asks before a finished file is deleted.

remove-title = यह फ़ाइल मिटाएं?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" इस कंप्यूटर से मिट जाएगी और सूची से हट जाएगी। इसे वापस नहीं लाया जा सकता।
# Button that closes the dialog (its tooltip says the same).
remove-keep = फ़ाइल रखें
# Button that deletes the file.
remove-delete = मिटाएं
remove-delete-tip = फ़ाइल मिटाएं

## The Add link dialog.

add-title = डाउनलोड जोड़ें
# Note under the link field.
add-help = वेब लिंक आपके सभी जुड़े हुए नेटवर्क में बंटकर डाउनलोड होते हैं। Magnet लिंक और .torrent फ़ाइलें टॉरेंट के रूप में डाउनलोड होती हैं। आप .torrent फ़ाइलें खींचकर विंडो पर भी छोड़ सकते हैं।
# The same note in editions that download from video sites.
add-help-video = वेब लिंक आपके सभी जुड़े हुए नेटवर्क में बंटकर डाउनलोड होते हैं। YouTube, Instagram, TikTok और दूसरी वीडियो साइटों के लिंक के विकल्प यहां दिखते हैं। Magnet लिंक और .torrent फ़ाइलें टॉरेंट के रूप में डाउनलोड होती हैं।
# Button.
add-open-torrent = .torrent फ़ाइल खोलें
add-open-torrent-tip = इस कंप्यूटर पर .torrent फ़ाइलें चुनें
# Buttons (each tooltip says the same).
add-cancel = रद्द करें
add-download = डाउनलोड करें

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = खोलें
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name } डाउनलोड नहीं किया जा सकता
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] यह .torrent फ़ाइल नहीं है
       *[other] कुछ फ़ाइलें .torrent फ़ाइलें नहीं हैं
    }
torrent-not-torrent = यहां सिर्फ़ .torrent फ़ाइलें खुलती हैं। वेब या Magnet लिंक के लिए "लिंक जोड़ें" इस्तेमाल करें।

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = छोटा करें
window-maximise = बड़ा करें
window-restore = पहले जैसा करें
window-close = बंद करें

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $total } में से { $step }
tour-welcome-title = Rustium Downloader में आपका स्वागत है
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = आइए, एक झलक देखें। इसमें करीब एक मिनट लगता है, और आप इसे ? बटन से कभी भी दोबारा देख सकते हैं।
tour-add-title = डाउनलोड जोड़ें
tour-add = यहां वेब लिंक या Magnet लिंक चिपकाएं, या यहीं से .torrent फ़ाइल खोलें। इसके शॉर्टकट Ctrl+N और Ctrl+O हैं, और आप .torrent फ़ाइलें खींचकर विंडो पर भी छोड़ सकते हैं।
tour-pause-title = सब कुछ रोकें या फिर से शुरू करें
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = पीला बटन हर डाउनलोड रोक देता है। हरा बटन सबको वहीं से फिर शुरू कर देता है, जहां वे रुके थे।
tour-tv-title = अपने टीवी या फ़ोन पर देखें
tour-tv = "टीवी" दबाएं, सूची में एक वीडियो या 20 तक फ़ोटो चुनें, फिर अपने फ़ोन से QR कोड स्कैन करें या अपने टीवी के ब्राउज़र में पता खोलें।
tour-search-title = डाउनलोड ढूंढें
tour-search = सूची छांटने के लिए नाम का कोई हिस्सा लिखें। Ctrl+F से सीधे यहां आएं।
tour-sidebar-title = अपने डाउनलोड देखें
tour-sidebar = देखें कि क्या डाउनलोड हो रहा है या पूरा हो चुका है, या सिर्फ़ अपने वीडियो, म्यूज़िक, फ़ोटो और बाकी चीज़ें। सबसे नीचे आपके नेटवर्क हैं: Rustium Downloader एक वेब डाउनलोड को उन सभी में बांट सकता है, और आप किसी एक को बंद कर सकते हैं।
tour-details-title = डाउनलोड की जानकारी
tour-details = किसी भी डाउनलोड पर क्लिक करके उसके हिस्सों का नक्शा, स्पीड, पीयर और फ़ाइलें देखें।
tour-replay-title = यह टूर दोबारा देखें
tour-replay = यह टूर फिर से देखने के लिए कभी भी ? दबाएं। Rustium Downloader का मज़ा लें!
# Buttons on the cards (each tooltip says the same).
tour-start = टूर शुरू करें
tour-finish = खत्म करें
tour-next = आगे
tour-not-now = अभी नहीं
tour-skip = टूर छोड़ें
tour-back = पीछे

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = डैशबोर्ड
# Under the title while nothing downloads.
dash-summary-idle = अभी कुछ डाउनलोड नहीं हो रहा
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $count } डाउनलोड हो रहा, { $speed }
       *[other] { $count } डाउनलोड हो रहे, { $speed }
    }
# Button that opens the speed test.
dash-speed-test = स्पीड टेस्ट

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = कुल प्रोग्रेस
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } बाकी
dash-progress-working-out-size = साइज़ का हिसाब लगा रहा है
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = डेटा का इंतज़ार
dash-progress-all-finished = सब कुछ पूरा हो गया
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = डाउनलोड के लिए कुछ बाकी नहीं
dash-progress-nothing-running = कुछ नहीं चल रहा
# "it" is the glass ball.
dash-progress-start-hint = डाउनलोड शुरू करें

## Dashboard card: live speed.

dash-speed-title = स्पीड
# Under the title: what the chart covers.
dash-speed-span = पिछले 3 मिनट
# Above the live download and upload speeds.
dash-speed-download = डाउनलोड
dash-speed-upload = अपलोड

## Dashboard card: downloaded over time.

dash-history-title = समय के साथ डाउनलोड
# Buttons that pick what the chart covers.
dash-range-24h = 24 घंटे
dash-range-7d = 7 दिन
# Tooltips on those buttons.
dash-range-24h-tip = पिछले 24 घंटे
dash-range-7d-tip = पिछले 7 दिन
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = पिछले 24 घंटों में { $size }
dash-history-total-7d = पिछले 7 दिनों में { $size }

## Dashboard card: results (finished against failed or stuck).

dash-results-title = नतीजे
# Under the number of finished downloads.
dash-results-finished = पूरे हुए
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = रुके या फेल
dash-results-none-finished = अभी कुछ पूरा नहीं हुआ
dash-results-none-stuck = कुछ भी अटका नहीं है
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } पर ध्यान दें
       *[other] { $count } पर ध्यान दें
    }

## Dashboard card: downloaded and left.

dash-left-title = डाउनलोड हुआ और बाकी
# Under the amount on disk.
dash-left-downloaded = डाउनलोड हुआ
# Under the amount still to come.
dash-left-to-go = बाकी
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } बाकी
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } रुका हुआ
       *[other] { $count } रुके हुए
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = हर दिन जोड़े गए
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = टॉरेंट

## Dashboard card: the hours grid.

dash-busy-title = आप कब डाउनलोड करते हैं
dash-busy-note = ज़्यादा चमकीले घंटों में ज़्यादा डेटा आया

## Dashboard card: the 3D speed ridges.

dash-ridges-title = पिछले 10 मिनट की स्पीड
dash-ridges-empty = कुछ डाउनलोड होने पर यहां लहरें बनती हैं
dash-ridges-note = जितना ऊंचा, उस स्पीड पर उतना ज़्यादा समय

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = कहां से आया
dash-sources-empty = साइटें यहां दिखेंगी
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = टॉरेंट पीयर
dash-networks-title = नेटवर्क के हिसाब से
dash-networks-empty = कोई नेटवर्क नहीं मिला
dash-biggest-title = सबसे बड़े डाउनलोड

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = आज
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = { $time } में
tile-week = पिछले 7 दिन
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] { $count } दिन में
       *[other] { $count } दिनों में
    }
tile-average = औसत स्पीड
tile-average-note = आज, चलते समय
tile-peak = टॉप स्पीड
tile-peak-note = आज की सबसे तेज़
tile-time-left = बाकी समय
# Stands in for the number when there is none.
tile-none = कुछ नहीं
tile-left-idle = कुछ नहीं चल रहा
# { $count } downloads are running.
tile-left-running =
    { $count ->
        [one] { $count } चल रहा
       *[other] { $count } चल रहे
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } चल रहा
       *[other] { $running } चल रहे
    }, { $waiting ->
        [one] { $waiting } इंतज़ार में
       *[other] { $waiting } इंतज़ार में
    }
# Time saved by downloading each file over several connections at once.
tile-saved = अधिकतम बचत
tile-saved-note = टुकड़ों में बांटकर
tile-connections = कनेक्शन
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = हर एक { $speed }
tile-connections-none = कोई खुला नहीं
tile-peers = टॉरेंट पीयर
tile-peers-none = कोई टॉरेंट नहीं
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] { $count } टॉरेंट में
       *[other] { $count } टॉरेंट में
    }
tile-uploaded = आज अपलोड
tile-uploaded-note = टॉरेंट पीयर को
# Uploaded against downloaded, such as "0.25".
tile-ratio = वापस दिया
tile-ratio-note = हर 1 डाउनलोड पर
# The number is a time of day, such as "14:00".
tile-busiest = सबसे व्यस्त घंटा
# Under "None" when nothing was downloaded.
tile-busiest-none = 24 घंटों में
tile-added = आज जोड़े गए
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] सूची में { $count }
       *[other] सूची में { $count }
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = अभी
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } पहले
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = कुछ नहीं जोड़ा गया
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } डाउनलोड
       *[other] { $count } डाउनलोड
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = शुरू
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $time } पर { $speed }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = स्पीड का इतिहास
history-hint = ग्राफ़ के लिए किसी पर क्लिक करें
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = ज़्यादा से ज़्यादा { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = सबसे तेज़
# { $time } such as "4 min".
history-ran = { $time } चला

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = स्ट्रीम करें
details-stream-photos = फ़ोटो स्ट्रीम करें
details-stream-tip = वाई-फ़ाई से अपने टीवी या फ़ोन पर देखें
details-close-tip = जानकारी बंद करें
# Tabs.
details-tab-overview = सारांश
details-tab-flow = फ़्लो
details-tab-files = फ़ाइलें
details-tab-trackers = ट्रैकर
# The download's state, beside its name.
details-state-queued = बारी का इंतज़ार
details-state-connecting = कनेक्ट हो रहा है
details-state-downloading = डाउनलोड हो रहा है
details-state-paused = रुका हुआ
details-state-finished = पूरा हुआ
details-state-failed = गड़बड़ी से बंद हो गया
# Key under the strip that shows which parts of the file are done.
details-legend-done = पूरा
details-legend-arriving = अभी आ रहा
details-legend-missing = गायब
details-legend-not-yet = अभी नहीं
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $size } का { $count } हिस्सा
       *[other] { $size } के { $count } हिस्से
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] { $count } कनेक्शन में बंटा
       *[other] { $count } कनेक्शन में बंटा
    }
details-map-resumable = रोककर फिर शुरू कर सकते हैं
# Said in place of the strip.
details-map-no-size = सर्वर ने फ़ाइल का साइज़ नहीं बताया, इसलिए इसके हिस्सों का नक्शा नहीं है।
details-map-waiting = डेटा आना शुरू होते ही हिस्सों का नक्शा दिखेगा।
details-map-idle = यह डाउनलोड चलने पर हिस्सों का नक्शा दिखेगा।
# Labels over the numbers under the strip.
details-downloaded = डाउनलोड हुआ
details-download-speed = डाउनलोड स्पीड
details-upload-speed = अपलोड स्पीड
details-speed = स्पीड
details-time-left = बाकी समय
details-peers = पीयर
details-seeds = सीड
details-peers-found = मिले पीयर
details-uploaded = अपलोड हुआ
details-connections = कनेक्शन
details-networks = नेटवर्क
# The web server the file comes from.
details-server = सर्वर
details-resume = रोककर फिर शुरू करना
# When the download was added.
details-added = जोड़ा गया
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (सीमा { $limit })
details-checking = फ़ाइलों की जांच हो रही है
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } जुड़ा
       *[other] { $count } जुड़े
    }
# Under "Pause and resume".
details-supported = सपोर्ट है
details-not-supported = सपोर्ट नहीं है
# Under "Added".
details-added-now = अभी
details-added-minutes =
    { $count ->
        [one] { $count } मिनट पहले
       *[other] { $count } मिनट पहले
    }
details-added-hours =
    { $count ->
        [one] { $count } घंटा पहले
       *[other] { $count } घंटे पहले
    }
details-added-days =
    { $count ->
        [one] { $count } दिन पहले
       *[other] { $count } दिन पहले
    }
details-files-empty = फ़ाइलों की सूची दूसरे पीयर से टॉरेंट की जानकारी के साथ आती है।
details-trackers-empty = इस टॉरेंट में कोई ट्रैकर नहीं है, इसलिए Rustium Downloader DHT नेटवर्क से पीयर ढूंढता है।

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = नेटवर्क
flow-caption-connections = कनेक्शन
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] खुला
       *[other] खुले
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] इस्तेमाल हुआ
       *[other] इस्तेमाल हुए
    }
flow-caption-file = फ़ाइल
flow-caption-files = फ़ाइलें
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = कुल { $size }
flow-caption-peers = पीयर
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] जुड़ा
       *[other] जुड़े
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] ने डेटा भेजा
       *[other] ने डेटा भेजा
    }
flow-caption-pieces = हिस्से
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = कुल { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = कनेक्शन { $number }
flow-earlier-connections = पहले के कनेक्शन
flow-other-connections = दूसरे कनेक्शन
# Peers grouped together after the busiest few.
flow-other-peers = दूसरे पीयर
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] { $count } और फ़ाइल
       *[other] { $count } और फ़ाइलें
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = हिस्से
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = भेजा जा रहा है
flow-sent = भेजा गया
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } पीयर
       *[other] { $figure } · { $count } पीयर
    }
flow-nothing-received = अभी पीयर से कुछ नहीं मिला
flow-nothing-sent = अभी दूसरे पीयर को कुछ नहीं भेजा गया
# Said in place of the picture.
flow-empty-torrent = पीयर से डेटा आना शुरू होते ही फ़्लो दिखेगा।
flow-empty-web = डेटा आना शुरू होते ही फ़्लो दिखेगा।
flow-empty-video = वीडियो डाउनलोड एक ही नेटवर्क इस्तेमाल करते हैं, इसलिए दिखाने को कोई बंटवारा नहीं है।
flow-empty-idle = यह डाउनलोड चलने पर फ़्लो दिखता है।

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader सेटिंग
# The title at the top of the Settings window.
settings-title = सेटिंग
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = वर्शन { $version }
settings-section-general = सामान्य
settings-section-downloads = डाउनलोड
settings-section-networks = नेटवर्क
settings-section-browser = ब्राउज़र
settings-section-video-sites = वीडियो साइटें
settings-section-torrents = टॉरेंट
settings-section-sharing = टीवी और फ़ोन
settings-section-shortcuts = शॉर्टकट
settings-section-help = मदद और टूर
settings-section-updates = अपडेट
settings-section-about = परिचय
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = शॉर्टकट खोजें
# Row title, shared by the torrent port and the home sharing port.
settings-port = पोर्ट

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = बदलें
# Tooltip of the Change button.
settings-folder-change-tip = दूसरा फ़ोल्डर चुनें
# Tooltip of the folder icon button.
settings-folder-open-tip = यह फ़ोल्डर खोलें
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = फिर से मुख्य फ़ोल्डर इस्तेमाल करें
# Button in the system's folder picker.
settings-folder-pick = यह फ़ोल्डर इस्तेमाल करें

## Settings > General

settings-general-line = Rustium Downloader कैसे शुरू और बंद होता है, और आपको कैसे बताता रहता है
# Card title.
settings-general-starting = शुरू और बंद होना
# Switch on a Mac.
settings-general-start-mac = Mac के साथ शुरू करें
# Switch on Windows.
settings-general-start-computer = कंप्यूटर के साथ शुरू करें
settings-general-start-note = साइन इन करने पर बैकग्राउंड में चुपचाप खुलता है, ताकि डाउनलोड फिर से चलने लगें
settings-general-tray = बंद करने पर ट्रे में रहे
settings-general-tray-note = विंडो बंद करने पर भी ऐप और उसके डाउनलोड चलते रहते हैं
# Card title.
settings-general-notifications = सूचनाएं
settings-general-notify = डाउनलोड पूरा होने पर मुझे बताएं
settings-general-notify-note = विंडो के कोने में एक छोटी सूचना
settings-general-language = भाषा
settings-general-language-note = ऐप में दिखने वाले शब्द

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] डाउनलोड पूरा हुआ
       *[other] { $count } डाउनलोड पूरे हुए
    }

## Settings > Downloads

settings-downloads-line = पूरी हुई फ़ाइलें कहां सेव होती हैं और Rustium उन पर कितनी मेहनत करता है
# Card title.
settings-downloads-where = फ़ाइलें कहां जाती हैं
settings-downloads-main = मुख्य फ़ोल्डर
settings-downloads-main-note = सब कुछ यहीं आता है, जब तक उसके प्रकार का अपना फ़ोल्डर न हो
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = मुख्य फ़ोल्डर ही
# Card title.
settings-downloads-speed = स्पीड और मज़बूती
# How many downloads run at the same time.
settings-downloads-at-once = एक साथ डाउनलोड
settings-downloads-at-once-note = बाकी लाइन में अपनी बारी का इंतज़ार करते हैं
settings-downloads-connections = हर नेटवर्क पर कनेक्शन
settings-downloads-connections-note = हर वेब डाउनलोड हर चालू नेटवर्क पर इतने कनेक्शन खोलता है
settings-downloads-retries = दोबारा कोशिशें
settings-downloads-retries-note = टूटा कनेक्शन हार मानने से पहले कितनी बार फिर से कोशिश करता है
settings-downloads-apply-note = बदलाव तुरंत लागू होते हैं। चल रहे डाउनलोड कुछ ही सेकंड में कनेक्शन की नई संख्या अपना लेते हैं।

## Settings > Video sites (only in editions with video sites)

settings-video-line = YouTube, Instagram, Facebook, TikTok और X के लिंक के लिए
# Card title.
settings-video-saving = वीडियो सेव करना
settings-video-folder = फ़ोल्डर
settings-video-folder-own = साइटों के वीडियो यहां आते हैं
settings-video-folder-same = आपका वीडियो फ़ोल्डर ही
settings-video-quality = क्वालिटी
settings-video-quality-note = जब लिंक में कई क्वालिटी हों, तब यह इस्तेमाल होती है। किसी एक वीडियो के लिए आप फिर भी दूसरी चुन सकते हैं
settings-video-rights = सिर्फ़ वही डाउनलोड करें, जिसे रखने का आपको हक है। कुछ साइटों की शर्तें डाउनलोड की इजाज़त नहीं देतीं।

## Settings > Networks

settings-networks-line = Rustium एक फ़ाइल को आपके हर कनेक्शन से एक साथ ला सकता है
# Card title.
settings-networks-all = सभी नेटवर्क एक साथ
# Switch.
settings-networks-combine = नेटवर्क मिलाएं
settings-networks-combine-note = हर वेब डाउनलोड को वाई-फ़ाई, ईथरनेट और जुड़े हुए फ़ोन में एक साथ बांटता है
# Row title, before a choice of networks.
settings-networks-only = सिर्फ़ यह नेटवर्क
settings-networks-only-note = डाउनलोड सिर्फ़ इसी नेटवर्क से होते हैं
# Card title.
settings-networks-yours = आपके नेटवर्क
settings-networks-none = अभी कोई नेटवर्क नहीं मिला। डाउनलोड इस कंप्यूटर का सामान्य कनेक्शन इस्तेमाल करते हैं।
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } ट्रांसफ़र हुआ
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count } डाउनलोड चल रहा
       *[other] { $ip }  ·  { $count } डाउनलोड चल रहे
    }
settings-networks-last-on = आखिरी चालू नेटवर्क हमेशा चालू रहता है, ताकि डाउनलोड के लिए कोई रास्ता बना रहे। टॉरेंट कंप्यूटर का सामान्य रास्ता इस्तेमाल करते हैं।

## Settings > Browser

settings-browser-line = किसी भी लिंक पर राइट-क्लिक करें और "Rustium Downloader से डाउनलोड करें" चुनें
# Card title.
settings-browser-card = हर ब्राउज़र में एक्सटेंशन
# A browser's state.
settings-browser-connected = कनेक्ट है
settings-browser-not-connected = कनेक्ट नहीं है
settings-browser-not-installed = इस कंप्यूटर पर नहीं है
# The extension worked in this browser before and something broke since.
settings-browser-broken = काम नहीं कर रहा
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } अब Rustium Downloader तक नहीं पहुँच पा रहा है।
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = जल्द आ रहा है
settings-browser-firefox-note = Firefox सिर्फ़ वही ऐड-ऑन जोड़ता है जिन्हें Mozilla ने जांचा हो। हमारा ऐड-ऑन रास्ते में है।
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = कनेक्ट करें
settings-browser-connect-tip = { $browser } सेट करें और एक्सटेंशन जोड़ें
settings-browser-reinstall = फिर से इंस्टॉल करें
settings-browser-reinstall-tip = { $browser } को फिर से सेट करें और एक्सटेंशन दोबारा जोड़ें
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Chromium पर बना कोई दूसरा ब्राउज़र
settings-browser-other-note = एक्सटेंशन खुद जोड़ें। यह ज़्यादातर ऐसे ब्राउज़र में काम करता है।
settings-browser-get-file = एक्सटेंशन फ़ाइल पाएं
settings-browser-get-file-tip = एक्सटेंशन सेव करें और देखें कि इसे कैसे जोड़ें
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = फ़ाइलों पर राइट-क्लिक
# Button beside the right-click entry when it is missing.
settings-browser-add-again = फिर से जोड़ें
settings-browser-privacy = एक्सटेंशन लिंक सीधे इसी कंप्यूटर पर ऐप को देता है। यह कोई नेटवर्क पोर्ट नहीं खोलता और कहीं और कुछ नहीं भेजता।

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = { $browser } में एक्सटेंशन जोड़ें
ext-steps-title-other = अपने ब्राउज़र में एक्सटेंशन जोड़ें
ext-steps-open = { $browser } में { $page } खोलें।
ext-steps-open-other = अपने ब्राउज़र का एक्सटेंशन पेज खोलें। ज़्यादातर ब्राउज़र में यह { $page } होता है।
ext-steps-open-button = पेज खोलें
ext-steps-open-tip = { $browser } में { $page } खोलें
ext-steps-developer = "डेवलपर मोड" चालू करें।
ext-steps-load = "पैक नहीं किया गया एक्सटेंशन लोड करें" चुनें, फिर यह फ़ोल्डर चुनें:
ext-steps-show-folder = फ़ोल्डर दिखाएं
ext-steps-show-folder-tip = एक्सटेंशन वाला फ़ोल्डर खोलें
ext-steps-done = फिर यहां वापस आएं: एक्सटेंशन जुड़ते ही { $browser } के आगे "कनेक्ट है" दिखेगा।
ext-steps-done-other = फिर अपने ब्राउज़र में एक्सटेंशन के बटन पर क्लिक करें: Rustium Downloader तक पहुंचते ही उसमें "कनेक्ट है" दिखेगा।
ext-steps-github = यही एक्सटेंशन GitHub पर हर रिलीज़ के साथ आता है, उसके SHA-256 चेकसम के साथ।
ext-steps-github-button = रिलीज़ पेज
ext-steps-github-tip = GitHub पर रिलीज़ पेज खोलें
# { $error } is the computer's own reason, in English.
ext-save-failed = एक्सटेंशन सेव नहीं हो सका: { $error }
ext-open-failed = { $browser } नहीं खुल सका: { $error }

## Settings > Torrents

settings-torrents-line = Magnet लिंक और .torrent फ़ाइलें
# Card title.
settings-torrents-peers = पीयर ढूंढना
# Switch.
settings-torrents-incoming = पीयर को आपसे जुड़ने दें
settings-torrents-incoming-note = कम पीयर वाले टॉरेंट में मदद करता है। आपका कंप्यूटर नेटवर्क पर इसकी इजाज़त मांग सकता है
# Note under the port.
settings-torrents-later = Rustium Downloader के अगली बार शुरू होने पर लागू होगा
settings-torrents-dht = DHT
settings-torrents-dht-note = ट्रैकर के बिना पीयर ढूंढता है। Rustium Downloader के अगली बार शुरू होने पर लागू होगा
# Card title.
settings-torrents-seeding = पूरा होने के बाद अपलोड
settings-torrents-seeding-note = टॉरेंट पूरा होते ही Rustium उसके पीयर से अलग हो जाता है। ये सीमाएं अभी सेव हो जाती हैं और पूरा होने के बाद अपलोड की सुविधा आने पर लागू होंगी।
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = कितना वापस भेजने तक अपलोड करें
settings-torrents-ratio-none = तुरंत रोकें
settings-torrents-ratio-half = आधा
settings-torrents-ratio-all = पूरा
settings-torrents-ratio-twice = दोगुना
# Row title; the choices below are times.
settings-torrents-time = या ज़्यादा से ज़्यादा
settings-torrents-time-none = कोई सीमा नहीं
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } घंटा
       *[other] { $count } घंटे
    }

## Settings > TV and phone

settings-sharing-line = डाउनलोड की हुई चीज़ें उसी वाई-फ़ाई पर किसी भी ब्राउज़र में देखें
# Card title.
settings-sharing-home = घर पर स्ट्रीमिंग
settings-sharing-name = टीवी और फ़ोन पर दिखने वाला नाम
settings-sharing-name-note = इस कंप्यूटर का नाम इस्तेमाल करने के लिए खाली छोड़ें
settings-sharing-port-note = अगर यह पहले से इस्तेमाल में हो, तो Rustium अगले कुछ पोर्ट आज़माता है
settings-sharing-apply = बदलाव अगली बार स्ट्रीमिंग शुरू करने पर लागू होंगे।
# Card title.
settings-sharing-privacy = वाई-फ़ाई पर प्राइवेसी
settings-sharing-privacy-note = स्ट्रीमिंग चालू रहने पर उसी वाई-फ़ाई पर कोई भी व्यक्ति आपकी चुनी हुई फ़ाइलें खोल सकता है, सिर्फ़ वही। घर या दफ़्तर में ही स्ट्रीम करें, और सार्वजनिक वाई-फ़ाई पर स्ट्रीमिंग बंद कर दें। कुछ भी आपके नेटवर्क से बाहर नहीं जाता।

## Settings > Help and tour

settings-help-line = Rustium Downloader के हर हिस्से की छोटी गाइड
settings-help-tour = ऐप का टूर
settings-help-tour-note = मुख्य विंडो का हर हिस्सा, एक-एक करके दिखाता है
# Button.
settings-help-tour-button = टूर देखें
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = मुख्य विंडो की एक मिनट की सैर  { $key }
# Button above a guide.
settings-help-back = सभी गाइड
settings-help-back-tip = गाइड की सूची पर वापस जाएं
# Settings > Help: a card for when something goes wrong.
settings-help-report = कुछ गड़बड़ हुई?
settings-help-report-note = ऐप ने हाल में क्या किया, उसकी रिपोर्ट कॉपी करें और ईमेल या मैसेज में चिपकाएं। इसमें साइटें और स्पीड होती हैं, पूरे लिंक, फ़ाइलों के नाम या फ़ोल्डर कभी नहीं।
# Button.
settings-help-report-button = रिपोर्ट कॉपी करें
# The button's label for a moment after it is pressed.
settings-help-report-copied = कॉपी हो गया
# Tooltip of the button.
settings-help-report-tip = रिपोर्ट क्लिपबोर्ड पर रखता है। अपने आप कुछ नहीं भेजा जाता।

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = डाउनलोड जोड़ें
help-add-line = लिंक, चिपकाए गए लिंक और छोड़ी गई फ़ाइलें
help-add-step-1 = कहीं भी डाउनलोड लिंक कॉपी करें, फिर ऐप में Ctrl+V दबाएं। डाउनलोड तुरंत शुरू हो जाता है।
help-add-step-2 = या + टाइल (Ctrl+N) दबाएं, लिंक चिपकाएं और "डाउनलोड करें" दबाएं।
help-add-step-3 = .torrent फ़ाइलें खींचकर विंडो पर छोड़ें, या उन्हें Ctrl+O से खोलें।
help-add-step-4 = पूरी हुई फ़ाइलें आपके डाउनलोड फ़ोल्डर में जाती हैं। सेटिंग > डाउनलोड में हर प्रकार को उसका अपना फ़ोल्डर दिया जा सकता है।
help-pause-title = रोकें, फिर से शुरू करें और दोबारा कोशिश करें
help-pause-line = डाउनलोड वहीं से शुरू होते हैं, जहां रुके थे
help-pause-step-1 = किसी डाउनलोड को उसके रोकें बटन से रोकें, या पॉइंटर उस पर रखकर Ctrl+P दबाएं।
help-pause-step-2 = "सभी रोकें" (Ctrl+Shift+P) और "सभी फिर से शुरू करें" (Ctrl+Shift+R) टाइटल बार में हैं।
help-pause-step-3 = जो डाउनलोड नहीं हो सका, उसमें "फिर से कोशिश करें" बटन दिखता है। Rustium को कभी भी बंद करें: अधूरे डाउनलोड रुके हुए वापस आते हैं।
help-networks-title = सभी नेटवर्क एक साथ
help-networks-line = एक फ़ाइल पर वाई-फ़ाई, ईथरनेट और फ़ोन
help-networks-step-1 = दूसरा नेटवर्क जोड़ें: ईथरनेट, या USB टेदरिंग से अपना फ़ोन।
help-networks-step-2 = Rustium कुछ ही सेकंड में उसे ढूंढ लेता है और हर वेब डाउनलोड को सभी नेटवर्क में बांट देता है।
help-networks-step-3 = साइडबार में किसी नेटवर्क को बंद करें, या एक ही नेटवर्क इस्तेमाल करने के लिए सेटिंग > नेटवर्क में "नेटवर्क मिलाएं" बंद करें।
help-networks-step-4 = स्टेटस बार में हर नेटवर्क का रंग और स्पीड दिखती है।
help-tv-title = अपने टीवी या फ़ोन पर देखें
help-tv-line = पूरे हो चुके वीडियो, गाने और फ़ोटो स्ट्रीम करें
help-tv-step-1 = टीवी टाइल (Ctrl+T) दबाएं। सूची में वही दिखता है, जो स्ट्रीम हो सकता है।
help-tv-step-2 = एक वीडियो या गाना, या 20 तक फ़ोटो चुनें, और "स्ट्रीमिंग शुरू करें" दबाएं।
help-tv-step-3 = अपने फ़ोन से QR कोड स्कैन करें, या अपने टीवी के ब्राउज़र में पता खोलें। दोनों एक ही वाई-फ़ाई पर होने चाहिए।
help-tv-step-4 = स्ट्रीमिंग बंद करने के लिए टीवी टाइल फिर से दबाएं।
help-torrents-title = टॉरेंट
help-torrents-line = Magnet लिंक और .torrent फ़ाइलें
help-torrents-step-1 = Magnet लिंक किसी भी दूसरे लिंक की तरह चिपकाएं, या .torrent फ़ाइल खोलें।
help-torrents-step-2 = किसी टॉरेंट पर राइट-क्लिक करके उसके पीयर से फिर से जुड़ें, उसका डेटा दोबारा जांचें या उसे अभी शुरू करें।
help-torrents-step-3 = जानकारी पैनल में उसके पीयर, फ़ाइलें और ट्रैकर दिखते हैं।
help-limits-title = स्पीड सीमा
help-limits-line = बाकी कामों के लिए जगह छोड़ें
help-limits-step-1 = सभी डाउनलोड और अपलोड की सीमा तय करने के लिए स्टेटस बार में "स्पीड सीमा" (Ctrl+L) दबाएं।
help-limits-step-2 = किसी एक डाउनलोड पर राइट-क्लिक करके उसे अपनी अलग सीमा दें, या बदलें कि वह कितने कनेक्शन इस्तेमाल करे।
help-dashboard-title = डैशबोर्ड
help-dashboard-line = कितना, कितनी तेज़ी से और कहां से
help-dashboard-step-1 = इसे साइडबार में सबसे ऊपर से खोलें (Ctrl+0)।
help-dashboard-step-2 = कुल प्रोग्रेस, पिछले कुछ मिनटों की स्पीड, और दिन या घंटे के हिसाब से आपने क्या डाउनलोड किया, यह सब देखें।
help-extension-title = ब्राउज़र एक्सटेंशन
help-extension-line = अपने ब्राउज़र में किसी भी लिंक पर राइट-क्लिक करें
help-extension-step-1 = सेटिंग > ब्राउज़र में, अपने ब्राउज़र के आगे "कनेक्ट करें" दबाएं।
help-extension-step-2 = किसी लिंक, तस्वीर या वीडियो पर राइट-क्लिक करें और "Rustium Downloader से डाउनलोड करें" चुनें।
help-extension-step-3 = अगर कोई ब्राउज़र काम करना बंद कर दे, तो वहीं "फिर से इंस्टॉल करें" दबाएं।
help-video-title = साइटों से वीडियो
help-video-line = YouTube, Instagram, Facebook, TikTok और X
help-video-step-1 = पेज का लिंक कॉपी करें और उसे Rustium में चिपकाएं।
help-video-step-2 = कोई क्वालिटी चुनें, या सिर्फ़ ऑडियो। आम तौर पर क्या चुना जाए, यह सेटिंग > वीडियो साइटें में तय होता है।
help-video-step-3 = प्लेलिस्ट हो, तो अपनी पसंद के वीडियो चुनें।
help-keys-title = कीबोर्ड शॉर्टकट
help-keys-line = सभी कुंजियां, और वे कहां मिलेंगी
help-keys-step-1 = कोई बटन क्या करता है और उसकी कुंजी क्या है, यह देखने के लिए उस पर पॉइंटर रखें।
help-keys-step-2 = पूरी सूची के लिए Ctrl+/ दबाएं, या सेटिंग > शॉर्टकट खोलकर उसमें खोजें।

## Settings > Updates

updates-line = नए वर्शन GitHub पर Rustium Downloader की रिलीज़ से आते हैं
# Before the version number, such as "This version 0.1.0".
updates-this-version = यह वर्शन
updates-not-checked = अभी जांच नहीं हुई
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = आखिरी जांच आज { $time } पर
# { $date } is a short date, such as "18 Dec".
updates-checked-on = आखिरी जांच { $date } को
updates-checked-earlier = आखिरी जांच कुछ समय पहले
# While it asks GitHub.
updates-checking = जांच हो रही है
updates-latest = आपके पास सबसे नया वर्शन है
# { $version } is the new version, such as "0.2.0".
updates-newer = वर्शन { $version } आ गया है
# Button.
updates-get = पाएं
updates-get-tip = रिलीज़ पेज खोलता है
# Button.
updates-check-now = अभी जांचें
updates-check-now-tip = GitHub से सबसे नया वर्शन पूछें
# Switch.
updates-automatic = अपने आप जांचें
updates-automatic-note = Rustium Downloader शुरू होने पर दिन में एक बार। आपके बारे में कुछ नहीं भेजा जाता
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = नया वर्शन आ गया है
# { $version } is the new version, such as "0.2.0".
updates-ready = वर्शन { $version } तैयार है। सेटिंग में अपडेट देखें।
# When a check fails.
updates-error-unreadable = GitHub के जवाब को Rustium पढ़ नहीं सका
updates-error-no-curl = इस कंप्यूटर पर जांच के लिए curl नहीं है
updates-error-none-published = अभी कोई रिलीज़ नहीं आई है
updates-error-unreachable = Rustium, GitHub तक नहीं पहुंच सका। कनेक्शन जांचें और फिर से कोशिश करें

## Settings > About

about-tagline = Mac और Windows के लिए मुफ़्त, ओपन सोर्स डाउनलोड मैनेजर, Rust में बना
# Card title.
about-this-build = यह बिल्ड
about-version = वर्शन
# The day this copy was built.
about-built = बिल्ड की तारीख
about-commit = कमिट
# When the build has no commit.
about-not-recorded = दर्ज नहीं
about-licence = लाइसेंस
about-licence-note = इस्तेमाल करने, बदलने और बांटने के लिए मुफ़्त
about-open-source = ओपन सोर्स हिस्से
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } क्रेट, हर एक का अपना लाइसेंस
       *[other] { $count } क्रेट, हर एक का अपना लाइसेंस
    }
# Buttons that open and close the list of open-source parts.
about-show = दिखाएं
about-hide = छिपाएं
about-notices-tip = थर्ड-पार्टी नोटिस
# Card title.
about-find-us = हमें यहां ढूंढें
about-website = वेबसाइट
about-source = सोर्स कोड और समस्याएं
# Label beside "Rustium Browser".
about-coming-soon = जल्द आ रहा है
about-browser-note = इस परिवार का अगला ऐप। rustium.app पर साथ बने रहें।
about-support-title = Rustium को सपोर्ट करें
about-support-note = Rustium Downloader मुफ़्त है। आपका तोहफ़ा इसे मुफ़्त बनाए रखने में मदद करता है
# Button.
about-support = सपोर्ट करें

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = आगे क्या आ रहा है
about-coming-01 = कतारें और शेड्यूल: रात में शुरू करें, तय समय पर रोकें, पूरा होने पर कंप्यूटर बंद करें
about-coming-02 = लिंक ग्रैबर, जो किसी पेज के सभी लिंक इकट्ठा करे
about-coming-03 = चेकसम, जिनसे पता चले कि पूरी हुई फ़ाइल सही-सलामत है
about-coming-04 = एक छोटी विंडो, जो काम करते समय सबसे ऊपर रहे
about-coming-05 = हर साइट के लिए नियम: हेडर, कुकी और प्रॉक्सी
about-coming-06 = दूसरे डाउनलोड मैनेजर से अपनी सूची यहां लाएं
about-coming-07 = Mac पर सभी नेटवर्क एक साथ
about-coming-08 = और भाषाएं
about-coming-09 = स्क्रिप्ट और असिस्टेंट के लिए कमांड लाइन और लोकल API
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = सबसे अच्छी
prefs-quality-audio-only = सिर्फ़ ऑडियो

## The speed test page.

speed-title = स्पीड टेस्ट
speed-subtitle = आपके नेटवर्क असल में कितने तेज़ हैं
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = पिंग
speed-stage-download = डाउनलोड
speed-stage-upload = अपलोड
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = सबसे तेज़: { $name }
speed-choose-then-start = टेस्ट का तरीका चुनें, फिर शुरू करें
speed-press-start = मापने के लिए "शुरू करें" दबाएं
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = डाउनलोड के लिए { $speed }
speed-caption-uploads = अपलोड के लिए { $speed }
speed-caption-idle = पिंग, डाउनलोड और अपलोड, एक-एक नेटवर्क करके
# Buttons and their tooltips.
speed-stop = बंद करें
speed-stop-tip = टेस्ट बंद करें
speed-start = शुरू करें
speed-test-again = फिर से टेस्ट करें
speed-start-tip = स्पीड टेस्ट शुरू करें
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = मोबाइल डेटा के टेस्ट में आपके प्लान का { $mb } MB तक खर्च होता है।
# The two ways to test, each a title with a line under it.
speed-mode-every = हर नेटवर्क
speed-mode-every-sub = पहले अलग-अलग, फिर सब एक साथ
speed-mode-one = एक नेटवर्क
speed-mode-one-sub = कौन-सा, आप चुनें
# Title of the card for all networks at once.
speed-all-together = सब एक साथ
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = अकेले सबसे तेज़ नेटवर्क से
speed-failed = इस नेटवर्क पर स्पीड टेस्ट सर्वर तक नहीं पहुंच सका
# Labels over each figure in a network's card.
speed-result-download = डाउनलोड
speed-result-upload = अपलोड
speed-result-ping = पिंग
speed-result-for-downloads = डाउनलोड के लिए
# In place of a figure that is not there yet.
speed-measuring = माप रहा है
speed-not-measured = नहीं मापा गया
speed-waiting = इंतज़ार में
# Button that makes the share picture, and its tooltip.
speed-share = नतीजा शेयर करें
speed-share-tip = सोशल मीडिया के लिए तस्वीर बनाएं: सेव होगी और चिपकाने के लिए कॉपी भी
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = { $folder } में सेव और कॉपी हो गई
speed-show-in-folder = फ़ोल्डर में दिखाएं
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Cloudflare के स्पीड टेस्ट सर्वर से मापा गया। अभी चल रहे डाउनलोड भी टेस्ट के साथ इन्हीं नेटवर्क का इस्तेमाल कर रहे हैं।
speed-footnote = Cloudflare के स्पीड टेस्ट सर्वर से मापा गया। नतीजे कंप्यूटर, उसके नेटवर्क और दिन के समय पर निर्भर करते हैं।

## The speed test's share picture: notifications once it is made.

picture-ready = आपकी स्पीड की तस्वीर तैयार है
picture-copied = कॉपी भी हो गई: इसे किसी पोस्ट या चैट में चिपकाएं।
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = यह कॉपी नहीं हो सकी ({ $error })। पोस्ट करने के लिए इसे फ़ोल्डर से खोलें।
picture-failed = तस्वीर नहीं बन सकी

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = कोई दूसरा प्रोग्राम क्लिपबोर्ड इस्तेमाल कर रहा है
clip-not-cleared = क्लिपबोर्ड साफ़ नहीं हो सका
clip-no-memory = तस्वीर के लिए काफ़ी मेमोरी नहीं है
clip-not-taken = क्लिपबोर्ड ने तस्वीर नहीं ली

## The speed limits dialog.

limits-title = स्पीड सीमा
# In place of a file name when the limits are for everything.
limits-all-downloads = सभी डाउनलोड एक साथ
limits-download = डाउनलोड
limits-upload = अपलोड
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = किलोबाइट प्रति सेकंड
limits-unit-mb-tip = मेगाबाइट प्रति सेकंड
# { $note } is one of the three limits-note messages below.
limits-help = 0 का मतलब है कोई सीमा नहीं। तीर, ऊपर-नीचे वाली कुंजियां या माउस व्हील इस्तेमाल करें। { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = टॉरेंट में बंटवारा नहीं चुनना होता: वह जितने पीयर मिलें, सबसे हिस्से लेता है, एक साथ 128 तक। इसकी सीमा { $least } से कम नहीं हो सकती।
limits-note-web = इस डाउनलोड के सभी कनेक्शन मिलकर इस सीमा के अंदर रहते हैं।
limits-note-all = वेब डाउनलोड और टॉरेंट मिलकर एक ही डाउनलोड सीमा के अंदर रहते हैं। अपलोड सीमा टॉरेंट के लिए है, जो डाउनलोड के दौरान अपने पास मौजूद हिस्से अपलोड करते हैं।
limits-connections = कनेक्शन
# Button: the app picks the number of connections.
limits-connections-auto = ऑटो
limits-connections-auto-tip = Rustium को चुनने दें
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] इस डाउनलोड के लिए { $count } कनेक्शन
       *[other] इस डाउनलोड के लिए { $count } कनेक्शन
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] फ़ाइल एक साथ कितने हिस्सों में आती है। ऑटो हर नेटवर्क पर { $count } इस्तेमाल करता है।
       *[other] फ़ाइल एक साथ कितने हिस्सों में आती है। ऑटो हर नेटवर्क पर { $count } इस्तेमाल करता है।
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = कोई सीमा नहीं
limits-no-limit-tip = दोनों सीमाएं हटाएं, फिर "लागू करें" दबाएं
# Buttons; each is also its own tooltip.
limits-cancel = रद्द करें
limits-apply = लागू करें

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = आपके टीवी पर Rustium
tv-open-address = यह पता अपने टीवी, फ़ोन या लैपटॉप के ब्राउज़र में खोलें। वे उसी वाई-फ़ाई पर होने चाहिए, जिस पर यह कंप्यूटर है।
tv-files-shared =
    { $count ->
        [one] { $count } फ़ाइल स्ट्रीम हो रही है।
       *[other] { $count } फ़ाइलें स्ट्रीम हो रही हैं।
    }
tv-stop-sharing = स्ट्रीमिंग बंद करें
tv-stop-sharing-tip = आपके वाई-फ़ाई पर स्ट्रीमिंग बंद करें
tv-choose-files = फ़ाइलें चुनें
tv-choose-files-tip = चुनें कि क्या स्ट्रीम करना है
# Button; also its own tooltip.
tv-done = हो गया

## Watch on your TV or phone: the address of one shared file.

home-title = अपने टीवी या फ़ोन पर देखें
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = { $title } को स्लाइडशो के रूप में देखने के लिए फ़ोन से स्कैन करें, या उसी वाई-फ़ाई पर किसी भी ब्राउज़र में यह पता खोलें।
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = “{ $title }” चलाने के लिए फ़ोन से स्कैन करें, या उसी वाई-फ़ाई पर किसी भी ब्राउज़र में यह पता खोलें।
# { $title } is what plays, such as "4 files".
home-scan-in-order = { $title } चुने गए क्रम में चलाने के लिए फ़ोन से स्कैन करें, या उसी वाई-फ़ाई पर किसी भी ब्राउज़र में यह पता खोलें।
home-tvs = आपके नेटवर्क पर टीवी
home-play-on-tv = टीवी पर चलाएं
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = { $name } पर चलाएं
home-play-started = यह कुछ ही पल में टीवी पर शुरू हो जाना चाहिए।
home-play-failed = टीवी ने इसे स्वीकार नहीं किया

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = अभी कुछ नहीं चुना गया
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } फ़ाइल चुनी गई, इसी क्रम में चलेगी
       *[other] { $count } फ़ाइलें चुनी गईं, इसी क्रम में चलेंगी
    }
stream-selected-video = 1 वीडियो चुना गया
stream-selected-song = 1 गाना चुना गया
stream-selected-file = 1 फ़ाइल चुनी गई
stream-selected-photos =
    { $count ->
        [one] { $count } फ़ोटो चुनी गई
       *[other] { $count } फ़ोटो चुनी गईं
    }
# The Stream button, with what it will stream.
stream-start = स्ट्रीम करें
stream-start-video = वीडियो स्ट्रीम करें
stream-start-song = गाना स्ट्रीम करें
stream-start-file = फ़ाइल स्ट्रीम करें
stream-start-photos =
    { $count ->
        [one] { $count } फ़ोटो स्ट्रीम करें
       *[other] { $count } फ़ोटो स्ट्रीम करें
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] { $count } फ़ाइल स्ट्रीम करें
       *[other] { $count } फ़ाइलें स्ट्रीम करें
    }
stream-start-tip = स्ट्रीमिंग शुरू करें
stream-cancel = रद्द करें
stream-cancel-tip = स्ट्रीम मोड से बाहर निकलें
# Notification titles.
stream-share-failed = स्ट्रीमिंग शुरू नहीं हो सकी
# { $name } is a file name.
stream-share-file-failed = { $name } को स्ट्रीम नहीं किया जा सका
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } फ़ोटो
       *[other] { $count } फ़ोटो
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } फ़ाइल
       *[other] { $count } फ़ाइलें
    }

## The Add dialog's video part.

video-look-for = इस पेज पर वीडियो ढूंढें
video-look-for-tip = yt-dlp से पूछें कि क्या इस पेज पर कोई ऐसा वीडियो है, जिसे वह डाउनलोड कर सके
video-looking = वीडियो ढूंढ रहा है
video-try-again = फिर से कोशिश करें
video-try-again-tip = लिंक फिर से देखें
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } वीडियो
       *[other] { $count } वीडियो
    }
video-live = लाइव स्ट्रीम अभी डाउनलोड नहीं हो सकतीं।
video-needs-sign-in = इस वीडियो के लिए { $site } पर साइन इन होना ज़रूरी है। नीचे साइन इन में वह ब्राउज़र चुनें जिसमें आप इसे इस्तेमाल करते हैं, फिर से कोशिश करें।
video-setup-needed = वीडियो डाउनलोड के लिए कुछ मुफ़्त सहायक प्रोग्राम (yt-dlp और उसके टूल) एक बार डाउनलोड करने होंगे: { $size }। इस्तेमाल से पहले हर फ़ाइल जाँची जाती है।
video-setup-get = वीडियो टूल लें
video-setup-tip = अभी डाउनलोड करें; हर फ़ाइल उसके प्रकाशित चेकसम से मिलाई जाती है
video-setup-running = वीडियो टूल लिए जा रहे हैं
video-setup-progress = { $total } में से { $done }
video-setup-starting = शुरू हो रहा है
video-setup-failed = वीडियो टूल सेट नहीं हो सके: { $reason }
video-setup-first = पहले वीडियो टूल लें, फिर वीडियो जोड़ें।
video-setup-first-title = पहले एक कदम
# Labels in front of each row of choices.
video-quality = क्वालिटी
video-sound-only = सिर्फ़ आवाज़
video-subtitles = सबटाइटल
video-sign-in = साइन इन
# The first quality button; the others are "1080p" and the like.
video-quality-best = सबसे अच्छी
video-quality-best-tip = सबसे अच्छी तस्वीर और आवाज़, जो उपलब्ध है
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] ज़्यादा से ज़्यादा { $count } लाइन की तस्वीर
       *[other] ज़्यादा से ज़्यादा { $count } लाइन की तस्वीर
    }
video-quality-unreachable-tip = यह वीडियो इतना साफ़ नहीं है
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = इसके लिए ffmpeg चाहिए, जो नहीं है; आवाज़ वैसी ही रखी जाती है, जैसी साइट पर है
video-mp3-tip = सिर्फ़ आवाज़, mp3 फ़ाइल के रूप में
video-m4a-tip = सिर्फ़ आवाज़, m4a फ़ाइल के रूप में (क्वालिटी में कोई कमी नहीं)
# Subtitle choice: none.
video-subtitles-off = बंद
video-subtitles-off-tip = कोई सबटाइटल नहीं
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = साइट ने आवाज़ पहचानकर बनाए
video-subtitles-file-tip = वीडियो फ़ाइल में जोड़े जाते हैं
# The subtitle choice for a playlist.
video-subtitles-english = अंग्रेज़ी, अगर हो
# Sign-in choice: no browser.
video-sign-in-off = बंद
video-sign-in-tip = उन वीडियो के लिए, जिनमें साइन इन ज़रूरी है। उस ब्राउज़र का साइन इन इस्तेमाल होता है, जिसे सिर्फ़ इसी कंप्यूटर पर पढ़ा जाता है। जब तक आप कोई ब्राउज़र न चुनें, यह बंद रहता है।
# The playlist checklist.
video-select-all = सभी चुनें
video-select-all-tip = सूची के सभी वीडियो चुनें या सबका चुनाव हटाएं
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $total } में से { $count } चुना गया
       *[other] { $total } में से { $count } चुने गए
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (डाउनलोड नहीं हो सकता)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = एक नेटवर्क
video-one-network-tip = वीडियो साइटें हर लिंक को एक ही इंटरनेट पते के लिए साइन करती हैं, इसलिए वीडियो सभी नेटवर्क से नहीं, सिर्फ़ एक नेटवर्क से डाउनलोड होता है।
video-no-ffmpeg = ffmpeg नहीं है: सिर्फ़ एक फ़ाइल वाले फ़ॉर्मैट
video-ytdlp-checking = yt-dlp का नया वर्शन देख रहा है
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp { $version } पर अपडेट हो गया
video-ytdlp-up-to-date = yt-dlp { $version }, अप-टू-डेट है
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = अपडेट नहीं हो सका: { $error }
video-check-update = अपडेट देखें
video-update-tip = अभी yt-dlp का नया वर्शन देखें। साइटें अक्सर बदलती हैं, इसलिए यह दिन में एक बार अपने आप भी देखता है।
# Notifications: each title, then its text.
video-still-looking-title = अभी ढूंढ रहा है
video-still-looking = वीडियो ढूंढने तक थोड़ा इंतज़ार करें।
video-cannot-download-title = यह वीडियो डाउनलोड नहीं हो सकता
video-nothing-chosen-title = कुछ नहीं चुना गया
video-nothing-chosen = कम से कम एक वीडियो चुनें।
video-add-failed-title = एक वीडियो नहीं जोड़ा जा सका
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } वीडियो लिंक छोड़ दिया गया
       *[other] { $count } वीडियो लिंक छोड़ दिए गए
    }
video-links-left-out = वीडियो लिंक एक-एक करके खुलते हैं, ताकि आप हर एक की क्वालिटी चुन सकें।

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = ब्राउज़र
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = ब्राउज़र एक्सटेंशन डाउनलोड और वीडियो Rustium Downloader को देता है। अगर किसी ब्राउज़र के आगे "ठीक करना है" लिखा हो, तो "ठीक करें" दबाएं।
integrations-no-browser = कोई सपोर्टेड ब्राउज़र नहीं मिला। Rustium, Chrome, Edge, Brave, Opera, Vivaldi और Firefox के साथ काम करता है।
integrations-get-extension = एक्सटेंशन पाएं
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = { $browser } के एक्सटेंशन वाला पेज खोलें
integrations-repair = ठीक करें
integrations-repair-tip = { $browser } को फिर से सेट करें और कनेक्शन जांचें
integrations-repaired-title = ठीक हो गया
integrations-repaired = { $browser } अब Rustium Downloader तक पहुंच सकता है।
integrations-not-connected = { $browser } अब भी कनेक्ट नहीं है
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader खुद को नहीं ढूंढ पा रहा
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder क्विक ऐक्शन
integrations-shell-explorer = एक्सप्लोरर का राइट-क्लिक विकल्प
integrations-shell-finder-repair-tip = Finder क्विक ऐक्शन फिर से जोड़ें
integrations-shell-explorer-repair-tip = एक्सप्लोरर का राइट-क्लिक विकल्प फिर से जोड़ें
integrations-shell-ready = तैयार
integrations-shell-not-added = नहीं जोड़ा गया
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = किसी वीडियो या गाने पर राइट-क्लिक करें और “{ $label }” चुनें।
integrations-shell-added-title = जोड़ दिया गया
integrations-shell-added = स्ट्रीम करने के लिए किसी वीडियो या गाने पर राइट-क्लिक करें।
# { $error } is the reason, from the system.
integrations-shell-failed = विकल्प नहीं जोड़े जा सके ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = स्ट्रीम करने को कुछ नहीं
integrations-file-gone = वह फ़ाइल अब वहां नहीं है।
integrations-share-failed = स्ट्रीमिंग शुरू नहीं हो सकी
# { $name } is a file name.
integrations-share-file-failed = { $name } को स्ट्रीम नहीं किया जा सका

## Updates: the button in the status bar.

update-restart = अपडेट के लिए रीस्टार्ट करें
# { $version } is a version such as "0.5.0".
update-ready-tip = वर्शन { $version } तैयार है: इंस्टॉल करने के लिए रीस्टार्ट करें
update-available = वर्शन { $version } आ गया है
update-available-tip = रिलीज़ पेज खोलें

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = अपनी स्पीड शेयर करें
# The two shapes of the picture, as on social apps.
picture-story = स्टोरी
picture-square = चौकोर
# Shown in place of the picture while it is drawn.
picture-making = तस्वीर बन रही है
picture-note = आपके चित्र फ़ोल्डर में सेव होकर कॉपी हो जाती है, किसी पोस्ट में चिपकाने के लिए तैयार।
# Button.
picture-save = सेव और कॉपी करें
# Button.
picture-cancel = रद्द करें
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = फ़ोन (मोबाइल डेटा)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = स्पीड टेस्ट
# Above the big figure when every network was measured together.
card-all-networks = सभी नेटवर्क एक साथ
# Network names on the picture.
card-net-wifi = वाई-फ़ाई
card-net-ethernet = ईथरनेट
card-net-phone = मोबाइल डेटा
card-net-other = नेटवर्क
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = सब एक साथ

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
ask-placeholder = अंग्रेज़ी में कोई कमांड लिखें, जैसे { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = बोलने के लिए दबाएं  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = सुन रहा है
# Shown beside the orb while spoken words are turned into text.
ask-thinking = समझ रहा है

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = सभी रोकें
ask-cmd-resume-all = सभी फिर से शुरू करें
ask-cmd-pause = { $name } रोकें
ask-cmd-resume = { $name } फिर से शुरू करें
ask-cmd-cancel = { $name } रद्द करें
ask-cmd-finish-one = { $name } कब पूरा होगा
ask-cmd-finish-all = सब कुछ कब पूरा होगा
ask-cmd-left = क्या बाकी है
ask-cmd-download-copied = जो कॉपी किया, उसे डाउनलोड करें
ask-cmd-stream = { $name } टीवी पर स्ट्रीम करें
ask-cmd-pick-stream = चुनें कि टीवी या फ़ोन पर क्या देखना है
ask-cmd-show-in-folder = { $name } को उसके फ़ोल्डर में दिखाएं
ask-cmd-open-folder = डाउनलोड फ़ोल्डर खोलें
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = स्पीड { $speed } तक सीमित करें
ask-cmd-no-limit = स्पीड सीमा हटाएं
ask-cmd-only-wifi = सिर्फ़ वाई-फ़ाई इस्तेमाल करें
ask-cmd-every-network = सभी नेटवर्क इस्तेमाल करें
ask-cmd-help = आप क्या कह सकते हैं
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = वह डाउनलोड
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = कोई कमांड नहीं मिली
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = कोई कमांड नहीं मिली। "{ $first }" या "{ $second }" आज़माएं

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = सूची में "{ $words }" नाम का कोई डाउनलोड नहीं है
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = स्पीड भी बताएं, जैसे "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = बताएं कि कौन-सा रद्द करना है, जैसे "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = समझ नहीं आया कि क्या करना है। "{ $first }" या "{ $second }" आज़माएं

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = वह डाउनलोड अब सूची में नहीं है
ask-nothing-downloading = कुछ डाउनलोड नहीं हो रहा
ask-paused-count =
    { $count ->
        [one] { $count } डाउनलोड रोका गया
       *[other] { $count } डाउनलोड रोके गए
    }
ask-nothing-paused = कुछ भी रुका हुआ नहीं है
ask-resumed-count =
    { $count ->
        [one] { $count } डाउनलोड फिर से शुरू हुआ
       *[other] { $count } डाउनलोड फिर से शुरू हुए
    }
ask-already-done = { $name } पहले ही पूरा हो चुका है
ask-already-paused = { $name } पहले से रुका हुआ है
ask-already-downloading = { $name } पहले से डाउनलोड हो रहा है
ask-paused-one = { $name } रोका गया
ask-resumed-one = { $name } फिर से शुरू हुआ
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } पहले ही पूरा हो चुका है। इसके मेनू से इसे हटा सकते हैं
ask-cancelled = { $name } रद्द किया गया
ask-finish-done = { $name } पूरा हो गया
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } करीब { $time } में पूरा होगा
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } रुका हुआ है, { $size } बाकी है
ask-finish-paused = { $name } रुका हुआ है
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } बंद हो गया: { $reason }
ask-finish-queued = { $name } अपनी बारी का इंतज़ार कर रहा है
ask-finish-starting = { $name } शुरू हो रहा है, अभी समय पता नहीं
# { $time } is a time from "About a time" below.
ask-all-finish-in = सब कुछ करीब { $time } में पूरा होगा
ask-all-no-time =
    { $count ->
        [one] { $count } डाउनलोड चल रहा है, अभी समय पता नहीं
       *[other] { $count } डाउनलोड चल रहे हैं, अभी समय पता नहीं
    }
ask-nothing-left = कुछ बाकी नहीं। सब पूरा हो गया
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] { $count } डाउनलोड बाकी
       *[other] { $count } डाउनलोड बाकी
    }
ask-left-size =
    { $count ->
        [one] { $count } डाउनलोड बाकी, { $size } आना बाकी
       *[other] { $count } डाउनलोड बाकी, { $size } आना बाकी
    }
ask-left-time =
    { $count ->
        [one] { $count } डाउनलोड बाकी, करीब { $time }
       *[other] { $count } डाउनलोड बाकी, करीब { $time }
    }
ask-left-size-time =
    { $count ->
        [one] { $count } डाउनलोड बाकी, { $size } आना बाकी, करीब { $time }
       *[other] { $count } डाउनलोड बाकी, { $size } आना बाकी, करीब { $time }
    }
ask-no-link = क्लिपबोर्ड पर कोई डाउनलोड लिंक नहीं है
ask-bad-link = यह लिंक डाउनलोड नहीं हो सकता
ask-started-count =
    { $count ->
        [one] { $count } डाउनलोड शुरू हुआ
       *[other] { $count } डाउनलोड शुरू हुए
    }
ask-still-downloading = { $name } अभी डाउनलोड हो रहा है
ask-cant-play = { $name } टीवी पर नहीं चल सकता
ask-streaming = { $name } स्ट्रीम हो रहा है
ask-nothing-to-watch = देखने के लिए अभी कुछ पूरा नहीं हुआ
ask-pick-watch = चुनें कि क्या देखना है
# The download's file was shown in its folder.
ask-showing = { $name } दिखाया जा रहा है
ask-opened-folder = डाउनलोड फ़ोल्डर खोला गया
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = स्पीड सीमा { $speed }
ask-limit-off = कोई स्पीड सीमा नहीं
ask-no-wifi = इस कंप्यूटर पर कोई वाई-फ़ाई नेटवर्क नहीं है
ask-only-wifi-done = सिर्फ़ वाई-फ़ाई चालू है
# Every network was turned on, and the computer has only one.
ask-one-network = आपका इकलौता नेटवर्क चालू है
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] सभी { $count } नेटवर्क चालू हैं
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = "{ $first }", "{ $second }" या "{ $third }" आज़माएं

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = एक मिनट
ask-about-minutes =
    { $count ->
        [one] { $count } मिनट
       *[other] { $count } मिनट
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = सुनाई नहीं दिया। गोल बटन दबाएं और बोलें
# Words were heard but no command in them.
ask-heard-no-command = कोई कमांड सुनाई नहीं दी
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = { $name } रद्द करने के लिए { $key } दबाएं
ask-mic-off = सिस्टम सेटिंग में Rustium के लिए माइक्रोफ़ोन की अनुमति बंद है
ask-no-mic = कोई माइक्रोफ़ोन नहीं मिला
# { $error } is the reason, from the system, in English.
ask-hear-failed = सुन नहीं सका: { $error }
ask-voice-busy = वॉइस मॉडल अभी व्यस्त है
ask-voice-load-failed = वॉइस मॉडल लोड नहीं हो सका

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Rustium से बात करें
ask-offer-text = आवाज़ की सुविधा इसी कंप्यूटर पर चलती है। Rustium, GitHub पर sherpa-onnx प्रोजेक्ट से एक छोटा अंग्रेज़ी वॉइस मॉडल एक बार लाता है ({ $size }, Moonshine Tiny, MIT लाइसेंस), उसे जांचता है और अपने फ़ोल्डर में रखता है। आप जो कहते हैं, वह न कभी सेव होता है, न कहीं भेजा जाता है।
# Button. Two spaces before the size.
ask-offer-turn-on = आवाज़ चालू करें  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = फिर से कोशिश करें  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = वॉइस मॉडल एक बार डाउनलोड करें
# Button that closes the card.
ask-offer-not-now = अभी नहीं
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = कमांड लिखते रहें  { $key } से बार बंद होगा
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = आवाज़ चालू करें  { $size }, इसी कंप्यूटर पर रहेगा
# Tooltip on that link.
ask-voice-on-tip = अपनी कमांड बोलें, इंटरनेट के बिना
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = बोलने के लिए गोल बटन या { $keys } दबाएं
ask-voice-stop = बोल लेने के बाद गोल बटन फिर से दबाएं
# Link at the foot of the bar.
ask-voice-off = आवाज़ बंद करें
# Tooltip on that link.
ask-voice-off-tip = वॉइस मॉडल मिटाएं
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = वॉइस मॉडल आ रहा है  { $percent }%
ask-voice-checking = वॉइस मॉडल की जांच हो रही है
# Beside the orb once the voice model is in place.
ask-voice-ready = आवाज़ तैयार है। गोल बटन दबाएं और बोलें
# After Turn voice off.
ask-voice-removed = आवाज़ बंद है। मॉडल मिटा दिया गया

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } चुनें
# { $key } is the Enter key's name.
ask-keys-run = { $key } चलाएं
# { $key } is the Esc key's name.
ask-keys-close = { $key } बंद करें
ask-keys-cancel = { $key } रद्द करें

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = कोई डेटा फ़ोल्डर नहीं
ask-model-folder-failed = वॉइस फ़ोल्डर नहीं बन सका: { $error }
ask-model-start-failed = डाउनलोड शुरू नहीं हो सका: { $error }
ask-model-unreachable = GitHub तक नहीं पहुंच सका: { $error }
ask-model-save-failed = वॉइस मॉडल सेव नहीं हो सका: { $error }
ask-model-stopped = डाउनलोड रुक गया: { $error }
ask-model-too-big = फ़ाइल वॉइस मॉडल के साइज़ से बड़ी थी
ask-model-bad-fingerprint = फ़ाइल वॉइस मॉडल के फ़िंगरप्रिंट से मेल नहीं खाई, इसलिए उसे हटा दिया गया
ask-model-unpack-failed = वॉइस मॉडल अनपैक नहीं हो सका: { $error }
ask-model-open-failed = वॉइस मॉडल खुल नहीं सका: { $error }
ask-model-read-failed = वॉइस मॉडल पढ़ा नहीं जा सका: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = वॉइस मॉडल में { $file } का साइज़ गलत है
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = वॉइस मॉडल में { $file } अपने फ़िंगरप्रिंट से मेल नहीं खाई
ask-model-missing-file = वॉइस मॉडल में एक फ़ाइल नहीं थी
ask-model-place-failed = वॉइस मॉडल को उसकी जगह नहीं रखा जा सका: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = कनेक्ट है
handoff-state-add = एक्सटेंशन जोड़ें
handoff-state-repair = ठीक करना है
handoff-detail-cant-reach = { $browser } Rustium Downloader तक नहीं पहुँच पा रहा: { $why }।
handoff-detail-version = एक्सटेंशन { $version }, आख़िरी संपर्क { $ago }।
handoff-detail-heard = आख़िरी संपर्क { $ago }।
handoff-detail-still-added = आख़िरी संपर्क { $ago }। क्या एक्सटेंशन अब भी { $browser } में जुड़ा है?
handoff-detail-ready = Rustium Downloader { $browser } के लिए तैयार है। पूरा करने के लिए एक्सटेंशन जोड़ें।
handoff-ago-now = अभी
handoff-ago-minutes =
    { $count ->
        [one] { $count } मिनट पहले
       *[other] { $count } मिनट पहले
    }
handoff-ago-hours =
    { $count ->
        [one] { $count } घंटा पहले
       *[other] { $count } घंटे पहले
    }
handoff-ago-days =
    { $count ->
        [one] { $count } दिन पहले
       *[other] { $count } दिन पहले
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = आपका फ़ोन
phone-menu-line = अपने फ़ोन से इस कंप्यूटर पर लिंक भेजें और उनके डाउनलोड पर नज़र रखें।
phone-none = अभी तक कोई फ़ोन पेयर नहीं किया गया है।
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = फ़ोन पेयर करें
phone-pair-another = एक और फ़ोन पेयर करें
phone-pair-tip = फ़ोन से स्कैन करने के लिए कोड दिखाएं
phone-remove = हटाएं
phone-remove-tip = यह फ़ोन हटाएं। लिंक भेजने के लिए इसे फिर से पेयर करना होगा।
phone-where = फ़ोन पर: Rustium Downloader, सेटिंग, आपका कंप्यूटर।
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = आख़िरी इस्तेमाल अभी
phone-used-minutes =
    { $count ->
        [one] आख़िरी इस्तेमाल { $count } मिनट पहले
       *[other] आख़िरी इस्तेमाल { $count } मिनट पहले
    }
phone-used-hours =
    { $count ->
        [one] आख़िरी इस्तेमाल { $count } घंटा पहले
       *[other] आख़िरी इस्तेमाल { $count } घंटे पहले
    }
phone-used-days =
    { $count ->
        [one] आख़िरी इस्तेमाल कल
       *[other] आख़िरी इस्तेमाल { $count } दिन पहले
    }
# The pairing screen.
phone-pair-title = अपना फ़ोन पेयर करें
phone-pair-scan = अपने फ़ोन पर Rustium Downloader खोलें, फिर "सेटिंग" में "आपका कंप्यूटर" खोलकर यह कोड स्कैन करें। फ़ोन का कैमरा भी काम करता है।
phone-pair-once = कोड एक ही बार, 10 मिनट तक काम करता है। आपका फ़ोन और यह कंप्यूटर एक ही वाई-फ़ाई पर होने चाहिए।
# A tick box on the pairing screen, unticked for each new code.
phone-remember = इस फ़ोन को याद रखें
phone-remember-line = वरना Rustium Downloader बंद होने पर यह कंप्यूटर फ़ोन को भूल जाता है।
# Under a phone paired without that tick.
phone-session = Rustium Downloader बंद होने पर भूल जाएगा
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = भरोसेमंद घरेलू नेटवर्क के लिए: आपके अपने वाई-फ़ाई पर यह कनेक्शन एन्क्रिप्ट नहीं होता।
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = { $phone } के साथ पेयर हो गया
phone-paired-line = इससे भेजे गए लिंक यहां डाउनलोड होने लगेंगे।
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = { $phone } से
phone-no-network = यह कंप्यूटर किसी होम नेटवर्क पर नहीं है। इसे उसी वाई-फ़ाई से जोड़ें, जिस पर आपका फ़ोन है।
# { $error } is the computer's own reason, in English.
phone-link-failed = फ़ोन के लिए कनेक्शन शुरू नहीं हो सका: { $error }
phone-no-data-folder = Rustium Downloader को अपना डेटा फ़ोल्डर नहीं मिल रहा है।
