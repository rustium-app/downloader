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
time-seconds = { $s } সেকেন্ড
time-minutes = { $m } মিনিট
time-minutes-seconds = { $m } মিনিট { $s } সেকেন্ড
time-hours = { $h } ঘণ্টা
time-hours-minutes = { $h } ঘণ্টা { $m } মিনিট
# "12.4 MB of 340 MB"
format-progress = { $total }-এর মধ্যে { $done }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = রবি
weekday-mon = সোম
weekday-tue = মঙ্গল
weekday-wed = বুধ
weekday-thu = বৃহস্পতি
weekday-fri = শুক্র
weekday-sat = শনি
month-1 = জানু
month-2 = ফেব
month-3 = মার্চ
month-4 = এপ্রি
month-5 = মে
month-6 = জুন
month-7 = জুল
month-8 = আগ
month-9 = সেপ
month-10 = অক্টো
month-11 = নভে
month-12 = ডিসে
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
settings-language-system = কম্পিউটারের ভাষা ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = স্পিড সীমা
status-speed-limits-tip = সব ডাউনলোড ও আপলোডের স্পিড সীমিত করুন
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = সীমা ↓ { $down }
status-limit-up = সীমা ↑ { $up }
status-limit-both = সীমা ↓ { $down }  ↑ { $up }
status-no-network = কোনো ইন্টারনেট কানেকশন পাওয়া যায়নি

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = লিঙ্ক যোগ করুন
shortcut-paste-link = লিঙ্ক পেস্ট করুন
shortcut-open-torrent = .torrent ফাইল খুলুন
shortcut-pause-all = সব পজ করুন
shortcut-resume-all = সব আবার শুরু করুন
shortcut-speed-limits = স্পিড সীমা
shortcut-stream-mode = টিভি বা ফোনে দেখুন
# Opens the command bar where you type or say what you want.
shortcut-ask = জিজ্ঞেস করুন
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = পজ বা আবার শুরু করুন
shortcut-open = খুলুন
shortcut-reveal = ফোল্ডারে দেখান
shortcut-remove = তালিকা থেকে সরান
shortcut-stream = টিভি বা ফোনে স্ট্রিম করুন
# Tabs of the details panel.
shortcut-tab-overview = বিবরণ: সারাংশ
shortcut-tab-flow = বিবরণ: প্রবাহ
shortcut-tab-files = বিবরণ: ফাইল
shortcut-tab-trackers = বিবরণ: ট্র্যাকার
shortcut-dashboard = ড্যাশবোর্ড
shortcut-speed-test = স্পিড টেস্ট
shortcut-all = সব ডাউনলোড
shortcut-active = ডাউনলোড হচ্ছে
shortcut-completed = সম্পূর্ণ
shortcut-videos = ভিডিও
shortcut-music = মিউজিক
shortcut-documents = ডকুমেন্ট
shortcut-archives = আর্কাইভ
shortcut-programs = প্রোগ্রাম
shortcut-images = ছবি
shortcut-search = খুঁজুন
# The time range of the dashboard's charts.
shortcut-range-24h = ড্যাশবোর্ড: গত 24 ঘণ্টা
shortcut-range-7d = ড্যাশবোর্ড: গত 7 দিন
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = নেটওয়ার্ক 1 চালু বা বন্ধ
shortcut-network-2 = নেটওয়ার্ক 2 চালু বা বন্ধ
shortcut-network-3 = নেটওয়ার্ক 3 চালু বা বন্ধ
shortcut-network-4 = নেটওয়ার্ক 4 চালু বা বন্ধ
shortcut-network-5 = নেটওয়ার্ক 5 চালু বা বন্ধ
# The Esc key.
shortcut-back = বিবরণ বন্ধ করুন, স্ট্রিম মোড বা ট্যুর থেকে বের হন
# Switches between the light and the dark look.
shortcut-theme = হালকা বা গাঢ় থিম
shortcut-settings = সেটিংস
shortcut-shortcuts = কিবোর্ড শর্টকাট
shortcut-tour = ট্যুর শুরু করুন
shortcut-close-settings = সেটিংস বন্ধ করুন
shortcut-mac-hide = Rustium Downloader লুকান (Mac)
shortcut-mac-quit = Rustium Downloader বন্ধ করুন (Mac)
shortcut-win-minimise = উইন্ডো ছোট করুন
shortcut-win-maximise = উইন্ডো বড় করুন
shortcut-win-close = উইন্ডো বন্ধ করুন
shortcut-confirm = ডায়ালগ নিশ্চিত করুন
shortcut-cancel = ডায়ালগ বাতিল করুন
shortcut-tour-next = ট্যুর: পরবর্তী
shortcut-tour-back = ট্যুর: আগের
shortcut-start-stream = স্ট্রিম মোড: স্ট্রিমিং শুরু করুন

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = ডাউনলোড
# Shortcuts that act on one download.
shortcut-group-selected = পয়েন্টারের নিচের বা আপনার বেছে নেওয়া ডাউনলোড
shortcut-group-view = ঘুরে দেখা
shortcut-group-window = উইন্ডো ও অ্যাপ
shortcut-group-dialogs = ডায়ালগ, ট্যুর ও স্ট্রিম মোড

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = কিবোর্ড শর্টকাট
# Placeholder in the sheet's search field.
sheet-search-placeholder = শর্টকাট খুঁজুন
# Shown when the search finds nothing.
sheet-no-match = এর সাথে মেলে এমন কোনো শর্টকাট নেই
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = সব কী এক জায়গায়। কোনো বোতামের কী দেখতে তার ওপর পয়েন্টার রাখুন
# The same line on a Mac.
sheet-page-note-mac = সব কী এক জায়গায়। ⌘ হলো Command কী
# Button that opens the sheet over the main window.
sheet-page-open = তালিকাটি খুলুন
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = মূল উইন্ডোর ওপর এই তালিকা দেখায়  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = আপডেট আছে কি না দেখুন…
menu-hide-app = Rustium Downloader লুকান
menu-hide-others = অন্যগুলো লুকান
menu-show-all = সব দেখান
menu-quit = Rustium Downloader বন্ধ করুন

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = ডাউনলোড খুঁজুন
# Placeholder in the link field of the Add dialog.
app-link-placeholder = ওয়েব বা Magnet লিঙ্ক পেস্ট করুন
# Notification title; the reason comes below it.
app-link-failed-title = এই লিঙ্কটি ডাউনলোড করা যাবে না
# Notification when the last network that is on is switched off.
app-only-network-title = এটিই আপনার একমাত্র নেটওয়ার্ক
app-only-network = ডাউনলোড করতে Rustium Downloader-এর অন্তত একটি নেটওয়ার্ক লাগবে।
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = ক্লিপবোর্ডে কোনো লিঙ্ক নেই
app-no-link = একটি ডাউনলোড লিঙ্ক কপি করুন, তারপর এখানে Ctrl+V চাপুন।
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = এখানে স্ট্রিম করার কিছু নেই
app-cannot-stream = শুধু সম্পূর্ণ হওয়া ভিডিও, গান আর ছবি স্ট্রিম করা যায়।

## Sidebar rows and the list's title for each view.

filter-all = সব ডাউনলোড
filter-active = ডাউনলোড হচ্ছে
filter-completed = সম্পূর্ণ

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = ভিডিও
kind-music = মিউজিক
kind-documents = ডকুমেন্ট
kind-archives = আর্কাইভ
kind-programs = প্রোগ্রাম
kind-images = ছবি
kind-other = অন্যান্য

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = হালকা থিম
# Tooltip of the same button in the light look.
toolbar-dark-appearance = গাঢ় থিম
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = স্ট্রিম করার জন্য বাছাই বন্ধ করুন
toolbar-tv-sharing = আপনার ওয়াই-ফাইয়ে স্ট্রিম হচ্ছে। ঠিকানার জন্য ক্লিক করুন
toolbar-tv-choose = টিভি বা ফোনে কী দেখবেন বেছে নিন
toolbar-stream = স্ট্রিম

## Sidebar.

# Group headings.
sidebar-library = লাইব্রেরি
sidebar-kinds = ধরন
sidebar-networks = নেটওয়ার্ক
sidebar-dashboard = ড্যাশবোর্ড
sidebar-speed-test = স্পিড টেস্ট
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = ডাউনলোডের জন্য { $name } ব্যবহার করুন

## The download list.

# Title of the list in stream mode.
list-stream-title = কী স্ট্রিম করবেন বেছে নিন
# Line under the title in stream mode.
list-stream-order-hint = টিভি বা ফোনে যা চালাতে চান, যে ক্রমে চালাতে চান সেই ক্রমে ক্লিক করুন। সরাতে আবার ক্লিক করুন।
# Line under the title before anything was added.
list-ready = আপনি চাইলেই তৈরি
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count }টি ডাউনলোড
       *[other] { $count }টি ডাউনলোড
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $count }টি ডাউনলোড হচ্ছে, { $speed } স্পিডে
       *[other] { $count }টি ডাউনলোড হচ্ছে, { $speed } স্পিডে
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = এখনও কোনো ডাউনলোড নেই
list-empty = যেকোনো জায়গায় একটি লিঙ্ক কপি করে Ctrl+V চাপুন, অথবা নিজে যোগ করুন।
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = এখানে কিছু নেই
list-empty-filtered = এই ভিউয়ের সাথে মেলে এমন ডাউনলোড এখানে দেখা যাবে।
# Empty list in stream mode.
list-empty-stream-title = এখানে স্ট্রিম করার কিছু নেই
list-empty-stream = সম্পূর্ণ হওয়া ভিডিও, গান আর ছবি স্ট্রিম করা যায়। সেগুলো এখানে দেখা যাবে।
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = লিঙ্ক পেস্ট করুন
list-add-link = লিঙ্ক যোগ করুন
list-open-torrent = .torrent খুলুন
# Tooltip of the Open .torrent button.
list-open-torrent-tip = .torrent ফাইল খুলুন

## One download in the list.

# Badges next to the name.
row-paused = পজ করা আছে
row-queued = অপেক্ষায়
row-failed = হয়নি
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] { $count }টি নেটওয়ার্কে
       *[other] { $count }টি নেটওয়ার্কে
    }
row-torrent-details = টরেন্টের বিবরণ আনা হচ্ছে
row-video-details = ভিডিওর তথ্য আনা হচ্ছে
row-video-needs-sign-in = সাইন ইন লাগবে: ডাউনলোড যোগ করুন-এ সাইন ইন অংশে আপনার ব্রাউজার বেছে নিন, তারপর আবার চেষ্টা করুন
row-connecting = কানেক্ট হচ্ছে
row-checking = ডিস্কের ফাইল যাচাই হচ্ছে
row-finding-peers = পিয়ার খোঁজা হচ্ছে
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count }জন পিয়ার
       *[other] { $count }জন পিয়ার
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } বাকি
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = সীমা { $limit }
# Button for a finished file (its tooltip says the same).
row-open = খুলুন
# Tooltips of the row's small buttons.
row-reveal-tip = ফোল্ডারে দেখান
row-resume-tip = আবার শুরু করুন
row-retry-tip = আবার চেষ্টা করুন
row-pause-tip = পজ করুন
row-remove-tip = তালিকা থেকে সরান (ফাইল থেকে যায়)

## A download's right-click menu.

rowmenu-open = খুলুন
rowmenu-pause = পজ করুন
rowmenu-resume = আবার শুরু করুন
# Resume for a download that failed.
rowmenu-retry = আবার চেষ্টা করুন
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = এখনই শুরু করুন
rowmenu-reconnect = পিয়ারদের সাথে আবার কানেক্ট করুন
# Checks a torrent's files on disk again.
rowmenu-recheck = আবার যাচাই করুন
# Submenus for this download's own speed limits.
rowmenu-download-limit = ডাউনলোড সীমা
rowmenu-upload-limit = আপলোড সীমা
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = ডাউনলোড সীমা: { $limit }
rowmenu-upload-limit-set = আপলোড সীমা: { $limit }
rowmenu-no-limit = কোনো সীমা নেই
# Opens the speed limits dialog for this download.
rowmenu-set-number = সংখ্যা সেট করুন...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = কানেকশন
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = কানেকশন: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] অটো (প্রতিটি নেটওয়ার্কে { $count }টি)
       *[other] অটো (প্রতিটি নেটওয়ার্কে { $count }টি)
    }
rowmenu-reveal = ফোল্ডারে দেখান
rowmenu-copy-link = লিঙ্ক কপি করুন
rowmenu-copy-magnet = Magnet লিঙ্ক কপি করুন
# Opens the details panel.
rowmenu-details = বিবরণ
rowmenu-remove-from-list = তালিকা থেকে সরান
rowmenu-remove-delete = সরান ও ফাইল মুছুন
# Takes an unfinished download off the list.
rowmenu-remove = সরান
# Notification after Copy link.
rowmenu-link-copied = লিঙ্কটি ক্লিপবোর্ডে কপি হয়েছে।

## The dialog that asks before a finished file is deleted.

remove-title = এই ফাইলটি মুছবেন?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" এই কম্পিউটার থেকে মুছে যাবে এবং তালিকা থেকে সরে যাবে। এটি আর ফেরানো যাবে না।
# Button that closes the dialog (its tooltip says the same).
remove-keep = ফাইল রাখুন
# Button that deletes the file.
remove-delete = মুছুন
remove-delete-tip = ফাইলটি মুছুন

## The Add link dialog.

add-title = ডাউনলোড যোগ করুন
# Note under the link field.
add-help = ওয়েব লিঙ্ক আপনার কানেক্ট থাকা সব নেটওয়ার্কে ভাগ হয়ে আসে। Magnet লিঙ্ক আর .torrent ফাইল টরেন্ট হিসেবে ডাউনলোড হয়। উইন্ডোতে .torrent ফাইল টেনে এনেও ছাড়তে পারেন।
# The same note in editions that download from video sites.
add-help-video = ওয়েব লিঙ্ক আপনার কানেক্ট থাকা সব নেটওয়ার্কে ভাগ হয়ে আসে। YouTube, Instagram, TikTok ও অন্য ভিডিও সাইটের লিঙ্কের বিকল্পগুলো এখানে দেখা যায়। Magnet লিঙ্ক আর .torrent ফাইল টরেন্ট হিসেবে ডাউনলোড হয়।
# Button.
add-open-torrent = .torrent ফাইল খুলুন
add-open-torrent-tip = এই কম্পিউটারের .torrent ফাইল বেছে নিন
# Buttons (each tooltip says the same).
add-cancel = বাতিল করুন
add-download = ডাউনলোড করুন

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = খুলুন
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name } ডাউনলোড করা যাবে না
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] এটি .torrent ফাইল নয়
       *[other] কিছু ফাইল .torrent ফাইল নয়
    }
torrent-not-torrent = এখানে শুধু .torrent ফাইল খোলা যায়। ওয়েব বা Magnet লিঙ্কের জন্য "লিঙ্ক যোগ করুন" ব্যবহার করুন।

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = ছোট করুন
window-maximise = বড় করুন
window-restore = আগের আকারে আনুন
window-close = বন্ধ করুন

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $total }-এর মধ্যে { $step }
tour-welcome-title = Rustium Downloader-এ স্বাগতম
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = চলুন একবার চারপাশটা দেখে নিই। প্রায় এক মিনিট লাগবে, আর ? বোতাম থেকে যেকোনো সময় আবার দেখতে পারেন।
tour-add-title = ডাউনলোড যোগ করুন
tour-add = এখানে ওয়েব লিঙ্ক বা Magnet লিঙ্ক পেস্ট করুন, অথবা এখান থেকে .torrent ফাইল খুলুন। শর্টকাট হলো Ctrl+N আর Ctrl+O, আর উইন্ডোতে .torrent ফাইল টেনে এনে ছাড়তেও পারেন।
tour-pause-title = সব পজ বা আবার শুরু করুন
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = কমলা বোতাম সব ডাউনলোড পজ করে। সবুজ বোতাম সবগুলো যেখানে থেমেছিল সেখান থেকে আবার শুরু করে।
tour-tv-title = টিভি বা ফোনে দেখুন
tour-tv = টিভি চাপুন, তালিকায় একটি ভিডিও বা সর্বোচ্চ 20টি ছবিতে টিক দিন, তারপর ফোন দিয়ে QR কোড স্ক্যান করুন বা টিভির ব্রাউজারে ঠিকানাটি খুলুন।
tour-search-title = ডাউনলোড খুঁজুন
tour-search = তালিকা ফিল্টার করতে নামের কিছু অংশ লিখুন। Ctrl+F চাপলে সোজা এখানে আসবেন।
tour-sidebar-title = আপনার ডাউনলোড ঘুরে দেখুন
tour-sidebar = কী ডাউনলোড হচ্ছে বা সম্পূর্ণ হয়েছে দেখুন, অথবা শুধু আপনার ভিডিও, মিউজিক, ছবি ইত্যাদি। নিচে আপনার নেটওয়ার্কগুলো আছে: Rustium Downloader একটি ওয়েব ডাউনলোড সবগুলোতে ভাগ করতে পারে, আর আপনি যেকোনোটি বন্ধ করতে পারেন।
tour-details-title = ডাউনলোডের বিবরণ
tour-details = যেকোনো ডাউনলোডে ক্লিক করে তার অংশের ম্যাপ, স্পিড, পিয়ার আর ফাইল দেখুন।
tour-replay-title = এই ট্যুর আবার দেখুন
tour-replay = এই ট্যুর আবার দেখতে যেকোনো সময় ? চাপুন। Rustium Downloader উপভোগ করুন!
# Buttons on the cards (each tooltip says the same).
tour-start = ট্যুর শুরু করুন
tour-finish = শেষ করুন
tour-next = পরবর্তী
tour-not-now = এখন নয়
tour-skip = ট্যুর বাদ দিন
tour-back = ফিরে যান

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = ড্যাশবোর্ড
# Under the title while nothing downloads.
dash-summary-idle = এই মুহূর্তে কিছু ডাউনলোড হচ্ছে না
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $count }টি ডাউনলোড হচ্ছে, { $speed } স্পিডে
       *[other] { $count }টি ডাউনলোড হচ্ছে, { $speed } স্পিডে
    }
# Button that opens the speed test.
dash-speed-test = স্পিড টেস্ট

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = মোট অগ্রগতি
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } বাকি
dash-progress-working-out-size = সাইজ হিসাব করা হচ্ছে
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = ডেটার অপেক্ষায়
dash-progress-all-finished = সব সম্পূর্ণ হয়েছে
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = ডাউনলোডের কিছু বাকি নেই
dash-progress-nothing-running = কিছু চলছে না
# "it" is the glass ball.
dash-progress-start-hint = ডাউনলোড শুরু করুন

## Dashboard card: live speed.

dash-speed-title = স্পিড
# Under the title: what the chart covers.
dash-speed-span = গত 3 মিনিট
# Above the live download and upload speeds.
dash-speed-download = ডাউনলোড
dash-speed-upload = আপলোড

## Dashboard card: downloaded over time.

dash-history-title = সময়ের সাথে ডাউনলোড
# Buttons that pick what the chart covers.
dash-range-24h = 24 ঘণ্টা
dash-range-7d = 7 দিন
# Tooltips on those buttons.
dash-range-24h-tip = গত 24 ঘণ্টা
dash-range-7d-tip = গত 7 দিন
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = গত 24 ঘণ্টায় { $size }
dash-history-total-7d = গত 7 দিনে { $size }

## Dashboard card: results (finished against failed or stuck).

dash-results-title = ফলাফল
# Under the number of finished downloads.
dash-results-finished = সম্পূর্ণ
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = সমস্যায়
dash-results-none-finished = এখনও কিছু সম্পূর্ণ হয়নি
dash-results-none-stuck = কিছুই আটকে নেই
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count }টি দেখা দরকার
       *[other] { $count }টি দেখা দরকার
    }

## Dashboard card: downloaded and left.

dash-left-title = ডাউনলোড হয়েছে ও বাকি
# Under the amount on disk.
dash-left-downloaded = নামানো
# Under the amount still to come.
dash-left-to-go = বাকি
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } বাকি
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count }টি পজ করা আছে
       *[other] { $count }টি পজ করা আছে
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = প্রতিদিন যোগ হয়েছে
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = টরেন্ট

## Dashboard card: the hours grid.

dash-busy-title = আপনি কখন ডাউনলোড করেন
dash-busy-note = যে ঘণ্টা যত উজ্জ্বল, তাতে তত বেশি ডেটা এসেছে

## Dashboard card: the 3D speed ridges.

dash-ridges-title = গত 10 মিনিটের স্পিড
dash-ridges-empty = কিছু ডাউনলোড হলে এখানে ঢেউ তৈরি হয়
dash-ridges-note = যত উঁচু, সেই স্পিডে তত বেশি সময়

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = কোথা থেকে এসেছে
dash-sources-empty = সাইটগুলো এখানে দেখা যাবে
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = টরেন্ট পিয়ার
dash-networks-title = নেটওয়ার্ক অনুযায়ী
dash-networks-empty = কোনো নেটওয়ার্ক পাওয়া যায়নি
dash-biggest-title = সবচেয়ে বড় ডাউনলোড

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = আজ
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = { $time } ধরে
tile-week = গত 7 দিন
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] { $count } দিনে
       *[other] { $count } দিনে
    }
tile-average = গড় স্পিড
tile-average-note = আজ, চলার সময়
tile-peak = সর্বোচ্চ স্পিড
tile-peak-note = আজকের সেরা
tile-time-left = বাকি সময়
# Stands in for the number when there is none.
tile-none = কিছু নেই
tile-left-idle = কিছু চলছে না
# { $count } downloads are running.
tile-left-running =
    { $count ->
        [one] { $count }টি চলছে
       *[other] { $count }টি চলছে
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } চলছে
       *[other] { $running } চলছে
    }, { $waiting ->
        [one] { $waiting } সারিতে
       *[other] { $waiting } সারিতে
    }
# Time saved by downloading each file over several connections at once.
tile-saved = সাশ্রয়
tile-saved-note = ফাইল ভাগ করে
tile-connections = কানেকশন
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = প্রতিটি { $speed }
tile-connections-none = খোলা নেই
tile-peers = টরেন্ট পিয়ার
tile-peers-none = টরেন্ট চলছে না
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] { $count }টি টরেন্টে
       *[other] { $count }টি টরেন্টে
    }
tile-uploaded = আজ আপলোড
tile-uploaded-note = পিয়ারদের কাছে
# Uploaded against downloaded, such as "0.25".
tile-ratio = ফেরত দেওয়া
tile-ratio-note = 1 ডাউনলোডে
# The number is a time of day, such as "14:00".
tile-busiest = ব্যস্ততম ঘণ্টা
# Under "None" when nothing was downloaded.
tile-busiest-none = 24 ঘণ্টায়
tile-added = আজ নতুন
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] তালিকায় { $count }টি
       *[other] তালিকায় { $count }টি
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = এখন
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } আগে
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = কিছু যোগ হয়নি
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count }টি ডাউনলোড
       *[other] { $count }টি ডাউনলোড
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = শুরু
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $time }-এ  { $speed }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = স্পিডের ইতিহাস
history-hint = গ্রাফ দেখতে একটিতে ক্লিক করুন
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = সর্বোচ্চ { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = সবচেয়ে দ্রুত
# { $time } such as "4 min".
history-ran = { $time } চলেছে

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = স্ট্রিম করুন
details-stream-photos = ছবি স্ট্রিম করুন
details-stream-tip = ওয়াই-ফাইয়ের মাধ্যমে টিভি বা ফোনে দেখুন
details-close-tip = বিবরণ বন্ধ করুন
# Tabs.
details-tab-overview = সারাংশ
details-tab-flow = প্রবাহ
details-tab-files = ফাইল
details-tab-trackers = ট্র্যাকার
# The download's state, beside its name.
details-state-queued = পালার অপেক্ষায়
details-state-connecting = কানেক্ট হচ্ছে
details-state-downloading = ডাউনলোড হচ্ছে
details-state-paused = পজ করা আছে
details-state-finished = সম্পূর্ণ
details-state-failed = সমস্যার কারণে থেমে গেছে
# Key under the strip that shows which parts of the file are done.
details-legend-done = সম্পূর্ণ
details-legend-arriving = এখন আসছে
details-legend-missing = পাওয়া যাচ্ছে না
details-legend-not-yet = এখনও নয়
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $count }টি অংশ, প্রতিটি { $size }
       *[other] { $count }টি অংশ, প্রতিটি { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] { $count }টি কানেকশনে ভাগ করা
       *[other] { $count }টি কানেকশনে ভাগ করা
    }
details-map-resumable = পজ করে আবার শুরু করা যায়
# Said in place of the strip.
details-map-no-size = সার্ভার ফাইলের সাইজ জানায়নি, তাই এর অংশের ম্যাপ নেই।
details-map-waiting = ডেটা আসা শুরু হলেই অংশের ম্যাপ দেখা যাবে।
details-map-idle = এই ডাউনলোড চললে অংশের ম্যাপ দেখা যাবে।
# Labels over the numbers under the strip.
details-downloaded = ডাউনলোড হয়েছে
details-download-speed = ডাউনলোড স্পিড
details-upload-speed = আপলোড স্পিড
details-speed = স্পিড
details-time-left = বাকি সময়
details-peers = পিয়ার
details-seeds = সিড
details-peers-found = খুঁজে পাওয়া পিয়ার
details-uploaded = আপলোড হয়েছে
details-connections = কানেকশন
details-networks = নেটওয়ার্ক
# The web server the file comes from.
details-server = সার্ভার
details-resume = পজ করে আবার শুরু
# When the download was added.
details-added = যোগ হয়েছে
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (সীমা { $limit })
details-checking = ফাইল যাচাই হচ্ছে
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count }জন যুক্ত
       *[other] { $count }জন যুক্ত
    }
# Under "Pause and resume".
details-supported = সাপোর্ট করে
details-not-supported = সাপোর্ট করে না
# Under "Added".
details-added-now = এইমাত্র
details-added-minutes =
    { $count ->
        [one] { $count } মিনিট আগে
       *[other] { $count } মিনিট আগে
    }
details-added-hours =
    { $count ->
        [one] { $count } ঘণ্টা আগে
       *[other] { $count } ঘণ্টা আগে
    }
details-added-days =
    { $count ->
        [one] { $count } দিন আগে
       *[other] { $count } দিন আগে
    }
details-files-empty = অন্য পিয়ারদের কাছ থেকে টরেন্টের বিবরণ এলে ফাইলের তালিকা দেখা যাবে।
details-trackers-empty = এই টরেন্টে কোনো ট্র্যাকার নেই, তাই Rustium Downloader DHT নেটওয়ার্কের মাধ্যমে পিয়ার খোঁজে।

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = নেটওয়ার্ক
flow-caption-connections = কানেকশন
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] খোলা
       *[other] খোলা
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] ব্যবহৃত
       *[other] ব্যবহৃত
    }
flow-caption-file = ফাইল
flow-caption-files = ফাইল
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = { $size }-এর মধ্যে
flow-caption-peers = পিয়ার
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] যুক্ত
       *[other] যুক্ত
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] ডেটা পাঠিয়েছে
       *[other] ডেটা পাঠিয়েছে
    }
flow-caption-pieces = অংশ
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = { $total }-এর মধ্যে
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = কানেকশন { $number }
flow-earlier-connections = আগের কানেকশন
flow-other-connections = অন্য কানেকশন
# Peers grouped together after the busiest few.
flow-other-peers = অন্য পিয়ার
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] আরও { $count }টি ফাইল
       *[other] আরও { $count }টি ফাইল
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = অংশ
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = পাঠানো হচ্ছে
flow-sent = পাঠানো হয়েছে
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count }জন পিয়ার
       *[other] { $figure } · { $count }জন পিয়ার
    }
flow-nothing-received = পিয়ারদের কাছ থেকে এখনও কিছু আসেনি
flow-nothing-sent = অন্য পিয়ারদের এখনও কিছু পাঠানো হয়নি
# Said in place of the picture.
flow-empty-torrent = পিয়াররা ডেটা পাঠানো শুরু করলেই প্রবাহ দেখা যাবে।
flow-empty-web = ডেটা আসা শুরু হলেই প্রবাহ দেখা যাবে।
flow-empty-video = ভিডিও ডাউনলোড একটিই নেটওয়ার্ক ব্যবহার করে, তাই দেখানোর মতো কোনো ভাগ নেই।
flow-empty-idle = এই ডাউনলোড চলার সময় প্রবাহ দেখা যায়।

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader সেটিংস
# The title at the top of the Settings window.
settings-title = সেটিংস
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = ভার্সন { $version }
settings-section-general = সাধারণ
settings-section-downloads = ডাউনলোড
settings-section-networks = নেটওয়ার্ক
settings-section-browser = ব্রাউজার
settings-section-video-sites = ভিডিও সাইট
settings-section-torrents = টরেন্ট
settings-section-sharing = টিভি ও ফোন
settings-section-shortcuts = শর্টকাট
settings-section-help = সাহায্য ও ট্যুর
settings-section-updates = আপডেট
settings-section-about = সম্পর্কে
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = শর্টকাট খুঁজুন
# Row title, shared by the torrent port and the home sharing port.
settings-port = পোর্ট

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = বদলান
# Tooltip of the Change button.
settings-folder-change-tip = অন্য ফোল্ডার বেছে নিন
# Tooltip of the folder icon button.
settings-folder-open-tip = এই ফোল্ডার খুলুন
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = আবার মূল ফোল্ডার ব্যবহার করুন
# Button in the system's folder picker.
settings-folder-pick = এই ফোল্ডার ব্যবহার করুন

## Settings > General

settings-general-line = Rustium Downloader কীভাবে চালু হয়, বন্ধ হয় আর আপনাকে খবর দেয়
# Card title.
settings-general-starting = চালু ও বন্ধ
# Switch on a Mac.
settings-general-start-mac = Mac-এর সাথে চালু করুন
# Switch on Windows.
settings-general-start-computer = কম্পিউটারের সাথে চালু করুন
settings-general-start-note = সাইন ইন করলে চুপচাপ ব্যাকগ্রাউন্ডে খোলে, যাতে ডাউনলোড আবার চলতে থাকে
settings-general-tray = বন্ধ করলে ট্রেতে রাখুন
settings-general-tray-note = উইন্ডো বন্ধ করলেও অ্যাপ আর তার ডাউনলোড চলতে থাকে
# Card title.
settings-general-notifications = বিজ্ঞপ্তি
settings-general-notify = ডাউনলোড সম্পূর্ণ হলে জানান
settings-general-notify-note = উইন্ডোর কোণে একটি ছোট বার্তা
settings-general-language = ভাষা
settings-general-language-note = অ্যাপের লেখার ভাষা

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] ডাউনলোড সম্পূর্ণ হয়েছে
       *[other] { $count }টি ডাউনলোড সম্পূর্ণ হয়েছে
    }

## Settings > Downloads

settings-downloads-line = সম্পূর্ণ ফাইল কোথায় সেভ হয় আর Rustium কতটা জোর দিয়ে কাজ করে
# Card title.
settings-downloads-where = ফাইল কোথায় যায়
settings-downloads-main = মূল ফোল্ডার
settings-downloads-main-note = কোনো ধরনের নিজস্ব ফোল্ডার না থাকলে সব এখানে যায়
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = মূল ফোল্ডারের মতোই
# Card title.
settings-downloads-speed = স্পিড ও টিকে থাকা
# How many downloads run at the same time.
settings-downloads-at-once = একসাথে ডাউনলোড
settings-downloads-at-once-note = বাকিগুলো লাইনে নিজের পালার অপেক্ষায় থাকে
settings-downloads-connections = প্রতিটি নেটওয়ার্কে কানেকশন
settings-downloads-connections-note = প্রতিটি ওয়েব ডাউনলোড চালু থাকা প্রতিটি নেটওয়ার্কে এতগুলো কানেকশন খোলে
settings-downloads-retries = আবার চেষ্টা
settings-downloads-retries-note = হাল ছাড়ার আগে ভাঙা কানেকশন কতবার আবার চেষ্টা করবে
settings-downloads-apply-note = বদল সঙ্গে সঙ্গে কাজ করে। চলমান ডাউনলোড কয়েক সেকেন্ডের মধ্যে নতুন কানেকশন সংখ্যা নেয়।

## Settings > Video sites (only in editions with video sites)

settings-video-line = YouTube, Instagram, Facebook, TikTok আর X-এর লিঙ্কের জন্য
# Card title.
settings-video-saving = ভিডিও সেভ করা
settings-video-folder = ফোল্ডার
settings-video-folder-own = সাইটের ভিডিও এখানে যায়
settings-video-folder-same = আপনার ভিডিও ফোল্ডারের মতোই
settings-video-quality = কোয়ালিটি
settings-video-quality-note = কোনো লিঙ্কে কয়েকটি থাকলে এটি নেওয়া হয়। কোনো একটি ভিডিওর জন্য অন্যটিও বেছে নিতে পারেন
settings-video-rights = শুধু সেটুকুই ডাউনলোড করুন, যা রাখার অধিকার আপনার আছে। কিছু সাইটের শর্তে ডাউনলোডের অনুমতি নেই।

## Settings > Networks

settings-networks-line = Rustium আপনার সব কানেকশন দিয়ে একটি ফাইল আনতে পারে
# Card title.
settings-networks-all = সব নেটওয়ার্ক একসাথে
# Switch.
settings-networks-combine = নেটওয়ার্ক একসাথে ব্যবহার
settings-networks-combine-note = প্রতিটি ওয়েব ডাউনলোড ওয়াই-ফাই, ইথারনেট আর কানেক্ট করা ফোনে একসাথে ভাগ করে
# Row title, before a choice of networks.
settings-networks-only = শুধু এই নেটওয়ার্ক
settings-networks-only-note = ডাউনলোড শুধু এই নেটওয়ার্ক দিয়ে যায়
# Card title.
settings-networks-yours = আপনার নেটওয়ার্ক
settings-networks-none = এখনও কোনো নেটওয়ার্ক পাওয়া যায়নি। ডাউনলোড এই কম্পিউটারের স্বাভাবিক কানেকশন ব্যবহার করে।
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } আনা হয়েছে
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count }টি ডাউনলোড চলছে
       *[other] { $ip }  ·  { $count }টি ডাউনলোড চলছে
    }
settings-networks-last-on = শেষ চালু থাকা নেটওয়ার্কটি সবসময় চালু থাকে, যাতে ডাউনলোডের একটা পথ থাকে। টরেন্ট কম্পিউটারের স্বাভাবিক পথ ব্যবহার করে।

## Settings > Browser

settings-browser-line = যেকোনো লিঙ্কে ডান-ক্লিক করে "Rustium Downloader দিয়ে ডাউনলোড করুন" বেছে নিন
# Card title.
settings-browser-card = প্রতিটি ব্রাউজারে এক্সটেনশন
# A browser's state.
settings-browser-connected = কানেক্ট করা আছে
settings-browser-not-connected = কানেক্ট করা নেই
settings-browser-not-installed = এই কম্পিউটারে নেই
# The extension worked in this browser before and something broke since.
settings-browser-broken = কাজ করছে না
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } আর Rustium Downloader-এর সাথে যোগাযোগ করতে পারছে না।
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = শিগগিরই আসছে
settings-browser-firefox-note = Mozilla যেসব অ্যাড-অন যাচাই করেছে, Firefox শুধু সেগুলোই যোগ করে। আমাদেরটা আসছে।
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = কানেক্ট করুন
settings-browser-connect-tip = { $browser } সেট আপ করে এক্সটেনশন যোগ করুন
settings-browser-reinstall = আবার ইনস্টল করুন
settings-browser-reinstall-tip = { $browser } আবার সেট আপ করে এক্সটেনশন আবার যোগ করুন
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Chromium-ভিত্তিক অন্য কোনো ব্রাউজার
settings-browser-other-note = এক্সটেনশন নিজে যোগ করুন। বেশিরভাগ ব্রাউজারেই এটি কাজ করে।
settings-browser-get-file = এক্সটেনশন ফাইল নিন
settings-browser-get-file-tip = এক্সটেনশন সেভ করুন আর কীভাবে যোগ করবেন দেখুন
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = ফাইলে ডান-ক্লিক
# Button beside the right-click entry when it is missing.
settings-browser-add-again = আবার যোগ করুন
settings-browser-privacy = এক্সটেনশন লিঙ্কগুলো সরাসরি এই কম্পিউটারের অ্যাপে দেয়। এটি কোনো নেটওয়ার্ক পোর্ট খোলে না, আর অন্য কোথাও কিছু পাঠায় না।

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = { $browser }-এ এক্সটেনশন যোগ করুন
ext-steps-title-other = আপনার ব্রাউজারে এক্সটেনশন যোগ করুন
ext-steps-open = { $browser }-এ { $page } খুলুন।
ext-steps-open-other = আপনার ব্রাউজারের এক্সটেনশন পেজ খুলুন। বেশিরভাগ ব্রাউজারে এটি { $page }।
ext-steps-open-button = পেজ খুলুন
ext-steps-open-tip = { $browser }-এ { $page } খুলুন
ext-steps-developer = "ডেভেলপার মোড" চালু করুন।
ext-steps-load = "আনপ্যাক করা অবস্থায় লোড করুন" বেছে নিন, তারপর এই ফোল্ডারটি বাছুন:
ext-steps-show-folder = ফোল্ডার দেখান
ext-steps-show-folder-tip = এক্সটেনশনের ফোল্ডার খুলুন
ext-steps-done = তারপর এখানে ফিরে আসুন: এক্সটেনশন যোগ হলেই { $browser }-এর পাশে "কানেক্ট করা আছে" দেখাবে।
ext-steps-done-other = তারপর ব্রাউজারে এক্সটেনশনের বোতামে ক্লিক করুন: Rustium Downloader-এ পৌঁছালেই সেখানে "কানেক্ট করা আছে" দেখাবে।
ext-steps-github = GitHub-এ প্রতিটি রিলিজের সঙ্গে এই একই এক্সটেনশন থাকে, তার SHA-256 চেকসাম সহ।
ext-steps-github-button = রিলিজ পেজ
ext-steps-github-tip = GitHub-এ রিলিজ পেজ খুলুন
# { $error } is the computer's own reason, in English.
ext-save-failed = এক্সটেনশন সেভ করা যায়নি: { $error }
ext-open-failed = { $browser } খোলা যায়নি: { $error }

## Settings > Torrents

settings-torrents-line = Magnet লিঙ্ক আর .torrent ফাইল
# Card title.
settings-torrents-peers = পিয়ার খোঁজা
# Switch.
settings-torrents-incoming = পিয়ারদের আপনার সাথে কানেক্ট করতে দিন
settings-torrents-incoming-note = কম পিয়ারের টরেন্টে সাহায্য করে। আপনার কম্পিউটার নেটওয়ার্কে এর অনুমতি চাইতে পারে
# Note under the port.
settings-torrents-later = Rustium Downloader পরের বার চালু হলে কাজ করবে
settings-torrents-dht = DHT
settings-torrents-dht-note = ট্র্যাকার ছাড়াই পিয়ার খোঁজে। Rustium Downloader পরের বার চালু হলে কাজ করবে
# Card title.
settings-torrents-seeding = সম্পূর্ণ হওয়ার পরে আপলোড
settings-torrents-seeding-note = টরেন্ট সম্পূর্ণ হওয়ামাত্র Rustium পিয়ারদের ছেড়ে বেরিয়ে যায়। এই সীমাগুলো এখনই সেভ হয়, আর সম্পূর্ণ হওয়ার পরে আপলোডের সুবিধা যোগ হলে কাজ করবে।
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = কতটা ফেরত পাঠানো পর্যন্ত আপলোড চলবে
settings-torrents-ratio-none = সঙ্গে সঙ্গে থামুক
settings-torrents-ratio-half = অর্ধেক
settings-torrents-ratio-all = পুরোটা
settings-torrents-ratio-twice = দ্বিগুণ
# Row title; the choices below are times.
settings-torrents-time = অথবা সর্বোচ্চ কতক্ষণ
settings-torrents-time-none = কোনো সীমা নেই
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } ঘণ্টা
       *[other] { $count } ঘণ্টা
    }

## Settings > TV and phone

settings-sharing-line = একই ওয়াই-ফাইয়ের যেকোনো ব্রাউজারে আপনার ডাউনলোড করা জিনিস দেখুন
# Card title.
settings-sharing-home = ওয়াই-ফাইয়ে স্ট্রিমিং
settings-sharing-name = টিভি ও ফোনে নাম
settings-sharing-name-note = এই কম্পিউটারের নাম ব্যবহার করতে খালি রাখুন
settings-sharing-port-note = এটি ব্যস্ত থাকলে Rustium পরের কয়েকটি চেষ্টা করে
settings-sharing-apply = পরের বার স্ট্রিমিং শুরু করলে বদলগুলো কাজ করবে।
# Card title.
settings-sharing-privacy = ওয়াই-ফাইয়ে গোপনীয়তা
settings-sharing-privacy-note = স্ট্রিমিং চালু থাকলে একই ওয়াই-ফাইয়ের যে কেউ আপনার বেছে নেওয়া ফাইলগুলো খুলতে পারেন, শুধু সেগুলোই। বাড়িতে বা অফিসে চালু করুন, আর পাবলিক ওয়াই-ফাইয়ে বন্ধ রাখুন। কিছুই আপনার নেটওয়ার্কের বাইরে যায় না।

## Settings > Help and tour

settings-help-line = Rustium Downloader-এর প্রতিটি অংশের ছোট গাইড
settings-help-tour = গাইডেড ট্যুর
settings-help-tour-note = মূল উইন্ডোর প্রতিটি অংশ একে একে দেখায়
# Button.
settings-help-tour-button = ট্যুর শুরু করুন
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = মূল উইন্ডোতে এক মিনিটের ঘোরাঘুরি  { $key }
# Button above a guide.
settings-help-back = সব গাইড
settings-help-back-tip = গাইডের তালিকায় ফিরে যান
# Settings > Help: a card for when something goes wrong.
settings-help-report = কিছু গোলমাল হয়েছে?
settings-help-report-note = অ্যাপটি সম্প্রতি কী করেছে তার একটি রিপোর্ট কপি করুন, তারপর ইমেল বা মেসেজে পেস্ট করুন। এতে সাইট আর স্পিড থাকে, পুরো লিঙ্ক, ফাইলের নাম বা ফোল্ডার কখনও নয়।
# Button.
settings-help-report-button = রিপোর্ট কপি করুন
# The button's label for a moment after it is pressed.
settings-help-report-copied = কপি হয়েছে
# Tooltip of the button.
settings-help-report-tip = রিপোর্টটি ক্লিপবোর্ডে রাখে। নিজে থেকে কিছুই পাঠানো হয় না।

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = ডাউনলোড যোগ করুন
help-add-line = লিঙ্ক, পেস্ট করা লিঙ্ক আর টেনে আনা ফাইল
help-add-step-1 = যেকোনো জায়গায় একটি ডাউনলোড লিঙ্ক কপি করুন, তারপর অ্যাপে Ctrl+V চাপুন। সঙ্গে সঙ্গে শুরু হয়।
help-add-step-2 = অথবা + টাইল চাপুন (Ctrl+N), লিঙ্ক পেস্ট করুন আর "ডাউনলোড করুন" চাপুন।
help-add-step-3 = উইন্ডোতে .torrent ফাইল টেনে এনে ছাড়ুন, অথবা Ctrl+O দিয়ে খুলুন।
help-add-step-4 = সম্পূর্ণ ফাইল আপনার ডাউনলোড ফোল্ডারে যায়। সেটিংস > ডাউনলোড থেকে প্রতিটি ধরনের জন্য আলাদা ফোল্ডার দিতে পারেন।
help-pause-title = পজ, আবার শুরু ও আবার চেষ্টা
help-pause-line = ডাউনলোড যেখানে থেমেছিল সেখান থেকেই চলে
help-pause-step-1 = কোনো ডাউনলোড তার পজ বোতাম দিয়ে পজ করুন, অথবা পয়েন্টার তার ওপর রেখে Ctrl+P চাপুন।
help-pause-step-2 = "সব পজ করুন" (Ctrl+Shift+P) আর "সব আবার শুরু করুন" (Ctrl+Shift+R) টাইটেল বারে আছে।
help-pause-step-3 = যে ডাউনলোড হয়নি, তাতে আবার চেষ্টার বোতাম দেখা যায়। যেকোনো সময় Rustium বন্ধ করুন: অসম্পূর্ণ ডাউনলোড পজ অবস্থায় ফিরে আসে।
help-networks-title = সব নেটওয়ার্ক একসাথে
help-networks-line = একটি ফাইলে ওয়াই-ফাই, ইথারনেট আর ফোন
help-networks-step-1 = দ্বিতীয় একটি নেটওয়ার্ক কানেক্ট করুন: ইথারনেট, অথবা USB টেথারিং দিয়ে আপনার ফোন।
help-networks-step-2 = Rustium কয়েক সেকেন্ডের মধ্যে সেটি খুঁজে পায় এবং প্রতিটি ওয়েব ডাউনলোড সবগুলোতে ভাগ করে।
help-networks-step-3 = সাইডবারে কোনো নেটওয়ার্ক বন্ধ করুন, অথবা একটি ব্যবহার করতে সেটিংস > নেটওয়ার্ক-এ "নেটওয়ার্ক একসাথে ব্যবহার" বন্ধ করুন।
help-networks-step-4 = স্ট্যাটাস বারে প্রতিটি নেটওয়ার্কের রং আর স্পিড দেখা যায়।
help-tv-title = টিভি বা ফোনে দেখুন
help-tv-line = সম্পূর্ণ হওয়া ভিডিও, গান আর ছবি স্ট্রিম করুন
help-tv-step-1 = টিভি টাইল চাপুন (Ctrl+T)। তালিকায় দেখা যাবে কী কী স্ট্রিম করা যায়।
help-tv-step-2 = একটি ভিডিও বা গান, অথবা সর্বোচ্চ 20টি ছবিতে টিক দিন, তারপর "স্ট্রিমিং শুরু করুন" চাপুন।
help-tv-step-3 = ফোন দিয়ে QR কোড স্ক্যান করুন, অথবা টিভির ব্রাউজারে ঠিকানাটি খুলুন। দুটিকেই একই ওয়াই-ফাইয়ে থাকতে হবে।
help-tv-step-4 = স্ট্রিমিং বন্ধ করতে আবার টিভি টাইল চাপুন।
help-torrents-title = টরেন্ট
help-torrents-line = Magnet লিঙ্ক আর .torrent ফাইল
help-torrents-step-1 = অন্য যেকোনো লিঙ্কের মতোই Magnet লিঙ্ক পেস্ট করুন, অথবা .torrent ফাইল খুলুন।
help-torrents-step-2 = কোনো টরেন্টে ডান-ক্লিক করে তার পিয়ারদের সাথে আবার কানেক্ট করুন, ডেটা আবার যাচাই করুন বা এখনই শুরু করুন।
help-torrents-step-3 = বিবরণ প্যানেলে তার পিয়ার, ফাইল আর ট্র্যাকার দেখা যায়।
help-limits-title = স্পিড সীমা
help-limits-line = বাকি সব কাজের জন্য জায়গা রাখুন
help-limits-step-1 = সব ডাউনলোড আর আপলোডের সীমা দিতে স্ট্যাটাস বারে "স্পিড সীমা" চাপুন (Ctrl+L)।
help-limits-step-2 = কোনো ডাউনলোডকে নিজস্ব সীমা দিতে বা সেটি কতগুলো কানেকশন ব্যবহার করবে তা বদলাতে, সেটিতে ডান-ক্লিক করুন।
help-dashboard-title = ড্যাশবোর্ড
help-dashboard-line = কতটা, কত দ্রুত আর কোথা থেকে
help-dashboard-step-1 = সাইডবারের ওপর থেকে এটি খুলুন (Ctrl+0)।
help-dashboard-step-2 = মোট অগ্রগতি, গত কয়েক মিনিটের স্পিড, আর দিন বা ঘণ্টা অনুযায়ী কী ডাউনলোড করেছেন দেখুন।
help-extension-title = ব্রাউজার এক্সটেনশন
help-extension-line = ব্রাউজারে যেকোনো লিঙ্কে ডান-ক্লিক করুন
help-extension-step-1 = সেটিংস > ব্রাউজার-এ আপনার ব্রাউজারের পাশে "কানেক্ট করুন" চাপুন।
help-extension-step-2 = কোনো লিঙ্ক, ছবি বা ভিডিওতে ডান-ক্লিক করে "Rustium Downloader দিয়ে ডাউনলোড করুন" বেছে নিন।
help-extension-step-3 = কোনো ব্রাউজার কাজ করা বন্ধ করলে সেখানে "আবার ইনস্টল করুন" চাপুন।
help-video-title = সাইট থেকে ভিডিও
help-video-line = YouTube, Instagram, Facebook, TikTok আর X
help-video-step-1 = পেজের লিঙ্ক কপি করে Rustium-এ পেস্ট করুন।
help-video-step-2 = একটি কোয়ালিটি বা শুধু অডিও বেছে নিন। সেটিংস > ভিডিও সাইট থেকে সাধারণ পছন্দ ঠিক করা যায়।
help-video-step-3 = প্লেলিস্টের জন্য যে ভিডিওগুলো চান সেগুলোতে টিক দিন।
help-keys-title = কিবোর্ড শর্টকাট
help-keys-line = সব কী, আর কোথায় পাবেন
help-keys-step-1 = কোনো বোতাম কী করে আর তার কী কোনটি, দেখতে তার ওপর পয়েন্টার রাখুন।
help-keys-step-2 = পুরো তালিকার জন্য Ctrl+/ চাপুন, অথবা সেটিংস > শর্টকাট খুলে খুঁজুন।

## Settings > Updates

updates-line = নতুন ভার্সন আসে GitHub-এ Rustium Downloader-এর রিলিজ থেকে
# Before the version number, such as "This version 0.1.0".
updates-this-version = এই ভার্সন
updates-not-checked = এখনও দেখা হয়নি
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = শেষ দেখা হয়েছে আজ { $time }-এ
# { $date } is a short date, such as "18 Dec".
updates-checked-on = শেষ দেখা হয়েছে { $date }
updates-checked-earlier = শেষ দেখা হয়েছে বেশ কিছুদিন আগে
# While it asks GitHub.
updates-checking = দেখা হচ্ছে
updates-latest = আপনার কাছে সর্বশেষ ভার্সন আছে
# { $version } is the new version, such as "0.2.0".
updates-newer = ভার্সন { $version } এসেছে
# Button.
updates-get = নিন
updates-get-tip = রিলিজ পেজ খোলে
# Button.
updates-check-now = এখনই দেখুন
updates-check-now-tip = GitHub-এ সবচেয়ে নতুন ভার্সন দেখুন
# Switch.
updates-automatic = নিজে থেকে আপডেট দেখা
updates-automatic-note = Rustium Downloader চালু হলে দিনে একবার। আপনার সম্পর্কে কিছুই পাঠানো হয় না
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = নতুন ভার্সন এসেছে
# { $version } is the new version, such as "0.2.0".
updates-ready = ভার্সন { $version } তৈরি। সেটিংস > আপডেট-এ পাবেন।
# When a check fails.
updates-error-unreadable = GitHub এমন উত্তর পাঠিয়েছে যা Rustium পড়তে পারেনি
updates-error-no-curl = এই কম্পিউটারে দেখার জন্য curl নেই
updates-error-none-published = এখনও কোনো রিলিজ প্রকাশিত হয়নি
updates-error-unreachable = Rustium GitHub-এ পৌঁছাতে পারেনি। কানেকশন দেখে আবার চেষ্টা করুন

## Settings > About

about-tagline = Mac ও Windows-এর জন্য একটি ফ্রি, ওপেন সোর্স ডাউনলোড ম্যানেজার, Rust দিয়ে লেখা
# Card title.
about-this-build = এই বিল্ড
about-version = ভার্সন
# The day this copy was built.
about-built = তৈরি হয়েছে
about-commit = কমিট
# When the build has no commit.
about-not-recorded = রেকর্ড করা নেই
about-licence = লাইসেন্স
about-licence-note = ব্যবহার, বদল আর বিতরণ ফ্রি
about-open-source = ওপেন সোর্স অংশ
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count }টি ক্রেট, প্রতিটির নিজস্ব লাইসেন্স আছে
       *[other] { $count }টি ক্রেট, প্রতিটির নিজস্ব লাইসেন্স আছে
    }
# Buttons that open and close the list of open-source parts.
about-show = দেখান
about-hide = লুকান
about-notices-tip = থার্ড-পার্টি নোটিস
# Card title.
about-find-us = আমাদের পাবেন
about-website = ওয়েবসাইট
about-source = সোর্স কোড ও ইস্যু
# Label beside "Rustium Browser".
about-coming-soon = শিগগিরই আসছে
about-browser-note = এই পরিবারের পরের অ্যাপ। খবর পেতে rustium.app দেখুন।
about-support-title = Rustium-কে সাপোর্ট করুন
about-support-note = Rustium Downloader ফ্রি। একটি উপহার একে এমনই রাখতে সাহায্য করে
# Button.
about-support = সাপোর্ট করুন

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = এরপর আসছে
about-coming-01 = কিউ আর সময়সূচি: রাতে শুরু, নির্দিষ্ট সময়ে থামা, শেষ হলে কম্পিউটার বন্ধ
about-coming-02 = একটি লিঙ্ক সংগ্রাহক, যা পেজের সব লিঙ্ক জড়ো করে
about-coming-03 = সম্পূর্ণ ফাইল অক্ষত আছে কি না প্রমাণ করতে চেকসাম
about-coming-04 = কাজের সময় সবার ওপরে থাকা একটি ছোট উইন্ডো
about-coming-05 = সাইট অনুযায়ী নিয়ম: হেডার, কুকি আর প্রক্সি
about-coming-06 = অন্য ডাউনলোড ম্যানেজার থেকে আপনার তালিকা নিয়ে আসুন
about-coming-07 = Mac-এ সব নেটওয়ার্ক একসাথে
about-coming-08 = আরও ভাষা
about-coming-09 = স্ক্রিপ্ট আর অ্যাসিস্ট্যান্টের জন্য কমান্ড লাইন ও লোকাল API
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = সেরা
prefs-quality-audio-only = শুধু অডিও

## The speed test page.

speed-title = স্পিড টেস্ট
speed-subtitle = আপনার নেটওয়ার্ক আসলে কত দ্রুত
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = পিং
speed-stage-download = ডাউনলোড
speed-stage-upload = আপলোড
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = সবচেয়ে দ্রুত: { $name }
speed-choose-then-start = কীভাবে টেস্ট করবেন বেছে নিন, তারপর শুরু করুন
speed-press-start = মাপতে "শুরু করুন" চাপুন
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = ডাউনলোডের জন্য { $speed }
speed-caption-uploads = আপলোডের জন্য { $speed }
speed-caption-idle = পিং, ডাউনলোড আর আপলোড, প্রতিটি নেটওয়ার্কে আলাদাভাবে
# Buttons and their tooltips.
speed-stop = থামান
speed-stop-tip = টেস্ট থামান
speed-start = শুরু করুন
speed-test-again = আবার টেস্ট করুন
speed-start-tip = স্পিড টেস্ট শুরু করুন
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = মোবাইল ডেটায় টেস্ট করলে আপনার প্ল্যানের সর্বোচ্চ { $mb } MB খরচ হয়।
# The two ways to test, each a title with a line under it.
speed-mode-every = প্রতিটি নেটওয়ার্ক
speed-mode-every-sub = আলাদাভাবে, তারপর সব একসাথে
speed-mode-one = একটি নেটওয়ার্ক
speed-mode-one-sub = কোনটি, বেছে নিন
# Title of the card for all networks at once.
speed-all-together = সব একসাথে
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = একা সবচেয়ে দ্রুতটির চেয়ে
speed-failed = এই নেটওয়ার্কে স্পিড টেস্ট সার্ভারে পৌঁছানো যায়নি
# Labels over each figure in a network's card.
speed-result-download = ডাউনলোড
speed-result-upload = আপলোড
speed-result-ping = পিং
speed-result-for-downloads = ডাউনলোডের জন্য
# In place of a figure that is not there yet.
speed-measuring = মাপা হচ্ছে
speed-not-measured = মাপা হয়নি
speed-waiting = অপেক্ষায়
# Button that makes the share picture, and its tooltip.
speed-share = ফলাফল শেয়ার করুন
speed-share-tip = সোশ্যাল মিডিয়ার জন্য ছবি তৈরি করুন: সেভ হবে, আর পেস্টের জন্য কপিও হবে
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = { $folder }-এ সেভ ও কপি হয়েছে
speed-show-in-folder = ফোল্ডারে দেখান
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Cloudflare-এর স্পিড টেস্ট সার্ভারে মাপা। এখন চলমান ডাউনলোডগুলোও টেস্টের সাথে একই নেটওয়ার্ক ব্যবহার করছে।
speed-footnote = Cloudflare-এর স্পিড টেস্ট সার্ভারে মাপা। ফলাফল কম্পিউটার, তার নেটওয়ার্ক আর দিনের সময়ের ওপর নির্ভর করে।

## The speed test's share picture: notifications once it is made.

picture-ready = আপনার স্পিডের ছবি তৈরি
picture-copied = কপিও হয়েছে: পোস্ট বা চ্যাটে পেস্ট করুন।
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = কপি করা যায়নি ({ $error })। পোস্ট করতে ফোল্ডার থেকে খুলুন।
picture-failed = ছবিটি তৈরি করা যায়নি

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = অন্য একটি প্রোগ্রাম ক্লিপবোর্ড ব্যবহার করছে
clip-not-cleared = ক্লিপবোর্ড খালি করা যায়নি
clip-no-memory = ছবির জন্য যথেষ্ট মেমরি নেই
clip-not-taken = ক্লিপবোর্ড ছবিটি নেয়নি

## The speed limits dialog.

limits-title = স্পিড সীমা
# In place of a file name when the limits are for everything.
limits-all-downloads = সব ডাউনলোড একসাথে
limits-download = ডাউনলোড
limits-upload = আপলোড
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = কিলোবাইট প্রতি সেকেন্ড
limits-unit-mb-tip = মেগাবাইট প্রতি সেকেন্ড
# { $note } is one of the three limits-note messages below.
limits-help = 0 মানে কোনো সীমা নেই। তীর বোতাম, ওপর-নিচের তীর কী বা মাউস হুইল ব্যবহার করুন। { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = টরেন্টে বেছে নেওয়ার মতো ভাগ নেই: এটি যত পিয়ার পায় সবার কাছ থেকে অংশ নেয়, একসাথে সর্বোচ্চ 128টি পর্যন্ত। এর সীমা { $least }-এর নিচে যেতে পারে না।
limits-note-web = এই ডাউনলোডের সব কানেকশন মিলিয়ে এই সীমার মধ্যে থাকে।
limits-note-all = ওয়েব ডাউনলোড আর টরেন্ট মিলিয়ে একটিই ডাউনলোড সীমার মধ্যে থাকে। আপলোড সীমা টরেন্টের জন্য, যা ডাউনলোডের সময় যতটুকু পেয়েছে তা আপলোড করে।
limits-connections = কানেকশন
# Button: the app picks the number of connections.
limits-connections-auto = অটো
limits-connections-auto-tip = Rustium-কে বেছে নিতে দিন
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] এই ডাউনলোডের জন্য { $count }টি কানেকশন
       *[other] এই ডাউনলোডের জন্য { $count }টি কানেকশন
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] ফাইলটি একসাথে কতগুলো অংশে আনা হবে। অটো প্রতিটি নেটওয়ার্কে { $count }টি ব্যবহার করে।
       *[other] ফাইলটি একসাথে কতগুলো অংশে আনা হবে। অটো প্রতিটি নেটওয়ার্কে { $count }টি ব্যবহার করে।
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = কোনো সীমা নেই
limits-no-limit-tip = দুটি সীমাই সাফ করুন, তারপর "প্রয়োগ করুন" চাপুন
# Buttons; each is also its own tooltip.
limits-cancel = বাতিল করুন
limits-apply = প্রয়োগ করুন

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = আপনার টিভিতে Rustium
tv-open-address = আপনার টিভি, ফোন বা ল্যাপটপের ব্রাউজারে এই ঠিকানাটি খুলুন। সেগুলোকে এই কম্পিউটারের একই ওয়াই-ফাইয়ে থাকতে হবে।
tv-files-shared =
    { $count ->
        [one] { $count }টি ফাইল স্ট্রিম হচ্ছে।
       *[other] { $count }টি ফাইল স্ট্রিম হচ্ছে।
    }
tv-stop-sharing = স্ট্রিমিং বন্ধ করুন
tv-stop-sharing-tip = আপনার ওয়াই-ফাইয়ে স্ট্রিমিং বন্ধ করুন
tv-choose-files = ফাইল বেছে নিন
tv-choose-files-tip = কী স্ট্রিম করবেন বেছে নিন
# Button; also its own tooltip.
tv-done = হয়ে গেছে

## Watch on your TV or phone: the address of one shared file.

home-title = টিভি বা ফোনে দেখুন
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = { $title } স্লাইডশো হিসেবে দেখতে, ফোন দিয়ে স্ক্যান করুন অথবা একই ওয়াই-ফাইয়ের যেকোনো ব্রাউজারে এই ঠিকানাটি খুলুন।
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = “{ $title }” চালাতে, ফোন দিয়ে স্ক্যান করুন অথবা একই ওয়াই-ফাইয়ের যেকোনো ব্রাউজারে এই ঠিকানাটি খুলুন।
# { $title } is what plays, such as "4 files".
home-scan-in-order = { $title } বেছে নেওয়া ক্রমে চালাতে, ফোন দিয়ে স্ক্যান করুন অথবা একই ওয়াই-ফাইয়ের যেকোনো ব্রাউজারে এই ঠিকানাটি খুলুন।
home-tvs = আপনার নেটওয়ার্কে থাকা টিভি
home-play-on-tv = টিভিতে চালান
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = { $name }-এ চালান
home-play-started = কিছুক্ষণের মধ্যেই টিভিতে চালু হওয়ার কথা।
home-play-failed = টিভি এটি নেয়নি

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = এখনও কিছু বেছে নেওয়া হয়নি
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count }টি ফাইল বেছে নেওয়া হয়েছে, এই ক্রমে চলবে
       *[other] { $count }টি ফাইল বেছে নেওয়া হয়েছে, এই ক্রমে চলবে
    }
stream-selected-video = 1টি ভিডিও বেছে নেওয়া হয়েছে
stream-selected-song = 1টি গান বেছে নেওয়া হয়েছে
stream-selected-file = 1টি ফাইল বেছে নেওয়া হয়েছে
stream-selected-photos =
    { $count ->
        [one] { $count }টি ছবি বেছে নেওয়া হয়েছে
       *[other] { $count }টি ছবি বেছে নেওয়া হয়েছে
    }
# The Stream button, with what it will stream.
stream-start = স্ট্রিম করুন
stream-start-video = ভিডিও স্ট্রিম করুন
stream-start-song = গান স্ট্রিম করুন
stream-start-file = ফাইল স্ট্রিম করুন
stream-start-photos =
    { $count ->
        [one] { $count }টি ছবি স্ট্রিম করুন
       *[other] { $count }টি ছবি স্ট্রিম করুন
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] { $count }টি ফাইল স্ট্রিম করুন
       *[other] { $count }টি ফাইল স্ট্রিম করুন
    }
stream-start-tip = স্ট্রিমিং শুরু করুন
stream-cancel = বাতিল করুন
stream-cancel-tip = স্ট্রিম মোড থেকে বের হন
# Notification titles.
stream-share-failed = স্ট্রিমিং শুরু করা যায়নি
# { $name } is a file name.
stream-share-file-failed = { $name } স্ট্রিম করা যায়নি
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count }টি ছবি
       *[other] { $count }টি ছবি
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count }টি ফাইল
       *[other] { $count }টি ফাইল
    }

## The Add dialog's video part.

video-look-for = এই পেজে ভিডিও খুঁজুন
video-look-for-tip = yt-dlp-কে জিজ্ঞেস করুন, এই পেজে ডাউনলোড করার মতো ভিডিও আছে কি না
video-looking = ভিডিও খোঁজা হচ্ছে
video-try-again = আবার চেষ্টা করুন
video-try-again-tip = লিঙ্কটি আবার খুঁজে দেখুন
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count }টি ভিডিও
       *[other] { $count }টি ভিডিও
    }
video-live = লাইভ স্ট্রিম এখনও ডাউনলোড করা যায় না।
video-needs-sign-in = এই ভিডিওর জন্য { $site } আপনাকে সাইন ইন করা অবস্থায় চায়। নিচে সাইন ইন অংশে যে ব্রাউজারে আপনি এটি ব্যবহার করেন সেটি বেছে নিন, তারপর আবার চেষ্টা করুন।
video-setup-needed = ভিডিও ডাউনলোডের জন্য কয়েকটি বিনামূল্যের সহায়ক প্রোগ্রাম (yt-dlp এবং এর টুল) একবার ডাউনলোড করতে হবে: { $size }। ব্যবহারের আগে প্রতিটি ফাইল যাচাই করা হয়।
video-setup-get = ভিডিও টুল আনুন
video-setup-tip = এখনই ডাউনলোড করুন; প্রতিটি ফাইল প্রকাশিত চেকসামের সাথে মিলিয়ে দেখা হয়
video-setup-running = ভিডিও টুল আনা হচ্ছে
video-setup-progress = { $total } এর মধ্যে { $done }
video-setup-starting = শুরু হচ্ছে
video-setup-failed = ভিডিও টুল সেট আপ করা গেল না: { $reason }
video-setup-first = আগে ভিডিও টুল আনুন, তারপর ভিডিওটি যোগ করুন।
video-setup-first-title = আগে একটি ধাপ
# Labels in front of each row of choices.
video-quality = কোয়ালিটি
video-sound-only = শুধু অডিও
video-subtitles = সাবটাইটেল
video-sign-in = সাইন ইন
# The first quality button; the others are "1080p" and the like.
video-quality-best = সেরা
video-quality-best-tip = সবচেয়ে ভালো ছবি আর শব্দ
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] সর্বোচ্চ { $count } লাইনের ছবি
       *[other] সর্বোচ্চ { $count } লাইনের ছবি
    }
video-quality-unreachable-tip = এই ভিডিও এতটা স্পষ্ট নয়
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = ffmpeg লাগবে, যা নেই; সাইটের অডিও যেমন আছে তেমনই রাখা হয়
video-mp3-tip = শুধু অডিও, mp3 ফাইল হিসেবে
video-m4a-tip = শুধু অডিও, m4a ফাইল হিসেবে (কোয়ালিটি কমে না)
# Subtitle choice: none.
video-subtitles-off = বন্ধ
video-subtitles-off-tip = কোনো সাবটাইটেল নয়
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = সাইট নিজে কথা শুনে তৈরি করেছে
video-subtitles-file-tip = ভিডিও ফাইলের ভেতরে রাখা হয়
# The subtitle choice for a playlist.
video-subtitles-english = ইংরেজি, যদি থাকে
# Sign-in choice: no browser.
video-sign-in-off = বন্ধ
video-sign-in-tip = যেসব ভিডিও দেখতে সাইন ইন করতে হয় তার জন্য। সেই ব্রাউজারের সাইন ইন ব্যবহার করে, যা শুধু এই কম্পিউটারেই পড়া হয়। আপনি কোনো ব্রাউজার বেছে না নিলে বন্ধ থাকে।
# The playlist checklist.
video-select-all = সব বেছে নিন
video-select-all-tip = তালিকার সব ভিডিওতে টিক দিন বা টিক সরান
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $total }টির মধ্যে { $count }টি বেছে নেওয়া হয়েছে
       *[other] { $total }টির মধ্যে { $count }টি বেছে নেওয়া হয়েছে
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (ডাউনলোড করা যাবে না)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = একটি নেটওয়ার্ক
video-one-network-tip = ভিডিও সাইট প্রতিটি লিঙ্ক একটি ইন্টারনেট ঠিকানার জন্য সাইন করে, তাই ভিডিও সব নেটওয়ার্কে নয়, একটিতেই ডাউনলোড হয়।
video-no-ffmpeg = ffmpeg নেই: শুধু এক-ফাইলের ফরম্যাট
video-ytdlp-checking = নতুন yt-dlp আছে কি না দেখা হচ্ছে
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp { $version }-এ আপডেট হয়েছে
video-ytdlp-up-to-date = yt-dlp { $version }, আপ-টু-ডেট
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = আপডেট করা যায়নি: { $error }
video-check-update = আপডেট দেখুন
video-update-tip = এখনই নতুন yt-dlp খুঁজুন। সাইট প্রায়ই বদলায়, তাই এটি দিনে একবার নিজেও দেখে।
# Notifications: each title, then its text.
video-still-looking-title = এখনও খোঁজা হচ্ছে
video-still-looking = ভিডিওটি খোঁজা শেষ হওয়া পর্যন্ত একটু অপেক্ষা করুন।
video-cannot-download-title = এই ভিডিওটি ডাউনলোড করা যাবে না
video-nothing-chosen-title = কিছু বেছে নেওয়া হয়নি
video-nothing-chosen = অন্তত একটি ভিডিওতে টিক দিন।
video-add-failed-title = একটি ভিডিও যোগ করা যায়নি
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count }টি ভিডিও লিঙ্ক বাদ পড়েছে
       *[other] { $count }টি ভিডিও লিঙ্ক বাদ পড়েছে
    }
video-links-left-out = ভিডিও লিঙ্ক একবারে একটি করে খোলে, যাতে প্রতিটির কোয়ালিটি বেছে নিতে পারেন।

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = ব্রাউজার
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = ব্রাউজার এক্সটেনশন ডাউনলোড আর ভিডিও Rustium Downloader-এ পাঠায়। কোনো ব্রাউজারে "ঠিক করা দরকার" দেখালে "ঠিক করুন" চাপুন।
integrations-no-browser = সাপোর্ট করা কোনো ব্রাউজার পাওয়া যায়নি। Rustium কাজ করে Chrome, Edge, Brave, Opera, Vivaldi আর Firefox-এর সাথে।
integrations-get-extension = এক্সটেনশন নিন
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = { $browser }-এর এক্সটেনশনের পেজ খুলুন
integrations-repair = ঠিক করুন
integrations-repair-tip = { $browser } আবার সেট আপ করে কানেকশন পরীক্ষা করুন
integrations-repaired-title = ঠিক হয়েছে
integrations-repaired = { $browser } এখন Rustium Downloader-এ পৌঁছাতে পারে।
integrations-not-connected = { $browser } এখনও কানেক্ট হয়নি
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader নিজেকে খুঁজে পাচ্ছে না
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder-এর Quick Action
integrations-shell-explorer = ফাইল এক্সপ্লোরারের ডান-ক্লিক এন্ট্রি
integrations-shell-finder-repair-tip = Finder-এর Quick Action আবার যোগ করুন
integrations-shell-explorer-repair-tip = ফাইল এক্সপ্লোরারের ডান-ক্লিক এন্ট্রি আবার যোগ করুন
integrations-shell-ready = তৈরি
integrations-shell-not-added = যোগ করা হয়নি
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = কোনো ভিডিও বা গানে ডান-ক্লিক করে “{ $label }” বেছে নিন।
integrations-shell-added-title = যোগ হয়েছে
integrations-shell-added = স্ট্রিম করতে কোনো ভিডিও বা গানে ডান-ক্লিক করুন।
# { $error } is the reason, from the system.
integrations-shell-failed = এন্ট্রিগুলো যোগ করা যায়নি ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = স্ট্রিম করার কিছু নেই
integrations-file-gone = ফাইলটি আর সেখানে নেই।
integrations-share-failed = স্ট্রিমিং শুরু করা যায়নি
# { $name } is a file name.
integrations-share-file-failed = { $name } স্ট্রিম করা যায়নি

## Updates: the button in the status bar.

update-restart = আপডেট করতে রিস্টার্ট করুন
# { $version } is a version such as "0.5.0".
update-ready-tip = ভার্সন { $version } তৈরি: ইনস্টল করতে রিস্টার্ট করুন
update-available = ভার্সন { $version } এসেছে
update-available-tip = রিলিজ পেজ খুলুন

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = আপনার স্পিড শেয়ার করুন
# The two shapes of the picture, as on social apps.
picture-story = স্টোরি
picture-square = চৌকো
# Shown in place of the picture while it is drawn.
picture-making = ছবি তৈরি হচ্ছে
picture-note = আপনার ছবি ফোল্ডারে সেভ ও কপি হয়, পোস্টে পেস্ট করার জন্য তৈরি।
# Button.
picture-save = সেভ ও কপি করুন
# Button.
picture-cancel = বাতিল করুন
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = ফোন (মোবাইল ডেটা)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = স্পিড টেস্ট
# Above the big figure when every network was measured together.
card-all-networks = সব নেটওয়ার্ক একসাথে
# Network names on the picture.
card-net-wifi = ওয়াই-ফাই
card-net-ethernet = ইথারনেট
card-net-phone = মোবাইল ডেটা
card-net-other = নেটওয়ার্ক
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = সব একসাথে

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
ask-placeholder = ইংরেজিতে একটি কমান্ড লিখুন, যেমন { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = কথা বলতে চাপুন  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = শুনছে
# Shown beside the orb while spoken words are turned into text.
ask-thinking = বুঝে নিচ্ছে

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = সব পজ করুন
ask-cmd-resume-all = সব আবার শুরু করুন
ask-cmd-pause = { $name } পজ করুন
ask-cmd-resume = { $name } আবার শুরু করুন
ask-cmd-cancel = { $name } বাতিল করুন
ask-cmd-finish-one = { $name } কখন শেষ হবে
ask-cmd-finish-all = সব কখন শেষ হবে
ask-cmd-left = কী বাকি আছে
ask-cmd-download-copied = যা কপি করেছি তা ডাউনলোড করুন
ask-cmd-stream = { $name } টিভিতে স্ট্রিম করুন
ask-cmd-pick-stream = টিভি বা ফোনে কী দেখবেন বেছে নিন
ask-cmd-show-in-folder = { $name } তার ফোল্ডারে দেখান
ask-cmd-open-folder = ডাউনলোড ফোল্ডার খুলুন
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = স্পিড { $speed }-এ সীমিত করুন
ask-cmd-no-limit = স্পিড সীমা সরান
ask-cmd-only-wifi = শুধু ওয়াই-ফাই ব্যবহার করুন
ask-cmd-every-network = সব নেটওয়ার্ক ব্যবহার করুন
ask-cmd-help = আমি কী বলতে পারি
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = সেই ডাউনলোড
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = কোনো কমান্ড মিলছে না
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = কোনো কমান্ড মিলছে না। "{ $first }" বা "{ $second }" লিখে দেখুন

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = তালিকায় "{ $words }" নামে কোনো ডাউনলোড নেই
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = একটি স্পিডও বলুন, যেমন "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = কোনটি বাতিল করবেন বলুন, যেমন "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = কী করতে হবে বোঝা গেল না। "{ $first }" বা "{ $second }" লিখে দেখুন

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = সেই ডাউনলোড আর তালিকায় নেই
ask-nothing-downloading = কিছু ডাউনলোড হচ্ছে না
ask-paused-count =
    { $count ->
        [one] { $count }টি ডাউনলোড পজ করা হয়েছে
       *[other] { $count }টি ডাউনলোড পজ করা হয়েছে
    }
ask-nothing-paused = কিছুই পজ করা নেই
ask-resumed-count =
    { $count ->
        [one] { $count }টি ডাউনলোড আবার শুরু হয়েছে
       *[other] { $count }টি ডাউনলোড আবার শুরু হয়েছে
    }
ask-already-done = { $name } আগেই সম্পূর্ণ হয়েছে
ask-already-paused = { $name } আগেই পজ করা আছে
ask-already-downloading = { $name } আগে থেকেই ডাউনলোড হচ্ছে
ask-paused-one = { $name } পজ করা হয়েছে
ask-resumed-one = { $name } আবার শুরু হয়েছে
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } আগেই সম্পূর্ণ হয়েছে। এর মেনু থেকে সরাতে পারেন
ask-cancelled = { $name } বাতিল করা হয়েছে
ask-finish-done = { $name } সম্পূর্ণ হয়েছে
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } শেষ হতে প্রায় { $time } লাগবে
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } পজ করা আছে, আরও { $size } বাকি
ask-finish-paused = { $name } পজ করা আছে
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } থেমে গেছে: { $reason }
ask-finish-queued = { $name } নিজের পালার অপেক্ষায়
ask-finish-starting = { $name } শুরু হচ্ছে, এখনও সময় জানা নেই
# { $time } is a time from "About a time" below.
ask-all-finish-in = সব শেষ হতে প্রায় { $time } লাগবে
ask-all-no-time =
    { $count ->
        [one] { $count }টি ডাউনলোড চলছে, এখনও সময় জানা নেই
       *[other] { $count }টি ডাউনলোড চলছে, এখনও সময় জানা নেই
    }
ask-nothing-left = কিছু বাকি নেই। সব সম্পূর্ণ
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] { $count }টি ডাউনলোড বাকি
       *[other] { $count }টি ডাউনলোড বাকি
    }
ask-left-size =
    { $count ->
        [one] { $count }টি ডাউনলোড বাকি, আরও { $size }
       *[other] { $count }টি ডাউনলোড বাকি, আরও { $size }
    }
ask-left-time =
    { $count ->
        [one] { $count }টি ডাউনলোড বাকি, প্রায় { $time }
       *[other] { $count }টি ডাউনলোড বাকি, প্রায় { $time }
    }
ask-left-size-time =
    { $count ->
        [one] { $count }টি ডাউনলোড বাকি, আরও { $size }, প্রায় { $time }
       *[other] { $count }টি ডাউনলোড বাকি, আরও { $size }, প্রায় { $time }
    }
ask-no-link = ক্লিপবোর্ডে কোনো ডাউনলোড লিঙ্ক নেই
ask-bad-link = এই লিঙ্কটি ডাউনলোড করা যাবে না
ask-started-count =
    { $count ->
        [one] { $count }টি ডাউনলোড শুরু হয়েছে
       *[other] { $count }টি ডাউনলোড শুরু হয়েছে
    }
ask-still-downloading = { $name } এখনও ডাউনলোড হচ্ছে
ask-cant-play = { $name } টিভিতে চালানো যাবে না
ask-streaming = { $name } স্ট্রিম হচ্ছে
ask-nothing-to-watch = দেখার মতো কিছু এখনও সম্পূর্ণ হয়নি
ask-pick-watch = কী দেখবেন বেছে নিন
# The download's file was shown in its folder.
ask-showing = { $name } দেখানো হচ্ছে
ask-opened-folder = ডাউনলোড ফোল্ডার খোলা হয়েছে
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = স্পিড সীমা { $speed }
ask-limit-off = কোনো স্পিড সীমা নেই
ask-no-wifi = এই কম্পিউটারে কোনো ওয়াই-ফাই নেটওয়ার্ক নেই
ask-only-wifi-done = শুধু ওয়াই-ফাই ব্যবহার হচ্ছে
# Every network was turned on, and the computer has only one.
ask-one-network = আপনার একমাত্র নেটওয়ার্ক ব্যবহার হচ্ছে
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] সব { $count }টি নেটওয়ার্ক ব্যবহার হচ্ছে
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = "{ $first }", "{ $second }" বা "{ $third }" লিখে দেখুন

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = এক মিনিট
ask-about-minutes =
    { $count ->
        [one] { $count } মিনিট
       *[other] { $count } মিনিট
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = ঠিক শোনা যায়নি। গোল বোতাম চেপে কথা বলুন
# Words were heard but no command in them.
ask-heard-no-command = কোনো কমান্ড শোনা যায়নি
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = { $name } বাতিল করতে { $key } চাপুন
ask-mic-off = সিস্টেম সেটিংসে Rustium-এর মাইক্রোফোন অ্যাক্সেস বন্ধ আছে
ask-no-mic = কোনো মাইক্রোফোন পাওয়া যায়নি
# { $error } is the reason, from the system, in English.
ask-hear-failed = শোনা যায়নি: { $error }
ask-voice-busy = ভয়েস মডেল এখন ব্যস্ত
ask-voice-load-failed = ভয়েস মডেল লোড করা যায়নি

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Rustium-এর সাথে কথা বলুন
ask-offer-text = ভয়েস এই কম্পিউটারেই চলে। Rustium একবার GitHub-এর sherpa-onnx প্রজেক্ট থেকে একটি ছোট ইংরেজি স্পিচ মডেল ({ $size }, Moonshine Tiny, MIT লাইসেন্স) আনে, সেটি যাচাই করে নিজের ফোল্ডারে রাখে। আপনি যা বলেন তা কখনও সেভ হয় না, কোথাও পাঠানোও হয় না।
# Button. Two spaces before the size.
ask-offer-turn-on = ভয়েস চালু করুন  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = আবার চেষ্টা করুন  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = ভয়েস মডেল একবার আনুন
# Button that closes the card.
ask-offer-not-now = এখন নয়
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = লিখেই কমান্ড দিন  { $key } চাপলে বার বন্ধ হয়
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = ভয়েস চালু করুন  { $size }, এই কম্পিউটারেই থাকে
# Tooltip on that link.
ask-voice-on-tip = অফলাইনে মুখে কমান্ড বলুন
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = কথা বলতে গোল বোতাম বা { $keys } চাপুন
ask-voice-stop = বলা শেষ হলে গোল বোতাম আবার চাপুন
# Link at the foot of the bar.
ask-voice-off = ভয়েস বন্ধ করুন
# Tooltip on that link.
ask-voice-off-tip = ভয়েস মডেল মুছুন
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = ভয়েস মডেল আনা হচ্ছে  { $percent }%
ask-voice-checking = ভয়েস মডেল যাচাই হচ্ছে
# Beside the orb once the voice model is in place.
ask-voice-ready = ভয়েস তৈরি। গোল বোতাম চেপে কথা বলুন
# After Turn voice off.
ask-voice-removed = ভয়েস বন্ধ। মডেলটি মুছে ফেলা হয়েছে

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } বেছে নিন
# { $key } is the Enter key's name.
ask-keys-run = { $key } চালান
# { $key } is the Esc key's name.
ask-keys-close = { $key } বন্ধ করুন
ask-keys-cancel = { $key } বাতিল করুন

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = কোনো ডেটা ফোল্ডার নেই
ask-model-folder-failed = ভয়েস ফোল্ডার তৈরি করা যায়নি: { $error }
ask-model-start-failed = ডাউনলোড শুরু করা যায়নি: { $error }
ask-model-unreachable = GitHub-এ পৌঁছানো যায়নি: { $error }
ask-model-save-failed = ভয়েস মডেল সেভ করা যায়নি: { $error }
ask-model-stopped = ডাউনলোড থেমে গেছে: { $error }
ask-model-too-big = ফাইলটি ভয়েস মডেলের যতটা হওয়ার কথা, তার চেয়ে বড় ছিল
ask-model-bad-fingerprint = ফাইলটি ভয়েস মডেলের ফিঙ্গারপ্রিন্টের সাথে মেলেনি, তাই সেটি ফেলে দেওয়া হয়েছে
ask-model-unpack-failed = ভয়েস মডেল আনপ্যাক করা যায়নি: { $error }
ask-model-open-failed = ভয়েস মডেল খোলা যায়নি: { $error }
ask-model-read-failed = ভয়েস মডেল পড়া যায়নি: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = ভয়েস মডেলের { $file }-এর সাইজ ভুল
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = ভয়েস মডেলের { $file } তার ফিঙ্গারপ্রিন্টের সাথে মেলেনি
ask-model-missing-file = ভয়েস মডেলে একটি ফাইল ছিল না
ask-model-place-failed = ভয়েস মডেল ঠিক জায়গায় রাখা যায়নি: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = সংযুক্ত
handoff-state-add = এক্সটেনশন যোগ করুন
handoff-state-repair = ঠিক করা দরকার
handoff-detail-cant-reach = { $browser } Rustium Downloader-এ পৌঁছাতে পারছে না: { $why }।
handoff-detail-version = এক্সটেনশন { $version }, শেষ যোগাযোগ { $ago }।
handoff-detail-heard = শেষ যোগাযোগ { $ago }।
handoff-detail-still-added = শেষ যোগাযোগ { $ago }। এক্সটেনশনটি কি এখনও { $browser }-এ যোগ করা আছে?
handoff-detail-ready = Rustium Downloader { $browser }-এর জন্য তৈরি। শেষ করতে এক্সটেনশন যোগ করুন।
handoff-ago-now = এইমাত্র
handoff-ago-minutes =
    { $count ->
        [one] { $count } মিনিট আগে
       *[other] { $count } মিনিট আগে
    }
handoff-ago-hours =
    { $count ->
        [one] { $count } ঘণ্টা আগে
       *[other] { $count } ঘণ্টা আগে
    }
handoff-ago-days =
    { $count ->
        [one] { $count } দিন আগে
       *[other] { $count } দিন আগে
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = আপনার ফোন
phone-menu-line = আপনার ফোন থেকে এই কম্পিউটারে লিঙ্ক পাঠান এবং ডাউনলোডের অগ্রগতি দেখুন।
phone-none = এখনও কোনো ফোন পেয়ার করা হয়নি।
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = ফোন পেয়ার করুন
phone-pair-another = আরেকটি ফোন পেয়ার করুন
phone-pair-tip = ফোন দিয়ে স্ক্যান করার জন্য একটি কোড দেখান
phone-remove = সরান
phone-remove-tip = এই ফোনটি সরান। লিঙ্ক পাঠাতে এটি আবার পেয়ার করতে হবে।
phone-where = ফোনে: Rustium Downloader, সেটিংস, আপনার কম্পিউটার।
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = শেষ ব্যবহার এইমাত্র
phone-used-minutes =
    { $count ->
        [one] শেষ ব্যবহার { $count } মিনিট আগে
       *[other] শেষ ব্যবহার { $count } মিনিট আগে
    }
phone-used-hours =
    { $count ->
        [one] শেষ ব্যবহার { $count } ঘণ্টা আগে
       *[other] শেষ ব্যবহার { $count } ঘণ্টা আগে
    }
phone-used-days =
    { $count ->
        [one] শেষ ব্যবহার গতকাল
       *[other] শেষ ব্যবহার { $count } দিন আগে
    }
# The pairing screen.
phone-pair-title = আপনার ফোন পেয়ার করুন
phone-pair-scan = আপনার ফোনে Rustium Downloader খুলুন, তারপর "সেটিংস" থেকে "আপনার কম্পিউটার"-এ গিয়ে এই কোডটি স্ক্যান করুন। ফোনের ক্যামেরা দিয়েও হবে।
phone-pair-once = কোডটি একবারই, 10 মিনিটের জন্য কাজ করে। আপনার ফোন আর এই কম্পিউটারকে একই ওয়াই-ফাইয়ে থাকতে হবে।
# A tick box on the pairing screen, unticked for each new code.
phone-remember = এই ফোনটি মনে রাখুন
phone-remember-line = নইলে Rustium Downloader বন্ধ হলে এই কম্পিউটার ফোনটি ভুলে যায়।
# Under a phone paired without that tick.
phone-session = Rustium Downloader বন্ধ হলে ভুলে যাবে
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = বিশ্বস্ত বাড়ির নেটওয়ার্কের জন্য: আপনার নিজের ওয়াই-ফাইয়ে এই সংযোগ এনক্রিপ্ট করা নয়।
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = { $phone }-এর সঙ্গে পেয়ার হয়েছে
phone-paired-line = এটি থেকে পাঠানো লিঙ্ক এখানে ডাউনলোড হতে শুরু করবে।
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = { $phone } থেকে
phone-no-network = এই কম্পিউটারটি কোনো হোম নেটওয়ার্কে নেই। এটিকে আপনার ফোনের একই ওয়াই-ফাইয়ে কানেক্ট করুন।
# { $error } is the computer's own reason, in English.
phone-link-failed = ফোনের জন্য সংযোগ চালু করা যায়নি: { $error }
phone-no-data-folder = Rustium Downloader তার ডেটা ফোল্ডার খুঁজে পাচ্ছে না।
