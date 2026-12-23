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
time-seconds = { $s } dtk
time-minutes = { $m } mnt
time-minutes-seconds = { $m } mnt { $s } dtk
time-hours = { $h } jam
time-hours-minutes = { $h } jam { $m } mnt
# "12.4 MB of 340 MB"
format-progress = { $done } dari { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = Min
weekday-mon = Sen
weekday-tue = Sel
weekday-wed = Rab
weekday-thu = Kam
weekday-fri = Jum
weekday-sat = Sab
month-1 = Jan
month-2 = Feb
month-3 = Mar
month-4 = Apr
month-5 = Mei
month-6 = Jun
month-7 = Jul
month-8 = Agu
month-9 = Sep
month-10 = Okt
month-11 = Nov
month-12 = Des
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
key-left = Kiri
key-right = Kanan
key-space = Spasi

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Sama dengan komputer ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Batas kecepatan
status-speed-limits-tip = Batasi kecepatan semua unduhan dan unggahan
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Batas ↓ { $down }
status-limit-up = Batas ↑ { $up }
status-limit-both = Batas ↓ { $down }  ↑ { $up }
status-no-network = Tidak ada koneksi internet

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Tambah link
shortcut-paste-link = Tempel link
shortcut-open-torrent = Buka file .torrent
shortcut-pause-all = Jeda semua
shortcut-resume-all = Lanjutkan semua
shortcut-speed-limits = Batas kecepatan
shortcut-stream-mode = Tonton di TV atau ponsel
# Opens the command bar where you type or say what you want.
shortcut-ask = Tanya saja
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Jeda atau lanjutkan
shortcut-open = Buka
shortcut-reveal = Tampilkan di folder
shortcut-remove = Hapus dari daftar
shortcut-stream = Streaming ke TV atau ponsel
# Tabs of the details panel.
shortcut-tab-overview = Detail: Ringkasan
shortcut-tab-flow = Detail: Alur
shortcut-tab-files = Detail: File
shortcut-tab-trackers = Detail: Tracker
shortcut-dashboard = Dasbor
shortcut-speed-test = Tes kecepatan
shortcut-all = Semua unduhan
shortcut-active = Sedang diunduh
shortcut-completed = Selesai
shortcut-videos = Video
shortcut-music = Musik
shortcut-documents = Dokumen
shortcut-archives = Arsip
shortcut-programs = Program
shortcut-images = Gambar
shortcut-search = Cari
# The time range of the dashboard's charts.
shortcut-range-24h = Dasbor: 24 jam terakhir
shortcut-range-7d = Dasbor: 7 hari terakhir
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Aktifkan atau nonaktifkan jaringan 1
shortcut-network-2 = Aktifkan atau nonaktifkan jaringan 2
shortcut-network-3 = Aktifkan atau nonaktifkan jaringan 3
shortcut-network-4 = Aktifkan atau nonaktifkan jaringan 4
shortcut-network-5 = Aktifkan atau nonaktifkan jaringan 5
# The Esc key.
shortcut-back = Tutup detail, keluar dari mode streaming atau tur
# Switches between the light and the dark look.
shortcut-theme = Terang atau gelap
shortcut-settings = Pengaturan
shortcut-shortcuts = Pintasan keyboard
shortcut-tour = Ikuti tur
shortcut-close-settings = Tutup Pengaturan
shortcut-mac-hide = Sembunyikan Rustium Downloader (Mac)
shortcut-mac-quit = Keluar dari Rustium Downloader (Mac)
shortcut-win-minimise = Minimalkan jendela
shortcut-win-maximise = Maksimalkan jendela
shortcut-win-close = Tutup jendela
shortcut-confirm = Konfirmasi dialog
shortcut-cancel = Batalkan dialog
shortcut-tour-next = Tur: berikutnya
shortcut-tour-back = Tur: kembali
shortcut-start-stream = Mode streaming: mulai streaming

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = Unduhan
# Shortcuts that act on one download.
shortcut-group-selected = Unduhan di bawah kursor atau yang Anda pilih
shortcut-group-view = Navigasi
shortcut-group-window = Jendela dan aplikasi
shortcut-group-dialogs = Dialog, tur, dan mode streaming

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Pintasan keyboard
# Placeholder in the sheet's search field.
sheet-search-placeholder = Cari pintasan
# Shown when the search finds nothing.
sheet-no-match = Tidak ada pintasan yang cocok
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Semua pintasan di satu tempat. Arahkan kursor ke tombol mana pun untuk melihat pintasannya
# The same line on a Mac.
sheet-page-note-mac = Semua pintasan di satu tempat. ⌘ adalah tombol Command
# Button that opens the sheet over the main window.
sheet-page-open = Buka daftar pintasan
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Tampilkan daftar ini di atas jendela utama  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Periksa Pembaruan…
menu-hide-app = Sembunyikan Rustium Downloader
menu-hide-others = Sembunyikan Lainnya
menu-show-all = Tampilkan Semua
menu-quit = Keluar dari Rustium Downloader

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = Cari unduhan
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Tempel link web atau link Magnet
# Notification title; the reason comes below it.
app-link-failed-title = Link itu tidak bisa diunduh
# Notification when the last network that is on is switched off.
app-only-network-title = Ini satu-satunya jaringan Anda
app-only-network = Rustium Downloader perlu setidaknya satu jaringan untuk mengunduh.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = Tidak ada link di papan klip
app-no-link = Salin link unduhan, lalu tekan Ctrl+V di sini.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Tidak ada yang bisa di-streaming
app-cannot-stream = Yang bisa di-streaming hanya video, lagu, dan foto yang sudah selesai.

## Sidebar rows and the list's title for each view.

filter-all = Semua unduhan
filter-active = Sedang diunduh
filter-completed = Selesai

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Video
kind-music = Musik
kind-documents = Dokumen
kind-archives = Arsip
kind-programs = Program
kind-images = Gambar
kind-other = Lainnya

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Tampilan terang
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Tampilan gelap
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Berhenti memilih yang akan di-streaming
toolbar-tv-sharing = Sedang streaming di Wi-Fi Anda. Klik untuk melihat alamatnya
toolbar-tv-choose = Pilih yang akan ditonton di TV atau ponsel
toolbar-stream = Streaming

## Sidebar.

# Group headings.
sidebar-library = Pustaka
sidebar-kinds = Jenis
sidebar-networks = Jaringan
sidebar-dashboard = Dasbor
sidebar-speed-test = Tes kecepatan
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = Pakai { $name } untuk unduhan

## The download list.

# Title of the list in stream mode.
list-stream-title = Pilih yang akan di-streaming
# Line under the title in stream mode.
list-stream-order-hint = Klik yang akan diputar di TV atau ponsel, sesuai urutan putarnya. Klik lagi untuk mengeluarkannya.
# Line under the title before anything was added.
list-ready = Siap kapan saja
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
       *[other] { $count } unduhan
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
       *[other] { $count } sedang diunduh, { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = Belum ada unduhan
list-empty = Salin link di mana saja lalu tekan Ctrl+V, atau tambahkan sendiri.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Daftar ini kosong
list-empty-filtered = Unduhan yang cocok dengan tampilan ini akan muncul di sini.
# Empty list in stream mode.
list-empty-stream-title = Tidak ada yang bisa di-streaming
list-empty-stream = Video, lagu, dan foto yang sudah selesai bisa di-streaming. Semuanya akan muncul di sini.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Tempel link
list-add-link = Tambah link
list-open-torrent = Buka .torrent
# Tooltip of the Open .torrent button.
list-open-torrent-tip = Buka file .torrent

## One download in the list.

# Badges next to the name.
row-paused = Dijeda
row-queued = Menunggu
row-failed = Gagal
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
       *[other] lewat { $count } jaringan
    }
row-torrent-details = Mengambil detail torrent
row-video-details = Mengambil detail video
row-video-needs-sign-in = Perlu login: pilih browser Anda di Login pada Tambah unduhan, lalu coba lagi
row-connecting = Menghubungkan
row-checking = Memeriksa file yang tersimpan
row-finding-peers = Mencari peer
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
       *[other] { $count } peer
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } lagi
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = batas { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Buka
# Tooltips of the row's small buttons.
row-reveal-tip = Tampilkan di folder
row-resume-tip = Lanjutkan
row-retry-tip = Coba lagi
row-pause-tip = Jeda
row-remove-tip = Hapus dari daftar (file tetap disimpan)

## A download's right-click menu.

rowmenu-open = Buka
rowmenu-pause = Jeda
rowmenu-resume = Lanjutkan
# Resume for a download that failed.
rowmenu-retry = Coba lagi
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Paksa mulai
rowmenu-reconnect = Hubungkan ulang ke peer
# Checks a torrent's files on disk again.
rowmenu-recheck = Paksa periksa ulang
# Submenus for this download's own speed limits.
rowmenu-download-limit = Batas unduh
rowmenu-upload-limit = Batas unggah
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = Batas unduh: { $limit }
rowmenu-upload-limit-set = Batas unggah: { $limit }
rowmenu-no-limit = Tanpa batas
# Opens the speed limits dialog for this download.
rowmenu-set-number = Atur angka...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Koneksi
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Koneksi: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
       *[other] Otomatis ({ $count } per jaringan)
    }
rowmenu-reveal = Tampilkan di folder
rowmenu-copy-link = Salin link
rowmenu-copy-magnet = Salin link Magnet
# Opens the details panel.
rowmenu-details = Detail
rowmenu-remove-from-list = Hapus dari daftar
rowmenu-remove-delete = Hapus dari daftar dan hapus file
# Takes an unfinished download off the list.
rowmenu-remove = Hapus dari daftar
# Notification after Copy link.
rowmenu-link-copied = Link disalin ke papan klip.

## The dialog that asks before a finished file is deleted.

remove-title = Hapus file ini?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" akan dihapus dari komputer ini dan dari daftar. Tindakan ini tidak bisa dibatalkan.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Simpan file
# Button that deletes the file.
remove-delete = Hapus
remove-delete-tip = Hapus file

## The Add link dialog.

add-title = Tambah unduhan
# Note under the link field.
add-help = Unduhan dari link web dibagi ke semua jaringan yang tersambung. Link Magnet dan file .torrent diunduh sebagai torrent. Anda juga bisa menyeret file .torrent ke jendela ini.
# The same note in editions that download from video sites.
add-help-video = Unduhan dari link web dibagi ke semua jaringan yang tersambung. Link dari YouTube, Instagram, TikTok, dan situs video lain menampilkan pilihannya di sini. Link Magnet dan file .torrent diunduh sebagai torrent.
# Button.
add-open-torrent = Buka file .torrent
add-open-torrent-tip = Pilih file .torrent di komputer ini
# Buttons (each tooltip says the same).
add-cancel = Batal
add-download = Unduh

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Buka
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name } tidak bisa diunduh
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
       *[other] Ada file yang bukan file .torrent
    }
torrent-not-torrent = Hanya file .torrent yang bisa dibuka di sini. Untuk link web atau link Magnet, gunakan Tambah link.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Minimalkan
window-maximise = Maksimalkan
window-restore = Pulihkan
window-close = Tutup

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } dari { $total }
tour-welcome-title = Selamat datang di Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Mari lihat-lihat sebentar. Hanya sekitar satu menit, dan bisa diulang kapan saja lewat tombol ? di bilah judul.
tour-add-title = Tambah unduhan
tour-add = Tempel link web atau link Magnet di sini, atau buka file .torrent dari sini. Pintasannya Ctrl+N dan Ctrl+O, dan Anda bisa menyeret file .torrent ke jendela.
tour-pause-title = Jeda atau lanjutkan semuanya
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = Tombol kuning menjeda semua unduhan. Tombol hijau melanjutkan semuanya dari titik berhentinya.
tour-tv-title = Tonton di TV atau ponsel
tour-tv = Tekan TV, centang video atau hingga 20 foto di daftar, lalu pindai kode QR dengan ponsel atau buka alamatnya di browser TV.
tour-search-title = Cari unduhan
tour-search = Ketik sebagian nama untuk menyaring daftar. Ctrl+F langsung ke sini.
tour-sidebar-title = Jelajahi unduhan Anda
tour-sidebar = Tampilkan yang sedang diunduh atau sudah selesai, atau hanya video, musik, foto, dan lainnya. Di bagian bawah ada jaringan Anda: Rustium Downloader bisa membagi unduhan web ke semuanya, dan Anda bisa menonaktifkan salah satunya.
tour-details-title = Detail unduhan
tour-details = Klik unduhan mana pun untuk melihat peta bagian, kecepatan, peer, dan file-nya.
tour-replay-title = Ulangi tur ini
tour-replay = Tekan ? kapan saja untuk melihat tur ini lagi. Selamat menikmati Rustium Downloader!
# Buttons on the cards (each tooltip says the same).
tour-start = Mulai tur
tour-finish = Selesai
tour-next = Berikutnya
tour-not-now = Nanti saja
tour-skip = Lewati tur
tour-back = Kembali

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Dasbor
# Under the title while nothing downloads.
dash-summary-idle = Tidak ada yang sedang diunduh
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
       *[other] { $count } sedang diunduh, { $speed }
    }
# Button that opens the speed test.
dash-speed-test = Tes kecepatan

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Progres keseluruhan
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } lagi
dash-progress-working-out-size = Menghitung ukuran
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = Menunggu data
dash-progress-all-finished = Semua sudah selesai
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = Semua sudah terunduh
dash-progress-nothing-running = Tidak ada yang berjalan
# "it" is the glass ball.
dash-progress-start-hint = Mulai unduhan

## Dashboard card: live speed.

dash-speed-title = Kecepatan
# Under the title: what the chart covers.
dash-speed-span = 3 menit terakhir
# Above the live download and upload speeds.
dash-speed-download = Unduh
dash-speed-upload = Unggah

## Dashboard card: downloaded over time.

dash-history-title = Riwayat unduhan
# Buttons that pick what the chart covers.
dash-range-24h = 24 jam
dash-range-7d = 7 hari
# Tooltips on those buttons.
dash-range-24h-tip = 24 jam terakhir
dash-range-7d-tip = 7 hari terakhir
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = { $size } dalam 24 jam terakhir
dash-history-total-7d = { $size } dalam 7 hari terakhir

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Hasil
# Under the number of finished downloads.
dash-results-finished = Selesai
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = Bermasalah
dash-results-none-finished = Belum ada yang selesai
dash-results-none-stuck = Tidak ada yang macet
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
       *[other] { $count } perlu dicek
    }

## Dashboard card: downloaded and left.

dash-left-title = Terunduh dan tersisa
# Under the amount on disk.
dash-left-downloaded = Terunduh
# Under the amount still to come.
dash-left-to-go = Tersisa
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } lagi
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
       *[other] { $count } dijeda
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Ditambahkan per hari
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Torrent

## Dashboard card: the hours grid.

dash-busy-title = Kapan Anda mengunduh
dash-busy-note = Jam lebih terang, data lebih banyak

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Kecepatan 10 menit terakhir
dash-ridges-empty = Grafik terbentuk saat ada yang diunduh
dash-ridges-note = Makin tinggi, makin lama di kecepatan itu

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = Asal unduhan
dash-sources-empty = Situs akan muncul di sini
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Peer torrent
dash-networks-title = Per jaringan
dash-networks-empty = Tidak ada jaringan
dash-biggest-title = Unduhan terbesar

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Hari ini
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = Dalam { $time }
tile-week = 7 hari terakhir
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
       *[other] { $count } hari aktif
    }
tile-average = Rata-rata
tile-average-note = Hari ini, saat aktif
tile-peak = Tercepat
tile-peak-note = Tercepat hari ini
tile-time-left = Sisa waktu
# Stands in for the number when there is none.
tile-none = Tak ada
tile-left-idle = Tak ada yang jalan
# { $count } downloads are running.
tile-left-running =
    { $count ->
       *[other] { $count } berjalan
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
       *[other] { $running } jalan
    }, { $waiting ->
       *[other] { $waiting } antre
    }
# Time saved by downloading each file over several connections at once.
tile-saved = Hemat hingga
tile-saved-note = Membagi file
tile-connections = Koneksi
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = Tiap { $speed }
tile-connections-none = Tidak ada
tile-peers = Peer torrent
tile-peers-none = Tanpa torrent
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
       *[other] Di { $count } torrent
    }
tile-uploaded = Unggah hari ini
tile-uploaded-note = Ke peer torrent
# Uploaded against downloaded, such as "0.25".
tile-ratio = Dikembalikan
tile-ratio-note = Per 1 diunduh
# The number is a time of day, such as "14:00".
tile-busiest = Jam tersibuk
# Under "None" when nothing was downloaded.
tile-busiest-none = Dalam 24 jam
tile-added = Baru hari ini
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
       *[other] { $count } di daftar
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Sekarang
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } lalu
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Tidak ada tambahan
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
       *[other] { $count } unduhan
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Mulai
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $speed }  pada { $time }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = Riwayat kecepatan
history-hint = Klik salah satu untuk lihat grafik
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = Tertinggi { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = Tercepat
# { $time } such as "4 min".
history-ran = Berjalan { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Streaming
details-stream-photos = Streaming foto
details-stream-tip = Tonton di TV atau ponsel lewat Wi-Fi
details-close-tip = Tutup detail
# Tabs.
details-tab-overview = Ringkasan
details-tab-flow = Alur
details-tab-files = File
details-tab-trackers = Tracker
# The download's state, beside its name.
details-state-queued = Menunggu giliran
details-state-connecting = Menghubungkan
details-state-downloading = Mengunduh
details-state-paused = Dijeda
details-state-finished = Selesai
details-state-failed = Terhenti karena kesalahan
# Key under the strip that shows which parts of the file are done.
details-legend-done = Selesai
details-legend-arriving = Sedang masuk
details-legend-missing = Tidak ada
details-legend-not-yet = Belum
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
       *[other] { $count } bagian berukuran { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
       *[other] Dibagi ke { $count } koneksi
    }
details-map-resumable = Bisa dijeda dan dilanjutkan
# Said in place of the strip.
details-map-no-size = Server tidak menyebutkan ukuran file, jadi tidak ada peta bagian untuknya.
details-map-waiting = Peta bagian muncul begitu data mulai masuk.
details-map-idle = Peta bagian muncul saat unduhan ini berjalan.
# Labels over the numbers under the strip.
details-downloaded = Terunduh
details-download-speed = Kecepatan unduh
details-upload-speed = Kecepatan unggah
details-speed = Kecepatan
details-time-left = Sisa waktu
details-peers = Peer
details-seeds = Seed
details-peers-found = Peer ditemukan
details-uploaded = Diunggah
details-connections = Koneksi
details-networks = Jaringan
# The web server the file comes from.
details-server = Server
details-resume = Jeda dan lanjutkan
# When the download was added.
details-added = Ditambahkan
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (batas { $limit })
details-checking = Memeriksa file
# { $count } peers are connected.
details-peers-connected =
    { $count ->
       *[other] { $count } terhubung
    }
# Under "Pause and resume".
details-supported = Didukung
details-not-supported = Tidak didukung
# Under "Added".
details-added-now = baru saja
details-added-minutes =
    { $count ->
       *[other] { $count } menit lalu
    }
details-added-hours =
    { $count ->
       *[other] { $count } jam lalu
    }
details-added-days =
    { $count ->
       *[other] { $count } hari lalu
    }
details-files-empty = Daftar file datang bersama detail torrent dari peer lain.
details-trackers-empty = Torrent ini tidak punya tracker, jadi Rustium Downloader mencari peer lewat jaringan DHT.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Jaringan
flow-caption-connections = Koneksi
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
       *[other] terbuka
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
       *[other] terpakai
    }
flow-caption-file = File
flow-caption-files = File
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = dari { $size }
flow-caption-peers = Peer
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
       *[other] terhubung
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
       *[other] mengirim data
    }
flow-caption-pieces = Bagian
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = dari { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Koneksi { $number }
flow-earlier-connections = Koneksi sebelumnya
flow-other-connections = Koneksi lain
# Peers grouped together after the busiest few.
flow-other-peers = Peer lain
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
       *[other] { $count } file lain
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Bagian
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Mengirim
flow-sent = Terkirim
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
       *[other] { $figure } · { $count } peer
    }
flow-nothing-received = Belum ada yang diterima dari peer
flow-nothing-sent = Belum ada yang dikirim ke peer lain
# Said in place of the picture.
flow-empty-torrent = Alur muncul begitu peer mulai mengirim data.
flow-empty-web = Alur muncul begitu data mulai masuk.
flow-empty-video = Unduhan video memakai satu jaringan, jadi tidak ada pembagian untuk ditampilkan.
flow-empty-idle = Alur tampil saat unduhan ini berjalan.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Pengaturan Rustium Downloader
# The title at the top of the Settings window.
settings-title = Pengaturan
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Versi { $version }
settings-section-general = Umum
settings-section-downloads = Unduhan
settings-section-networks = Jaringan
settings-section-browser = Browser
settings-section-video-sites = Situs video
settings-section-torrents = Torrent
settings-section-sharing = TV dan ponsel
settings-section-shortcuts = Pintasan
settings-section-help = Bantuan dan tur
settings-section-updates = Pembaruan
settings-section-about = Tentang
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Cari pintasan
# Row title, shared by the torrent port and the home sharing port.
settings-port = Port

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Ubah
# Tooltip of the Change button.
settings-folder-change-tip = Pilih folder lain
# Tooltip of the folder icon button.
settings-folder-open-tip = Buka folder ini
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Pakai folder utama lagi
# Button in the system's folder picker.
settings-folder-pick = Pakai folder ini

## Settings > General

settings-general-line = Cara Rustium Downloader dibuka, ditutup, dan memberi kabar
# Card title.
settings-general-starting = Membuka dan menutup
# Switch on a Mac.
settings-general-start-mac = Jalankan saat Mac menyala
# Switch on Windows.
settings-general-start-computer = Jalankan saat komputer menyala
settings-general-start-note = Terbuka diam-diam di latar belakang saat Anda masuk, agar unduhan berlanjut lagi
settings-general-tray = Tutup ke baki sistem
settings-general-tray-note = Aplikasi dan unduhannya tetap berjalan saat jendela ditutup
# Card title.
settings-general-notifications = Notifikasi
settings-general-notify = Beri tahu saat unduhan selesai
settings-general-notify-note = Notifikasi singkat di pojok jendela
settings-general-language = Bahasa
settings-general-language-note = Bahasa tampilan aplikasi

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
       *[other] { $count } unduhan selesai
    }

## Settings > Downloads

settings-downloads-line = Tempat file yang selesai disimpan dan seberapa keras Rustium bekerja
# Card title.
settings-downloads-where = Lokasi file
settings-downloads-main = Folder utama
settings-downloads-main-note = Semua file masuk ke sini, kecuali jenisnya punya folder sendiri
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Sama dengan folder utama
# Card title.
settings-downloads-speed = Kecepatan dan ketahanan
# How many downloads run at the same time.
settings-downloads-at-once = Unduhan sekaligus
settings-downloads-at-once-note = Sisanya menunggu giliran di antrean
settings-downloads-connections = Koneksi di tiap jaringan
settings-downloads-connections-note = Tiap unduhan web membuka sebanyak ini di setiap jaringan yang aktif
settings-downloads-retries = Percobaan ulang
settings-downloads-retries-note = Berapa kali koneksi yang terputus mencoba lagi sebelum menyerah
settings-downloads-apply-note = Perubahan langsung berlaku. Unduhan yang sedang berjalan memakai jumlah koneksi baru dalam beberapa detik.

## Settings > Video sites (only in editions with video sites)

settings-video-line = Untuk link dari YouTube, Instagram, Facebook, TikTok, dan X
# Card title.
settings-video-saving = Menyimpan video
settings-video-folder = Folder
settings-video-folder-own = Video dari situs disimpan di sini
settings-video-folder-same = Sama dengan folder Video Anda
settings-video-quality = Kualitas
settings-video-quality-note = Dipakai saat link punya beberapa pilihan. Anda tetap bisa memilih yang lain untuk satu video
settings-video-rights = Unduh hanya yang berhak Anda simpan. Beberapa situs tidak mengizinkan unduhan dalam ketentuannya.

## Settings > Networks

settings-networks-line = Rustium bisa mengambil satu file lewat semua koneksi yang Anda punya
# Card title.
settings-networks-all = Semua jaringan sekaligus
# Switch.
settings-networks-combine = Gabungkan jaringan
settings-networks-combine-note = Membagi tiap unduhan web ke Wi-Fi, Ethernet, dan ponsel yang tersambung sekaligus
# Row title, before a choice of networks.
settings-networks-only = Hanya pakai
settings-networks-only-note = Unduhan hanya lewat jaringan ini
# Card title.
settings-networks-yours = Jaringan Anda
settings-networks-none = Belum ada jaringan yang ditemukan. Unduhan memakai koneksi biasa komputer ini.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } ditransfer
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
       *[other] { $ip }  ·  dipakai { $count } unduhan
    }
settings-networks-last-on = Jaringan terakhir yang aktif selalu tetap aktif, agar unduhan punya jalur keluar. Torrent memakai rute biasa komputer.

## Settings > Browser

settings-browser-line = Klik kanan link mana pun lalu pilih “Unduh dengan Rustium Downloader”
# Card title.
settings-browser-card = Ekstensi di tiap browser
# A browser's state.
settings-browser-connected = Terhubung
settings-browser-not-connected = Tidak terhubung
settings-browser-not-installed = Tidak ada di komputer ini
# The extension worked in this browser before and something broke since.
settings-browser-broken = Tidak berfungsi
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } tidak bisa lagi terhubung ke Rustium Downloader.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Segera hadir
settings-browser-firefox-note = Firefox hanya menambahkan add-on yang sudah diperiksa Mozilla. Add-on kami sedang dalam perjalanan.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Hubungkan
settings-browser-connect-tip = Siapkan { $browser } dan tambahkan ekstensi
settings-browser-reinstall = Pasang ulang
settings-browser-reinstall-tip = Siapkan ulang { $browser } dan tambahkan ekstensi lagi
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Browser lain berbasis Chromium
settings-browser-other-note = Tambahkan ekstensi secara manual. Cara ini berfungsi di sebagian besar browser itu.
settings-browser-get-file = Dapatkan file ekstensi
settings-browser-get-file-tip = Simpan ekstensi dan lihat cara menambahkannya
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Klik kanan pada file
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Tambahkan lagi
settings-browser-privacy = Ekstensi meneruskan link langsung ke aplikasi di komputer ini. Ekstensi tidak membuka port jaringan dan tidak mengirim apa pun ke tempat lain.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Tambahkan ekstensi ke { $browser }
ext-steps-title-other = Tambahkan ekstensi ke browser Anda
ext-steps-open = Di { $browser }, buka { $page }.
ext-steps-open-other = Buka halaman ekstensi browser Anda. Di sebagian besar browser, alamatnya { $page }.
ext-steps-open-button = Buka halaman
ext-steps-open-tip = Buka { $page } di { $browser }
ext-steps-developer = Aktifkan Mode developer.
ext-steps-load = Klik “Muat yang belum dibuka”, lalu pilih folder ini:
ext-steps-show-folder = Tampilkan folder
ext-steps-show-folder-tip = Buka folder berisi ekstensi
ext-steps-done = Lalu kembali ke sini: { $browser } akan menampilkan Terhubung setelah ekstensinya terpasang.
ext-steps-done-other = Lalu klik tombol ekstensi di browser Anda: ekstensi akan menampilkan Terhubung setelah tersambung ke Rustium Downloader.
ext-steps-github = Ekstensi yang sama disertakan di setiap rilis di GitHub, beserta checksum SHA-256-nya.
ext-steps-github-button = Halaman rilis
ext-steps-github-tip = Buka halaman rilis di GitHub
# { $error } is the computer's own reason, in English.
ext-save-failed = Tidak dapat menyimpan ekstensi: { $error }
ext-open-failed = Tidak dapat membuka { $browser }: { $error }

## Settings > Torrents

settings-torrents-line = Link Magnet dan file .torrent
# Card title.
settings-torrents-peers = Mencari peer
# Switch.
settings-torrents-incoming = Izinkan peer terhubung ke Anda
settings-torrents-incoming-note = Membantu torrent yang peer-nya sedikit. Komputer Anda mungkin meminta izin akses jaringan
# Note under the port.
settings-torrents-later = Berlaku saat Rustium Downloader dibuka lagi
settings-torrents-dht = DHT
settings-torrents-dht-note = Mencari peer tanpa tracker. Berlaku saat Rustium Downloader dibuka lagi
# Card title.
settings-torrents-seeding = Mengunggah setelah selesai
settings-torrents-seeding-note = Rustium keluar dari swarm begitu torrent selesai. Batas ini sudah disimpan dan baru berlaku setelah Rustium bisa terus mengunggah usai torrent selesai.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Terus mengunggah sampai sudah mengirim balik
settings-torrents-ratio-none = Langsung berhenti
settings-torrents-ratio-half = Setengahnya
settings-torrents-ratio-all = Seluruhnya
settings-torrents-ratio-twice = Dua kali lipat
# Row title; the choices below are times.
settings-torrents-time = Atau paling lama
settings-torrents-time-none = Tanpa batas
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
       *[other] { $count } jam
    }

## Settings > TV and phone

settings-sharing-line = Tonton hasil unduhan di browser mana pun pada Wi-Fi yang sama
# Card title.
settings-sharing-home = Streaming di rumah
settings-sharing-name = Nama di TV dan ponsel
settings-sharing-name-note = Biarkan kosong untuk memakai nama komputer ini
settings-sharing-port-note = Jika sudah dipakai, Rustium mencoba beberapa port berikutnya
settings-sharing-apply = Perubahan berlaku saat Anda mulai streaming lagi.
# Card title.
settings-sharing-privacy = Privasi di Wi-Fi
settings-sharing-privacy-note = Selama streaming aktif, siapa pun di Wi-Fi yang sama bisa membuka file yang Anda pilih, dan hanya file itu. Lakukan streaming di rumah atau di kantor, dan hentikan saat memakai Wi-Fi publik. Tidak ada yang keluar dari jaringan Anda.

## Settings > Help and tour

settings-help-line = Panduan singkat untuk tiap bagian Rustium Downloader
settings-help-tour = Tur terpandu
settings-help-tour-note = Menunjukkan tiap bagian jendela utama, satu per satu
# Button.
settings-help-tour-button = Ikuti tur
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = Tur satu menit keliling jendela utama  { $key }
# Button above a guide.
settings-help-back = Semua panduan
settings-help-back-tip = Kembali ke daftar panduan
# Settings > Help: a card for when something goes wrong.
settings-help-report = Ada masalah?
settings-help-report-note = Salin laporan tentang apa yang dilakukan aplikasi akhir-akhir ini, lalu tempel ke email atau pesan. Isinya situs dan kecepatan, tidak pernah link lengkap, nama file, atau folder.
# Button.
settings-help-report-button = Salin laporan
# The button's label for a moment after it is pressed.
settings-help-report-copied = Disalin
# Tooltip of the button.
settings-help-report-tip = Menaruh laporan di papan klip. Tidak ada yang terkirim dengan sendirinya.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = Tambah unduhan
help-add-line = Link, link yang ditempel, dan file yang diseret
help-add-step-1 = Salin link unduhan di mana saja, lalu tekan Ctrl+V di aplikasi. Unduhan langsung dimulai.
help-add-step-2 = Atau tekan tombol + (Ctrl+N), tempel link-nya, lalu tekan Unduh.
help-add-step-3 = Seret file .torrent ke jendela, atau buka dengan Ctrl+O.
help-add-step-4 = File yang selesai masuk ke folder Unduhan. Di Pengaturan > Unduhan, tiap jenis file bisa diberi folder sendiri.
help-pause-title = Jeda, lanjutkan, dan coba lagi
help-pause-line = Unduhan berlanjut dari titik berhentinya
help-pause-step-1 = Jeda satu unduhan dengan tombol jedanya, atau tekan Ctrl+P saat kursor ada di atasnya.
help-pause-step-2 = Jeda semua (Ctrl+Shift+P) dan Lanjutkan semua (Ctrl+Shift+R) ada di bilah judul.
help-pause-step-3 = Unduhan yang gagal menampilkan tombol coba lagi. Tutup Rustium kapan saja: unduhan yang belum selesai akan kembali dalam keadaan dijeda.
help-networks-title = Semua jaringan sekaligus
help-networks-line = Wi-Fi, Ethernet, dan ponsel untuk satu file
help-networks-step-1 = Sambungkan jaringan kedua: Ethernet, atau ponsel Anda lewat tethering USB.
help-networks-step-2 = Rustium menemukannya dalam beberapa detik dan membagi tiap unduhan web ke semuanya.
help-networks-step-3 = Nonaktifkan jaringan di bilah samping, atau matikan Gabungkan jaringan di Pengaturan > Jaringan untuk memakai satu saja.
help-networks-step-4 = Bilah status menampilkan warna dan kecepatan tiap jaringan.
help-tv-title = Tonton di TV atau ponsel
help-tv-line = Streaming video, lagu, dan foto yang sudah selesai
help-tv-step-1 = Tekan tombol TV (Ctrl+T). Daftar menampilkan yang bisa di-streaming.
help-tv-step-2 = Centang video atau lagu, atau hingga 20 foto, lalu tekan Mulai streaming.
help-tv-step-3 = Pindai kode QR dengan ponsel, atau buka alamatnya di browser TV. Keduanya harus di Wi-Fi yang sama.
help-tv-step-4 = Tekan tombol TV lagi untuk menghentikan streaming.
help-torrents-title = Torrent
help-torrents-line = Link Magnet dan file .torrent
help-torrents-step-1 = Tempel link Magnet seperti link lain, atau buka file .torrent.
help-torrents-step-2 = Klik kanan torrent untuk menghubungkan ulang ke peer, memeriksa ulang datanya, atau memaksanya mulai.
help-torrents-step-3 = Panel detail menampilkan peer, file, dan tracker-nya.
help-limits-title = Batas kecepatan
help-limits-line = Sisakan ruang untuk yang lain
help-limits-step-1 = Tekan Batas kecepatan di bilah status (Ctrl+L) untuk membatasi semua unduhan dan unggahan.
help-limits-step-2 = Klik kanan satu unduhan untuk memberinya batas sendiri, atau mengubah jumlah koneksi yang dipakainya.
help-dashboard-title = Dasbor
help-dashboard-line = Berapa banyak, seberapa cepat, dan dari mana
help-dashboard-step-1 = Buka dari bagian atas bilah samping (Ctrl+0).
help-dashboard-step-2 = Lihat progres keseluruhan, kecepatan beberapa menit terakhir, dan apa yang Anda unduh per hari atau per jam.
help-extension-title = Ekstensi browser
help-extension-line = Klik kanan link mana pun di browser Anda
help-extension-step-1 = Di Pengaturan > Browser, tekan Hubungkan di samping browser Anda.
help-extension-step-2 = Klik kanan link, gambar, atau video, lalu pilih “Unduh dengan Rustium Downloader”.
help-extension-step-3 = Jika browser berhenti berfungsi, tekan Pasang ulang di sana.
help-video-title = Video dari situs
help-video-line = YouTube, Instagram, Facebook, TikTok, dan X
help-video-step-1 = Salin link halamannya dan tempel ke Rustium.
help-video-step-2 = Pilih kualitas, atau Audio saja. Pilihan bawaannya diatur di Pengaturan > Situs video.
help-video-step-3 = Untuk playlist, centang video yang Anda inginkan.
help-keys-title = Pintasan keyboard
help-keys-line = Semua pintasan, dan tempat menemukannya
help-keys-step-1 = Arahkan kursor ke tombol mana pun untuk melihat fungsinya dan pintasannya.
help-keys-step-2 = Tekan Ctrl+/ untuk daftar lengkap, atau buka Pengaturan > Pintasan dan cari di sana.

## Settings > Updates

updates-line = Versi baru diambil dari rilis Rustium Downloader di GitHub
# Before the version number, such as "This version 0.1.0".
updates-this-version = Versi ini
updates-not-checked = Belum diperiksa
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Terakhir diperiksa hari ini pukul { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Terakhir diperiksa pada { $date }
updates-checked-earlier = Terakhir diperiksa beberapa waktu lalu
# While it asks GitHub.
updates-checking = Memeriksa
updates-latest = Anda memakai versi terbaru
# { $version } is the new version, such as "0.2.0".
updates-newer = Versi { $version } sudah tersedia
# Button.
updates-get = Dapatkan
updates-get-tip = Membuka halaman rilis
# Button.
updates-check-now = Periksa sekarang
updates-check-now-tip = Tanyakan versi terbaru ke GitHub
# Switch.
updates-automatic = Periksa otomatis
updates-automatic-note = Sekali sehari saat Rustium Downloader dibuka. Tidak ada data tentang Anda yang dikirim
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = Versi baru tersedia
# { $version } is the new version, such as "0.2.0".
updates-ready = Versi { $version } sudah siap. Lihat di Pengaturan, Pembaruan.
# When a check fails.
updates-error-unreadable = GitHub mengirim jawaban yang tidak bisa dibaca Rustium
updates-error-no-curl = Komputer ini tidak punya curl untuk memeriksa
updates-error-none-published = Belum ada rilis yang diterbitkan
updates-error-unreachable = Rustium tidak bisa menghubungi GitHub. Periksa koneksi lalu coba lagi

## Settings > About

about-tagline = Pengelola unduhan gratis dan open source untuk Mac dan Windows, dibuat dengan Rust
# Card title.
about-this-build = Build ini
about-version = Versi
# The day this copy was built.
about-built = Dibuat
about-commit = Commit
# When the build has no commit.
about-not-recorded = Tidak tercatat
about-licence = Lisensi
about-licence-note = Bebas dipakai, diubah, dan disebarkan
about-open-source = Komponen open source
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
       *[other] { $count } crate, masing-masing dengan lisensinya sendiri
    }
# Buttons that open and close the list of open-source parts.
about-show = Tampilkan
about-hide = Sembunyikan
about-notices-tip = Pemberitahuan pihak ketiga
# Card title.
about-find-us = Temukan kami
about-website = Situs web
about-source = Kode sumber dan laporan masalah
# Label beside "Rustium Browser".
about-coming-soon = Segera hadir
about-browser-note = Aplikasi Rustium berikutnya. Ikuti kabarnya di rustium.app.
about-support-title = Dukung Rustium
about-support-note = Rustium Downloader gratis. Donasi Anda membantu menjaganya tetap gratis
# Button.
about-support = Dukung

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = Yang akan datang
about-coming-01 = Antrean dan jadwal: mulai di malam hari, berhenti pada jam tertentu, matikan komputer setelah selesai
about-coming-02 = Pengambil link yang mengumpulkan semua link di satu halaman
about-coming-03 = Checksum untuk memastikan file yang selesai masih utuh
about-coming-04 = Jendela kecil yang tetap di atas saat Anda bekerja
about-coming-05 = Aturan per situs: header, cookie, dan proxy
about-coming-06 = Pindahkan daftar Anda dari pengelola unduhan lain
about-coming-07 = Semua jaringan sekaligus di Mac
about-coming-08 = Lebih banyak bahasa
about-coming-09 = Baris perintah dan API lokal untuk skrip dan asisten
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = Terbaik
prefs-quality-audio-only = Audio saja

## The speed test page.

speed-title = Tes kecepatan
speed-subtitle = Seberapa cepat jaringan Anda sebenarnya
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = Unduh
speed-stage-upload = Unggah
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = Tercepat: { $name }
speed-choose-then-start = Pilih cara tes, lalu mulai
speed-press-start = Tekan Mulai untuk mengukur
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed } untuk unduhan
speed-caption-uploads = { $speed } untuk unggahan
speed-caption-idle = Ping, unduh, dan unggah, per jaringan
# Buttons and their tooltips.
speed-stop = Hentikan
speed-stop-tip = Hentikan tes
speed-start = Mulai
speed-test-again = Tes lagi
speed-start-tip = Mulai tes kecepatan
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = Tes dengan data seluler memakai hingga { $mb } MB dari kuota Anda.
# The two ways to test, each a title with a line under it.
speed-mode-every = Semua jaringan
speed-mode-every-sub = Satu per satu, lalu sekaligus
speed-mode-one = Satu jaringan
speed-mode-one-sub = Pilih yang mana
# Title of the card for all networks at once.
speed-all-together = Semua sekaligus
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = dibanding jaringan tercepat
speed-failed = Tidak dapat terhubung ke server tes kecepatan di jaringan ini
# Labels over each figure in a network's card.
speed-result-download = Unduh
speed-result-upload = Unggah
speed-result-ping = Ping
speed-result-for-downloads = Untuk unduhan
# In place of a figure that is not there yet.
speed-measuring = Mengukur
speed-not-measured = Tidak diukur
speed-waiting = Menunggu
# Button that makes the share picture, and its tooltip.
speed-share = Bagikan hasil
speed-share-tip = Buat gambar untuk media sosial: disimpan, dan disalin untuk ditempel
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = Disimpan di { $folder } dan disalin
speed-show-in-folder = Tampilkan di folder
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Diukur dengan server tes kecepatan Cloudflare. Unduhan yang sedang berjalan ikut memakai jaringan selama tes.
speed-footnote = Diukur dengan server tes kecepatan Cloudflare. Hasilnya bergantung pada komputer, jaringannya, dan waktu dalam sehari.

## The speed test's share picture: notifications once it is made.

picture-ready = Gambar kecepatan Anda sudah siap
picture-copied = Juga sudah disalin: tempel ke postingan atau chat.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = Gambar tidak bisa disalin ({ $error }). Buka dari folder untuk mempostingnya.
picture-failed = Gambar tidak bisa dibuat

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Program lain sedang memakai papan klip
clip-not-cleared = Papan klip tidak bisa dikosongkan
clip-no-memory = Memori tidak cukup untuk gambar ini
clip-not-taken = Papan klip tidak menerima gambar

## The speed limits dialog.

limits-title = Batas kecepatan
# In place of a file name when the limits are for everything.
limits-all-downloads = Semua unduhan sekaligus
limits-download = Unduh
limits-upload = Unggah
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = Kilobyte per detik
limits-unit-mb-tip = Megabyte per detik
# { $note } is one of the three limits-note messages below.
limits-help = 0 berarti tanpa batas. Gunakan tanda panah, tombol Atas dan Bawah di keyboard, atau roda mouse. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = Torrent tidak punya pembagian yang bisa dipilih: torrent mengambil bagian dari setiap peer yang ditemukan, hingga 128 sekaligus. Batasnya tidak bisa di bawah { $least }.
limits-note-web = Semua koneksi unduhan ini bersama-sama tetap di bawah batas ini.
limits-note-all = Unduhan web dan torrent bersama-sama tetap di bawah satu batas unduh. Batas unggah berlaku untuk torrent, yang mengunggah bagian yang sudah dimiliki sambil mengunduh.
limits-connections = Koneksi
# Button: the app picks the number of connections.
limits-connections-auto = Otomatis
limits-connections-auto-tip = Biarkan Rustium memilih
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
       *[other] { $count } koneksi untuk unduhan ini
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
       *[other] Jumlah bagian file yang diambil bersamaan. Otomatis memakai { $count } di tiap jaringan.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = Tanpa batas
limits-no-limit-tip = Hapus kedua batas, lalu tekan Terapkan
# Buttons; each is also its own tooltip.
limits-cancel = Batal
limits-apply = Terapkan

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium di TV Anda
tv-open-address = Buka alamat ini di browser TV, ponsel, atau laptop Anda. Perangkat itu harus terhubung ke Wi-Fi yang sama dengan komputer ini.
tv-files-shared =
    { $count ->
       *[other] { $count } file tersedia di Wi-Fi.
    }
tv-stop-sharing = Hentikan streaming
tv-stop-sharing-tip = Hentikan streaming di Wi-Fi Anda
tv-choose-files = Pilih file
tv-choose-files-tip = Pilih yang akan di-streaming
# Button; also its own tooltip.
tv-done = Selesai

## Watch on your TV or phone: the address of one shared file.

home-title = Tonton di TV atau ponsel
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Pindai dengan ponsel, atau buka alamat ini di browser mana pun pada Wi-Fi yang sama, untuk menonton { $title } sebagai slideshow.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = Pindai dengan ponsel, atau buka alamat ini di browser mana pun pada Wi-Fi yang sama untuk memutar “{ $title }”.
# { $title } is what plays, such as "4 files".
home-scan-in-order = Pindai dengan ponsel, atau buka alamat ini di browser mana pun pada Wi-Fi yang sama, untuk memutar { $title } sesuai urutan pilihan Anda.
home-tvs = TV di jaringan Anda
home-play-on-tv = Putar di TV
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = Putar di { $name }
home-play-started = Sebentar lagi akan mulai di TV.
home-play-failed = TV tidak menerimanya

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Belum ada yang dipilih
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
       *[other] { $count } file dipilih, diputar sesuai urutan ini
    }
stream-selected-video = 1 video dipilih
stream-selected-song = 1 lagu dipilih
stream-selected-file = 1 file dipilih
stream-selected-photos =
    { $count ->
       *[other] { $count } foto dipilih
    }
# The Stream button, with what it will stream.
stream-start = Streaming
stream-start-video = Streaming video
stream-start-song = Streaming lagu
stream-start-file = Streaming file
stream-start-photos =
    { $count ->
       *[other] Streaming { $count } foto
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
       *[other] Streaming { $count } file
    }
stream-start-tip = Mulai streaming
stream-cancel = Batal
stream-cancel-tip = Keluar dari mode streaming
# Notification titles.
stream-share-failed = Tidak dapat memulai streaming
# { $name } is a file name.
stream-share-file-failed = Tidak dapat streaming { $name }
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
       *[other] { $count } foto
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
       *[other] { $count } file
    }

## The Add dialog's video part.

video-look-for = Cari video di halaman ini
video-look-for-tip = Tanya yt-dlp apakah halaman ini punya video yang bisa diunduh
video-looking = Mencari video
video-try-again = Coba lagi
video-try-again-tip = Periksa link ini lagi
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
       *[other] { $count } video
    }
video-live = Siaran langsung belum bisa diunduh.
video-needs-sign-in = { $site } meminta Anda login untuk video ini. Pilih browser yang Anda pakai untuknya di Login di bawah, lalu coba lagi.
video-setup-needed = Unduhan video memerlukan beberapa program bantu gratis (yt-dlp dan alatnya), diunduh sekali: { $size }. Setiap file diperiksa sebelum dipakai.
video-setup-get = Ambil alat video
video-setup-tip = Unduh sekarang dan cocokkan setiap file dengan checksum yang diterbitkan
video-setup-running = Mengambil alat video
video-setup-progress = { $done } dari { $total }
video-setup-starting = Memulai
video-setup-failed = Alat video tidak bisa disiapkan: { $reason }
video-setup-first = Ambil alat video dulu, lalu tambahkan videonya.
video-setup-first-title = Satu langkah dulu
# Labels in front of each row of choices.
video-quality = Kualitas
video-sound-only = Audio saja
video-subtitles = Subtitel
video-sign-in = Login
# The first quality button; the others are "1080p" and the like.
video-quality-best = Terbaik
video-quality-best-tip = Gambar dan suara terbaik yang tersedia
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
       *[other] Maksimal { $count } baris gambar
    }
video-quality-unreachable-tip = Video ini tidak setajam itu
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = Perlu ffmpeg, yang tidak ditemukan; suara disimpan seperti dari situsnya
video-mp3-tip = Audio saja, sebagai file mp3
video-m4a-tip = Audio saja, sebagai file m4a (kualitas tidak berkurang)
# Subtitle choice: none.
video-subtitles-off = Nonaktif
video-subtitles-off-tip = Tanpa subtitel
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Dibuat otomatis oleh pengenalan ucapan situs
video-subtitles-file-tip = Dimasukkan ke file video
# The subtitle choice for a playlist.
video-subtitles-english = Bahasa Inggris, jika ada
# Sign-in choice: no browser.
video-sign-in-off = Nonaktif
video-sign-in-tip = Untuk video yang mengharuskan Anda login. Memakai login browser itu, dibaca hanya di komputer ini. Nonaktif kecuali Anda memilih browser.
# The playlist checklist.
video-select-all = Pilih semua
video-select-all-tip = Centang atau hapus centang semua video di daftar
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
       *[other] { $count } dari { $total } dipilih
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (tidak bisa diunduh)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = Satu jaringan
video-one-network-tip = Situs video mengunci tiap link ke satu alamat internet, jadi video diunduh lewat satu jaringan, bukan semuanya.
video-no-ffmpeg = ffmpeg tidak ada: hanya format satu file
video-ytdlp-checking = Memeriksa versi yt-dlp yang lebih baru
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp diperbarui ke { $version }
video-ytdlp-up-to-date = yt-dlp { $version }, versi terbaru
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = Gagal memperbarui: { $error }
video-check-update = Periksa pembaruan
video-update-tip = Cari yt-dlp yang lebih baru sekarang. Situs sering berubah, jadi ini juga diperiksa sekali sehari.
# Notifications: each title, then its text.
video-still-looking-title = Masih mencari
video-still-looking = Tunggu sebentar, video sedang dicari.
video-cannot-download-title = Video itu tidak bisa diunduh
video-nothing-chosen-title = Belum ada yang dipilih
video-nothing-chosen = Centang setidaknya satu video.
video-add-failed-title = Video tidak bisa ditambahkan
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
       *[other] { $count } link video dilewati
    }
video-links-left-out = Link video dibuka satu per satu, agar Anda bisa memilih kualitas masing-masing.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Browser
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = Ekstensi browser meneruskan unduhan dan video ke Rustium Downloader. Jika ada browser yang perlu diperbaiki, tekan Perbaiki.
integrations-no-browser = Tidak ada browser yang didukung. Rustium bisa dipakai dengan Chrome, Edge, Brave, Opera, Vivaldi, dan Firefox.
integrations-get-extension = Dapatkan ekstensi
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = Buka halaman ekstensi untuk { $browser }
integrations-repair = Perbaiki
integrations-repair-tip = Atur ulang { $browser } dan uji koneksinya
integrations-repaired-title = Diperbaiki
integrations-repaired = { $browser } bisa terhubung ke Rustium Downloader.
integrations-not-connected = { $browser } masih belum terhubung
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader tidak bisa menemukan dirinya sendiri
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Tindakan Cepat Finder
integrations-shell-explorer = Menu klik kanan Explorer
integrations-shell-finder-repair-tip = Tambahkan lagi Tindakan Cepat Finder
integrations-shell-explorer-repair-tip = Tambahkan lagi menu klik kanan Explorer
integrations-shell-ready = Siap
integrations-shell-not-added = Belum ditambahkan
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Klik kanan video atau lagu lalu pilih “{ $label }”.
integrations-shell-added-title = Ditambahkan
integrations-shell-added = Klik kanan video atau lagu untuk streaming.
# { $error } is the reason, from the system.
integrations-shell-failed = Tidak dapat menambahkan entri menu ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Tidak ada yang bisa di-streaming
integrations-file-gone = File itu sudah tidak ada.
integrations-share-failed = Tidak dapat memulai streaming
# { $name } is a file name.
integrations-share-file-failed = Tidak dapat streaming { $name }

## Updates: the button in the status bar.

update-restart = Mulai ulang untuk memperbarui
# { $version } is a version such as "0.5.0".
update-ready-tip = Versi { $version } sudah siap: mulai ulang untuk memasangnya
update-available = Versi { $version } sudah tersedia
update-available-tip = Buka halaman rilis

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Bagikan kecepatan Anda
# The two shapes of the picture, as on social apps.
picture-story = Cerita
picture-square = Persegi
# Shown in place of the picture while it is drawn.
picture-making = Membuat gambar
picture-note = Disimpan di folder Gambar dan disalin, siap ditempel ke postingan.
# Button.
picture-save = Simpan dan salin
# Button.
picture-cancel = Batal
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Ponsel (data seluler)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Tes kecepatan
# Above the big figure when every network was measured together.
card-all-networks = Semua jaringan sekaligus
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = Ethernet
card-net-phone = Data seluler
card-net-other = Jaringan
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = Semua sekaligus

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
ask-placeholder = Ketik perintah dalam bahasa Inggris, misalnya { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = Tekan untuk bicara  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Mendengarkan
# Shown beside the orb while spoken words are turned into text.
ask-thinking = Memproses

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Jeda semua
ask-cmd-resume-all = Lanjutkan semua
ask-cmd-pause = Jeda { $name }
ask-cmd-resume = Lanjutkan { $name }
ask-cmd-cancel = Batalkan { $name }
ask-cmd-finish-one = Kapan { $name } selesai
ask-cmd-finish-all = Kapan semuanya selesai
ask-cmd-left = Apa yang tersisa
ask-cmd-download-copied = Unduh yang saya salin
ask-cmd-stream = Streaming { $name } ke TV
ask-cmd-pick-stream = Pilih yang akan ditonton di TV atau ponsel
ask-cmd-show-in-folder = Tampilkan { $name } di foldernya
ask-cmd-open-folder = Buka folder unduhan
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Batasi kecepatan ke { $speed }
ask-cmd-no-limit = Hapus batas kecepatan
ask-cmd-only-wifi = Pakai Wi-Fi saja
ask-cmd-every-network = Pakai semua jaringan
ask-cmd-help = Apa yang bisa saya ucapkan
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = unduhan itu
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = Tidak ada perintah yang cocok
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = Tidak ada perintah yang cocok. Coba "{ $first }" atau "{ $second }"

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = Tidak ada unduhan bernama "{ $words }" di daftar
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Sebutkan kecepatannya juga, misalnya "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Sebutkan mana yang dibatalkan, misalnya "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = Kurang paham maksudnya. Coba "{ $first }" atau "{ $second }"

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = Unduhan itu sudah tidak ada di daftar
ask-nothing-downloading = Tidak ada yang sedang diunduh
ask-paused-count =
    { $count ->
       *[other] { $count } unduhan dijeda
    }
ask-nothing-paused = Tidak ada yang dijeda
ask-resumed-count =
    { $count ->
       *[other] { $count } unduhan dilanjutkan
    }
ask-already-done = { $name } sudah selesai
ask-already-paused = { $name } sudah dijeda
ask-already-downloading = { $name } sudah sedang diunduh
ask-paused-one = { $name } dijeda
ask-resumed-one = { $name } dilanjutkan
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } sudah selesai. Hapus dari daftar lewat menunya
ask-cancelled = { $name } dibatalkan
ask-finish-done = { $name } sudah selesai
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } selesai dalam sekitar { $time }
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } dijeda, { $size } lagi
ask-finish-paused = { $name } dijeda
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } terhenti: { $reason }
ask-finish-queued = { $name } sedang menunggu giliran
ask-finish-starting = { $name } baru mulai, waktunya belum diketahui
# { $time } is a time from "About a time" below.
ask-all-finish-in = Semuanya selesai dalam sekitar { $time }
ask-all-no-time =
    { $count ->
       *[other] { $count } unduhan sedang berjalan, waktunya belum diketahui
    }
ask-nothing-left = Tidak ada yang tersisa. Semua selesai
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
       *[other] { $count } unduhan tersisa
    }
ask-left-size =
    { $count ->
       *[other] { $count } unduhan tersisa, { $size } lagi
    }
ask-left-time =
    { $count ->
       *[other] { $count } unduhan tersisa, sekitar { $time }
    }
ask-left-size-time =
    { $count ->
       *[other] { $count } unduhan tersisa, { $size } lagi, sekitar { $time }
    }
ask-no-link = Tidak ada link unduhan di papan klip
ask-bad-link = Link itu tidak bisa diunduh
ask-started-count =
    { $count ->
       *[other] { $count } unduhan dimulai
    }
ask-still-downloading = { $name } masih diunduh
ask-cant-play = { $name } tidak bisa diputar di TV
ask-streaming = Streaming { $name }
ask-nothing-to-watch = Belum ada yang selesai untuk ditonton
ask-pick-watch = Pilih yang akan ditonton
# The download's file was shown in its folder.
ask-showing = Menampilkan { $name }
ask-opened-folder = Folder unduhan dibuka
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Batas kecepatan { $speed }
ask-limit-off = Tanpa batas kecepatan
ask-no-wifi = Tidak ada jaringan Wi-Fi di komputer ini
ask-only-wifi-done = Hanya memakai Wi-Fi
# Every network was turned on, and the computer has only one.
ask-one-network = Memakai satu-satunya jaringan Anda
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] Memakai { $count } jaringan sekaligus
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = Coba "{ $first }", "{ $second }", atau "{ $third }"

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = satu menit
ask-about-minutes =
    { $count ->
       *[other] { $count } menit
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = Belum terdengar apa-apa. Tekan bola lalu bicara
# Words were heard but no command in them.
ask-heard-no-command = Tidak ada perintah yang terdengar
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = Tekan { $key } untuk membatalkan { $name }
ask-mic-off = Akses mikrofon untuk Rustium dinonaktifkan di pengaturan sistem
ask-no-mic = Mikrofon tidak ditemukan
# { $error } is the reason, from the system, in English.
ask-hear-failed = Tidak dapat mendengar: { $error }
ask-voice-busy = Model suara sedang sibuk
ask-voice-load-failed = Model suara tidak bisa dimuat

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Bicara dengan Rustium
ask-offer-text = Suara diproses di komputer ini. Rustium mengambil model ucapan bahasa Inggris yang kecil sekali saja ({ $size }, Moonshine Tiny, lisensi MIT) dari proyek sherpa-onnx di GitHub, memeriksanya, dan menyimpannya di foldernya sendiri. Ucapan Anda tidak pernah disimpan atau dikirim ke mana pun.
# Button. Two spaces before the size.
ask-offer-turn-on = Aktifkan suara  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Coba lagi  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Ambil model suara sekali saja
# Button that closes the card.
ask-offer-not-now = Nanti saja
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Lanjut mengetik perintah  { $key } menutup bilah
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Aktifkan suara  { $size }, tetap di komputer ini
# Tooltip on that link.
ask-voice-on-tip = Ucapkan perintah Anda, tanpa internet
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Tekan bola atau { $keys } untuk bicara
ask-voice-stop = Tekan bola lagi setelah selesai bicara
# Link at the foot of the bar.
ask-voice-off = Nonaktifkan suara
# Tooltip on that link.
ask-voice-off-tip = Hapus model suara
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Mengambil model suara  { $percent }%
ask-voice-checking = Memeriksa model suara
# Beside the orb once the voice model is in place.
ask-voice-ready = Suara sudah siap. Tekan bola lalu bicara
# After Turn voice off.
ask-voice-removed = Suara dinonaktifkan. Model sudah dihapus

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } pilih
# { $key } is the Enter key's name.
ask-keys-run = { $key } jalankan
# { $key } is the Esc key's name.
ask-keys-close = { $key } tutup
ask-keys-cancel = { $key } batal

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = Tidak ada folder data
ask-model-folder-failed = Tidak dapat membuat folder suara: { $error }
ask-model-start-failed = Tidak dapat memulai unduhan: { $error }
ask-model-unreachable = Tidak dapat menghubungi GitHub: { $error }
ask-model-save-failed = Tidak dapat menyimpan model suara: { $error }
ask-model-stopped = Unduhan terhenti: { $error }
ask-model-too-big = File lebih besar dari ukuran model suara yang seharusnya
ask-model-bad-fingerprint = File tidak cocok dengan sidik jari model suara, jadi dibuang
ask-model-unpack-failed = Tidak dapat mengekstrak model suara: { $error }
ask-model-open-failed = Tidak dapat membuka model suara: { $error }
ask-model-read-failed = Tidak dapat membaca model suara: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = Ukuran { $file } di model suara salah
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = { $file } di model suara tidak cocok dengan sidik jarinya
ask-model-missing-file = Ada file yang hilang dari model suara
ask-model-place-failed = Tidak dapat memasang model suara: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = Terhubung
handoff-state-add = Tambahkan ekstensi
handoff-state-repair = Perlu diperbaiki
handoff-detail-cant-reach = { $browser } tidak dapat menjangkau Rustium Downloader: { $why }.
handoff-detail-version = Ekstensi { $version }, terakhir terhubung { $ago }.
handoff-detail-heard = Terakhir terhubung { $ago }.
handoff-detail-still-added = Terakhir terhubung { $ago }. Apakah ekstensi masih terpasang di { $browser }?
handoff-detail-ready = Rustium Downloader siap untuk { $browser }. Tambahkan ekstensi untuk menyelesaikan.
handoff-ago-now = baru saja
handoff-ago-minutes =
    { $count ->
       *[other] { $count } menit lalu
    }
handoff-ago-hours =
    { $count ->
       *[other] { $count } jam lalu
    }
handoff-ago-days =
    { $count ->
       *[other] { $count } hari lalu
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Ponsel Anda
phone-menu-line = Kirim link dari ponsel Anda ke komputer ini dan pantau unduhannya.
phone-none = Belum ada ponsel yang tersambung.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Sambungkan ponsel
phone-pair-another = Sambungkan ponsel lain
phone-pair-tip = Tampilkan kode untuk dipindai dengan ponsel
phone-remove = Hapus
phone-remove-tip = Hapus ponsel ini. Sambungkan lagi untuk mengirim link.
phone-where = Di ponsel: Rustium Downloader, Pengaturan, Komputer Anda.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Terakhir dipakai baru saja
phone-used-minutes =
    { $count ->
       *[other] Terakhir dipakai { $count } menit lalu
    }
phone-used-hours =
    { $count ->
       *[other] Terakhir dipakai { $count } jam lalu
    }
phone-used-days =
    { $count ->
       *[other] Terakhir dipakai { $count } hari lalu
    }
# The pairing screen.
phone-pair-title = Sambungkan ponsel Anda
phone-pair-scan = Buka Rustium Downloader di ponsel, lalu Pengaturan, Komputer Anda, dan pindai kode ini. Kamera ponsel juga bisa.
phone-pair-once = Kode ini hanya berlaku sekali, selama 10 menit. Ponsel dan komputer ini harus di Wi-Fi yang sama.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Ingat ponsel ini
phone-remember-line = Jika tidak, komputer ini melupakan ponsel saat Rustium Downloader ditutup.
# Under a phone paired without that tick.
phone-session = Dilupakan saat Rustium Downloader ditutup
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = Untuk jaringan rumah yang Anda percayai: koneksi di Wi-Fi Anda sendiri tidak dienkripsi.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = Tersambung dengan { $phone }
phone-paired-line = Link yang Anda kirim dari ponsel itu mulai diunduh di sini.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = Dari { $phone }
phone-no-network = Komputer ini tidak terhubung ke jaringan rumah. Sambungkan ke Wi-Fi yang sama dengan ponsel Anda.
# { $error } is the computer's own reason, in English.
phone-link-failed = Tidak dapat memulai koneksi untuk ponsel: { $error }
phone-no-data-folder = Rustium Downloader tidak menemukan folder datanya.
