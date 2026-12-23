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
time-seconds = { $s } sn.
time-minutes = { $m } dk.
time-minutes-seconds = { $m } dk. { $s } sn.
time-hours = { $h } sa.
time-hours-minutes = { $h } sa. { $m } dk.
# "12.4 MB of 340 MB"
format-progress = { $done } / { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = %{ $value }

## Days and months, short, for charts and dates.

weekday-sun = Paz
weekday-mon = Pzt
weekday-tue = Sal
weekday-wed = Çar
weekday-thu = Per
weekday-fri = Cum
weekday-sat = Cmt
month-1 = Oca
month-2 = Şub
month-3 = Mar
month-4 = Nis
month-5 = May
month-6 = Haz
month-7 = Tem
month-8 = Ağu
month-9 = Eyl
month-10 = Eki
month-11 = Kas
month-12 = Ara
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
key-left = Sol Ok
key-right = Sağ Ok
key-space = Ara Çubuğu

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Bilgisayarla aynı ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Hız sınırları
status-speed-limits-tip = İndirme ve yükleme hızını sınırla
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Sınır ↓ { $down }
status-limit-up = Sınır ↑ { $up }
status-limit-both = Sınır ↓ { $down }  ↑ { $up }
status-no-network = İnternet bağlantısı bulunamadı

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Link ekle
shortcut-paste-link = Link yapıştır
shortcut-open-torrent = .torrent dosyası aç
shortcut-pause-all = Tümünü duraklat
shortcut-resume-all = Tümünü devam ettir
shortcut-speed-limits = Hız sınırları
shortcut-stream-mode = TV'de veya telefonda izle
# Opens the command bar where you type or say what you want.
shortcut-ask = Sor yeter
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Duraklat veya devam ettir
shortcut-open = Aç
shortcut-reveal = Klasörde göster
shortcut-remove = Listeden kaldır
shortcut-stream = TV'ye veya telefona yayınla
# Tabs of the details panel.
shortcut-tab-overview = Ayrıntılar: Genel bakış
shortcut-tab-flow = Ayrıntılar: Akış
shortcut-tab-files = Ayrıntılar: Dosyalar
shortcut-tab-trackers = Ayrıntılar: İzleyiciler
shortcut-dashboard = Panel
shortcut-speed-test = Hız testi
shortcut-all = Tüm indirmeler
shortcut-active = İndiriliyor
shortcut-completed = Tamamlanan
shortcut-videos = Videolar
shortcut-music = Müzik
shortcut-documents = Belgeler
shortcut-archives = Arşivler
shortcut-programs = Programlar
shortcut-images = Resimler
shortcut-search = Ara
# The time range of the dashboard's charts.
shortcut-range-24h = Panel: son 24 saat
shortcut-range-7d = Panel: son 7 gün
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Ağ 1: aç veya kapat
shortcut-network-2 = Ağ 2: aç veya kapat
shortcut-network-3 = Ağ 3: aç veya kapat
shortcut-network-4 = Ağ 4: aç veya kapat
shortcut-network-5 = Ağ 5: aç veya kapat
# The Esc key.
shortcut-back = Ayrıntıları kapat, yayın modundan veya turdan çık
# Switches between the light and the dark look.
shortcut-theme = Açık veya koyu görünüm
shortcut-settings = Ayarlar
shortcut-shortcuts = Klavye kısayolları
shortcut-tour = Turu başlat
shortcut-close-settings = Ayarları kapat
shortcut-mac-hide = Rustium Downloader'ı gizle (Mac)
shortcut-mac-quit = Rustium Downloader'dan çık (Mac)
shortcut-win-minimise = Pencereyi simge durumuna küçült
shortcut-win-maximise = Pencereyi büyüt
shortcut-win-close = Pencereyi kapat
shortcut-confirm = İletişim kutusunu onayla
shortcut-cancel = İletişim kutusunu iptal et
shortcut-tour-next = Tur: ileri
shortcut-tour-back = Tur: geri
shortcut-start-stream = Yayın modu: yayını başlat

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = İndirmeler
# Shortcuts that act on one download.
shortcut-group-selected = İşaretçinin altındaki veya seçtiğiniz indirme
shortcut-group-view = Gezinme
shortcut-group-window = Pencere ve uygulama
shortcut-group-dialogs = İletişim kutuları, tur ve yayın modu

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Klavye kısayolları
# Placeholder in the sheet's search field.
sheet-search-placeholder = Kısayollarda ara
# Shown when the search finds nothing.
sheet-no-match = Eşleşen kısayol yok
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Tüm tuşlar tek yerde. Kendi tuşunu görmek için bir düğmenin üzerine gelin
# The same line on a Mac.
sheet-page-note-mac = Tüm tuşlar tek yerde. ⌘ işareti Command tuşudur
# Button that opens the sheet over the main window.
sheet-page-open = Listeyi aç
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Bu listeyi ana pencerenin üzerinde gösterir  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Güncellemeleri Denetle…
menu-hide-app = Rustium Downloader'ı Gizle
menu-hide-others = Diğerlerini Gizle
menu-show-all = Tümünü Göster
menu-quit = Rustium Downloader'dan Çık

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = İndirmelerde ara
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Bir web linki veya Magnet linki yapıştırın
# Notification title; the reason comes below it.
app-link-failed-title = Bu link indirilemiyor
# Notification when the last network that is on is switched off.
app-only-network-title = Tek ağınız bu
app-only-network = Rustium Downloader'ın indirme yapabilmesi için en az bir ağ gerekir.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = Panoda link yok
app-no-link = Bir indirme linki kopyalayın, sonra burada Ctrl+V tuşlarına basın.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Burada yayınlanacak bir şey yok
app-cannot-stream = Yalnızca tamamlanan videolar, şarkılar ve fotoğraflar yayınlanabilir.

## Sidebar rows and the list's title for each view.

filter-all = Tüm indirmeler
filter-active = İndiriliyor
filter-completed = Tamamlanan

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Videolar
kind-music = Müzik
kind-documents = Belgeler
kind-archives = Arşivler
kind-programs = Programlar
kind-images = Resimler
kind-other = Diğer

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Açık görünüm
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Koyu görünüm
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Yayınlanacakları seçmeyi bırak
toolbar-tv-sharing = Wi-Fi ağınızda yayında. Adres için tıklayın
toolbar-tv-choose = TV'de veya telefonda ne izleneceğini seç
toolbar-stream = Yayınla

## Sidebar.

# Group headings.
sidebar-library = Kitaplık
sidebar-kinds = Türler
sidebar-networks = Ağlar
sidebar-dashboard = Panel
sidebar-speed-test = Hız testi
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = İndirmelerde { $name } kullan

## The download list.

# Title of the list in stream mode.
list-stream-title = Ne yayınlanacağını seçin
# Line under the title in stream mode.
list-stream-order-hint = TV'nizde veya telefonunuzda oynatılacakları, oynatılacakları sırayla tıklayın. Çıkarmak için yeniden tıklayın.
# Line under the title before anything was added.
list-ready = Başlamaya hazır
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } öğe
       *[other] { $count } öğe
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $count } indiriliyor, { $speed }
       *[other] { $count } indiriliyor, { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = Henüz indirme yok
list-empty = Herhangi bir yerden bir link kopyalayıp Ctrl+V tuşlarına basın veya elle ekleyin.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Burada bir şey yok
list-empty-filtered = Bu görünüme uyan indirmeler burada görünür.
# Empty list in stream mode.
list-empty-stream-title = Burada yayınlanacak bir şey yok
list-empty-stream = Tamamlanan videolar, şarkılar ve fotoğraflar yayınlanabilir. Burada görünürler.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Link yapıştır
list-add-link = Link ekle
list-open-torrent = .torrent aç
# Tooltip of the Open .torrent button.
list-open-torrent-tip = .torrent dosyası aç

## One download in the list.

# Badges next to the name.
row-paused = Duraklatıldı
row-queued = Sırada
row-failed = Başarısız
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] { $count } ağ üzerinden
       *[other] { $count } ağ üzerinden
    }
row-torrent-details = Torrent bilgileri alınıyor
row-video-details = Video bilgileri alınıyor
row-video-needs-sign-in = Oturum açmak gerekiyor: İndirme ekle içindeki Oturum açma bölümünden tarayıcınızı seçip tekrar deneyin
row-connecting = Bağlanıyor
row-checking = Diskteki dosyalar kontrol ediliyor
row-finding-peers = Eşler aranıyor
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } eş
       *[other] { $count } eş
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } kaldı
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = sınır { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Aç
# Tooltips of the row's small buttons.
row-reveal-tip = Klasörde göster
row-resume-tip = Devam ettir
row-retry-tip = Tekrar dene
row-pause-tip = Duraklat
row-remove-tip = Listeden kaldır (dosya kalır)

## A download's right-click menu.

rowmenu-open = Aç
rowmenu-pause = Duraklat
rowmenu-resume = Devam ettir
# Resume for a download that failed.
rowmenu-retry = Tekrar dene
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Zorla başlat
rowmenu-reconnect = Eşlere yeniden bağlan
# Checks a torrent's files on disk again.
rowmenu-recheck = Zorla yeniden denetle
# Submenus for this download's own speed limits.
rowmenu-download-limit = İndirme sınırı
rowmenu-upload-limit = Yükleme sınırı
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = İndirme sınırı: { $limit }
rowmenu-upload-limit-set = Yükleme sınırı: { $limit }
rowmenu-no-limit = Sınır yok
# Opens the speed limits dialog for this download.
rowmenu-set-number = Sayı ayarla...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Bağlantılar
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Bağlantılar: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] Otomatik (ağ başına { $count })
       *[other] Otomatik (ağ başına { $count })
    }
rowmenu-reveal = Klasörde göster
rowmenu-copy-link = Linki kopyala
rowmenu-copy-magnet = Magnet linkini kopyala
# Opens the details panel.
rowmenu-details = Ayrıntılar
rowmenu-remove-from-list = Listeden kaldır
rowmenu-remove-delete = Kaldır ve dosyayı sil
# Takes an unfinished download off the list.
rowmenu-remove = Kaldır
# Notification after Copy link.
rowmenu-link-copied = Link panoya kopyalandı.

## The dialog that asks before a finished file is deleted.

remove-title = Bu dosya silinsin mi?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" bu bilgisayardan silinecek ve listeden kaldırılacak. Bu işlem geri alınamaz.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Dosyayı tut
# Button that deletes the file.
remove-delete = Sil
remove-delete-tip = Dosyayı sil

## The Add link dialog.

add-title = İndirme ekle
# Note under the link field.
add-help = Web linkleri bağlı olduğunuz tüm ağlara bölünür. Magnet linkleri ve .torrent dosyaları torrent olarak iner. .torrent dosyalarını pencereye de bırakabilirsiniz.
# The same note in editions that download from video sites.
add-help-video = Web linkleri bağlı olduğunuz tüm ağlara bölünür. YouTube, Instagram, TikTok ve diğer video sitelerinden gelen linklerin seçenekleri burada görünür. Magnet linkleri ve .torrent dosyaları torrent olarak iner.
# Button.
add-open-torrent = .torrent dosyası aç
add-open-torrent-tip = Bu bilgisayardaki .torrent dosyalarını seç
# Buttons (each tooltip says the same).
add-cancel = İptal
add-download = İndir

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Aç
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name } indirilemiyor
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] Bu bir .torrent dosyası değil
       *[other] Bazı dosyalar .torrent dosyası değil
    }
torrent-not-torrent = Burada yalnızca .torrent dosyaları açılabilir. Web veya Magnet linki için Link ekle'yi kullanın.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Simge durumuna küçült
window-maximise = Ekranı kapla
window-restore = Önceki boyut
window-close = Kapat

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } / { $total }
tour-welcome-title = Rustium Downloader'a hoş geldiniz
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Kısa bir tanıtım turu. Yaklaşık bir dakika sürer ve ? düğmesinden istediğiniz zaman yeniden izleyebilirsiniz.
tour-add-title = İndirme ekle
tour-add = Buraya bir web linki veya Magnet linki yapıştırın ya da buradan bir .torrent dosyası açın. Ctrl+N ve Ctrl+O kısayollarını kullanabilir, .torrent dosyalarını pencereye de bırakabilirsiniz.
tour-pause-title = Tümünü duraklat veya devam ettir
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = Turuncu düğme tüm indirmeleri duraklatır. Yeşil düğme hepsini kaldıkları yerden devam ettirir.
tour-tv-title = TV'nizde veya telefonunuzda izleyin
tour-tv = TV düğmesine basın, listede bir video veya en fazla 20 fotoğraf işaretleyin, sonra QR kodunu telefonunuzla tarayın ya da adresi TV'nizin tarayıcısında açın.
tour-search-title = İndirme bul
tour-search = Listeyi filtrelemek için adın bir kısmını yazın. Ctrl+F ile buraya gelirsiniz.
tour-sidebar-title = İndirmelerinize göz atın
tour-sidebar = İndirilmekte olanları veya tamamlananları ya da yalnızca videolarınızı, müziklerinizi, fotoğraflarınızı ve fazlasını görün. En altta ağlarınız var: Rustium Downloader bir web indirmesini hepsine bölebilir, istediğinizi kapatabilirsiniz.
tour-details-title = İndirme ayrıntıları
tour-details = Parça haritasını, hızını, eşlerini ve dosyalarını görmek için herhangi bir indirmeye tıklayın.
tour-replay-title = Turu yeniden izle
tour-replay = Bu turu yeniden görmek için istediğiniz zaman ? tuşuna basın. Rustium Downloader'ın keyfini çıkarın!
# Buttons on the cards (each tooltip says the same).
tour-start = Turu başlat
tour-finish = Bitir
tour-next = İleri
tour-not-now = Şimdi değil
tour-skip = Turu atla
tour-back = Geri

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Panel
# Under the title while nothing downloads.
dash-summary-idle = Şu an indirme yok
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $count } indiriliyor, { $speed }
       *[other] { $count } indiriliyor, { $speed }
    }
# Button that opens the speed test.
dash-speed-test = Hız testi

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Genel ilerleme
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } kaldı
dash-progress-working-out-size = Boyut hesaplanıyor
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = Veri bekleniyor
dash-progress-all-finished = Her şey tamamlandı
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = İndirilecek bir şey kalmadı
dash-progress-nothing-running = Devam eden indirme yok
# "it" is the glass ball.
dash-progress-start-hint = Bir indirme başlatın

## Dashboard card: live speed.

dash-speed-title = Hız
# Under the title: what the chart covers.
dash-speed-span = Son 3 dakika
# Above the live download and upload speeds.
dash-speed-download = İndirme
dash-speed-upload = Yükleme

## Dashboard card: downloaded over time.

dash-history-title = Zaman içinde indirilen
# Buttons that pick what the chart covers.
dash-range-24h = 24 saat
dash-range-7d = 7 gün
# Tooltips on those buttons.
dash-range-24h-tip = Son 24 saat
dash-range-7d-tip = Son 7 gün
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = Son 24 saatte { $size }
dash-history-total-7d = Son 7 günde { $size }

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Sonuçlar
# Under the number of finished downloads.
dash-results-finished = Tamamlanan
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = Sorunlu
dash-results-none-finished = Henüz tamamlanan yok
dash-results-none-stuck = Takılan indirme yok
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } indirmeye göz atın
       *[other] { $count } indirmeye göz atın
    }

## Dashboard card: downloaded and left.

dash-left-title = İndirilen ve kalan
# Under the amount on disk.
dash-left-downloaded = İndirilen
# Under the amount still to come.
dash-left-to-go = Kalan
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } kaldı
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } duraklatıldı
       *[other] { $count } duraklatıldı
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Günlük eklenenler
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Torrentler

## Dashboard card: the hours grid.

dash-busy-title = İndirme saatleriniz
dash-busy-note = Daha parlak saatlerde daha çok veri indi

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Son 10 dakikada hız
dash-ridges-empty = Bir şey indirilirken tepeler oluşur
dash-ridges-note = Yükseklik, o hızda geçen süreyi gösterir

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = Nereden geldi
dash-sources-empty = Siteler burada görünür
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Torrent eşleri
dash-networks-title = Ağa göre
dash-networks-empty = Ağ bulunamadı
dash-biggest-title = En büyük indirmeler

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Bugün
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = { $time } içinde
tile-week = Son 7 gün
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] { $count } günde
       *[other] { $count } günde
    }
tile-average = Ortalama hız
tile-average-note = Bugün, indirirken
tile-peak = En yüksek hız
tile-peak-note = Bugünkü zirve
tile-time-left = Kalan süre
# Stands in for the number when there is none.
tile-none = Yok
tile-left-idle = Çalışan yok
# { $count } downloads are running.
tile-left-running =
    { $count ->
        [one] { $count } devam ediyor
       *[other] { $count } devam ediyor
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } aktif
       *[other] { $running } aktif
    }, { $waiting ->
        [one] { $waiting } bekliyor
       *[other] { $waiting } bekliyor
    }
# Time saved by downloading each file over several connections at once.
tile-saved = Kazanılan süre
tile-saved-note = Bölerek, en fazla
tile-connections = Bağlantılar
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = Her biri { $speed }
tile-connections-none = Açık bağlantı yok
tile-peers = Torrent eşleri
tile-peers-none = Torrent yok
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] { $count } torrentte
       *[other] { $count } torrentte
    }
tile-uploaded = Yükleme
tile-uploaded-note = Bugün, eşlere
# Uploaded against downloaded, such as "0.25".
tile-ratio = Geri verilen
tile-ratio-note = 1 indirme başına
# The number is a time of day, such as "14:00".
tile-busiest = En yoğun saat
# Under "None" when nothing was downloaded.
tile-busiest-none = Son 24 saatte
tile-added = Bugün eklenen
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] Listede { $count }
       *[other] Listede { $count }
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Şimdi
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } önce
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Eklenen yok
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } indirme
       *[other] { $count } indirme
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Başlangıç
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $time }: { $speed }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = Hız geçmişi
history-hint = Grafik için birine tıklayın
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = En fazla { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = En hızlı
# { $time } such as "4 min".
history-ran = Süre: { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Yayınla
details-stream-photos = Fotoğrafları yayınla
details-stream-tip = Wi-Fi üzerinden TV'nizde veya telefonunuzda izleyin
details-close-tip = Ayrıntıları kapat
# Tabs.
details-tab-overview = Genel bakış
details-tab-flow = Akış
details-tab-files = Dosyalar
details-tab-trackers = İzleyiciler
# The download's state, beside its name.
details-state-queued = Sırasını bekliyor
details-state-connecting = Bağlanıyor
details-state-downloading = İndiriliyor
details-state-paused = Duraklatıldı
details-state-finished = Tamamlandı
details-state-failed = Hatayla durdu
# Key under the strip that shows which parts of the file are done.
details-legend-done = Tamamlanan
details-legend-arriving = Şu an geliyor
details-legend-missing = Eksik
details-legend-not-yet = Henüz yok
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $size } boyutunda { $count } parça
       *[other] { $size } boyutunda { $count } parça
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] { $count } bağlantıya bölündü
       *[other] { $count } bağlantıya bölündü
    }
details-map-resumable = Duraklatılıp devam ettirilebilir
# Said in place of the strip.
details-map-no-size = Sunucu dosyanın boyutunu bildirmedi, bu yüzden parça haritası yok.
details-map-waiting = Parça haritası, veri gelmeye başlar başlamaz görünür.
details-map-idle = Parça haritası, bu indirme çalışınca görünür.
# Labels over the numbers under the strip.
details-downloaded = İndirilen
details-download-speed = İndirme hızı
details-upload-speed = Yükleme hızı
details-speed = Hız
details-time-left = Kalan süre
details-peers = Eşler
details-seeds = Tamamına sahip
details-peers-found = Bulunan eşler
details-uploaded = Yüklenen
details-connections = Bağlantılar
details-networks = Ağlar
# The web server the file comes from.
details-server = Sunucu
details-resume = Kaldığı yerden devam
# When the download was added.
details-added = Eklendi
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (sınır { $limit })
details-checking = Dosyalar kontrol ediliyor
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } bağlı
       *[other] { $count } bağlı
    }
# Under "Pause and resume".
details-supported = Destekleniyor
details-not-supported = Desteklenmiyor
# Under "Added".
details-added-now = az önce
details-added-minutes =
    { $count ->
        [one] { $count } dakika önce
       *[other] { $count } dakika önce
    }
details-added-hours =
    { $count ->
        [one] { $count } saat önce
       *[other] { $count } saat önce
    }
details-added-days =
    { $count ->
        [one] { $count } gün önce
       *[other] { $count } gün önce
    }
details-files-empty = Dosya listesi, torrentin bilgileriyle birlikte diğer eşlerden gelir.
details-trackers-empty = Bu torrentte izleyici yok, bu yüzden Rustium Downloader eşleri DHT ağı üzerinden bulur.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Ağlar
flow-caption-connections = Bağlantılar
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] açık
       *[other] açık
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] kullanıldı
       *[other] kullanıldı
    }
flow-caption-file = Dosya
flow-caption-files = Dosyalar
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = toplam { $size }
flow-caption-peers = Eşler
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] bağlı
       *[other] bağlı
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] veri gönderdi
       *[other] veri gönderdi
    }
flow-caption-pieces = Parçalar
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = toplam { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Bağlantı { $number }
flow-earlier-connections = Önceki bağlantılar
flow-other-connections = Diğer bağlantılar
# Peers grouped together after the busiest few.
flow-other-peers = Diğer eşler
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] Diğer { $count } dosya
       *[other] Diğer { $count } dosya
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Parçalar
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Gönderiliyor
flow-sent = Gönderildi
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } eş
       *[other] { $figure } · { $count } eş
    }
flow-nothing-received = Eşlerden henüz bir şey alınmadı
flow-nothing-sent = Diğer eşlere henüz bir şey gönderilmedi
# Said in place of the picture.
flow-empty-torrent = Akış, eşler veri göndermeye başlar başlamaz görünür.
flow-empty-web = Akış, veri gelmeye başlar başlamaz görünür.
flow-empty-video = Video indirmeleri tek ağ kullanır, bu yüzden gösterilecek bir bölme yok.
flow-empty-idle = Akış, bu indirme çalışırken görünür.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader Ayarları
# The title at the top of the Settings window.
settings-title = Ayarlar
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Sürüm { $version }
settings-section-general = Genel
settings-section-downloads = İndirmeler
settings-section-networks = Ağlar
settings-section-browser = Tarayıcı
settings-section-video-sites = Video siteleri
settings-section-torrents = Torrentler
settings-section-sharing = TV ve telefon
settings-section-shortcuts = Kısayollar
settings-section-help = Yardım ve tur
settings-section-updates = Güncellemeler
settings-section-about = Hakkında
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Kısayollarda ara
# Row title, shared by the torrent port and the home sharing port.
settings-port = Bağlantı noktası

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Değiştir
# Tooltip of the Change button.
settings-folder-change-tip = Başka bir klasör seç
# Tooltip of the folder icon button.
settings-folder-open-tip = Bu klasörü aç
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Yeniden ana klasörü kullan
# Button in the system's folder picker.
settings-folder-pick = Bu klasörü kullan

## Settings > General

settings-general-line = Rustium Downloader'ın nasıl açılıp kapandığı ve sizi nasıl bilgilendirdiği
# Card title.
settings-general-starting = Açılış ve kapanış
# Switch on a Mac.
settings-general-start-mac = Mac açılınca başlat
# Switch on Windows.
settings-general-start-computer = Bilgisayar açılınca başlat
settings-general-start-note = Oturum açtığınızda arka planda sessizce açılır, böylece indirmeler kaldığı yerden devam eder
settings-general-tray = Kapatınca tepsiye küçült
settings-general-tray-note = Pencereyi kapatınca uygulama ve indirmeleri çalışmaya devam eder
# Card title.
settings-general-notifications = Bildirimler
settings-general-notify = İndirme bitince bana haber ver
settings-general-notify-note = Pencerenin köşesinde kısa bir not
settings-general-language = Dil
settings-general-language-note = Uygulamadaki yazılar

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] İndirme tamamlandı
       *[other] { $count } indirme tamamlandı
    }

## Settings > Downloads

settings-downloads-line = Tamamlanan dosyaların kaydedildiği yer ve Rustium'un ne kadar yoğun çalıştığı
# Card title.
settings-downloads-where = Dosyaların kaydedildiği yer
settings-downloads-main = Ana klasör
settings-downloads-main-note = Türünün kendi klasörü yoksa her şey buraya kaydedilir
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Ana klasörle aynı
# Card title.
settings-downloads-speed = Hız ve dayanıklılık
# How many downloads run at the same time.
settings-downloads-at-once = Aynı anda indirme
settings-downloads-at-once-note = Diğerleri sırasını bekler
settings-downloads-connections = Ağ başına bağlantı
settings-downloads-connections-note = Her web indirmesi, açık olan her ağda bu kadar bağlantı açar
settings-downloads-retries = Yeniden denemeler
settings-downloads-retries-note = Kopan bir bağlantının vazgeçmeden önce kaç kez yeniden deneyeceği
settings-downloads-apply-note = Değişiklikler hemen uygulanır. Devam eden indirmeler yeni bağlantı sayılarını birkaç saniye içinde alır.

## Settings > Video sites (only in editions with video sites)

settings-video-line = YouTube, Instagram, Facebook, TikTok ve X linkleri için
# Card title.
settings-video-saving = Videoları kaydetme
settings-video-folder = Klasör
settings-video-folder-own = Sitelerden gelen videolar buraya kaydedilir
settings-video-folder-same = Videolar klasörünüzle aynı
settings-video-quality = Kalite
settings-video-quality-note = Bir link birden çok kalite sunduğunda kullanılır. Tek bir video için yine başka birini seçebilirsiniz
settings-video-rights = Yalnızca saklama hakkınız olanı indirin. Bazı siteler kullanım koşullarında indirmeye izin vermez.

## Settings > Networks

settings-networks-line = Rustium tek bir dosyayı sahip olduğunuz tüm bağlantılar üzerinden çekebilir
# Card title.
settings-networks-all = Tüm ağlar aynı anda
# Switch.
settings-networks-combine = Ağları birleştir
settings-networks-combine-note = Her web indirmesini Wi-Fi, Ethernet ve bağlı bir telefon arasında birlikte böler
# Row title, before a choice of networks.
settings-networks-only = Yalnızca şunu kullan
settings-networks-only-note = İndirmeler yalnızca bu ağ üzerinden yapılır
# Card title.
settings-networks-yours = Ağlarınız
settings-networks-none = Henüz ağ bulunamadı. İndirmeler bu bilgisayarın her zamanki bağlantısını kullanır.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } aktarıldı
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count } indirme taşıyor
       *[other] { $ip }  ·  { $count } indirme taşıyor
    }
settings-networks-last-on = Açık olan son ağ her zaman açık kalır, böylece indirmelerin bir çıkış yolu olur. Torrentler bilgisayarın her zamanki yolunu kullanır.

## Settings > Browser

settings-browser-line = Herhangi bir linke sağ tıklayıp “Rustium Downloader ile indir” seçeneğine tıklayın
# Card title.
settings-browser-card = Her tarayıcıdaki uzantı
# A browser's state.
settings-browser-connected = Bağlı
settings-browser-not-connected = Bağlı değil
settings-browser-not-installed = Bu bilgisayarda yok
# The extension worked in this browser before and something broke since.
settings-browser-broken = Çalışmıyor
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } artık Rustium Downloader'a ulaşamıyor.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Çok yakında
settings-browser-firefox-note = Firefox yalnızca Mozilla'nın incelediği eklentileri ekler. Bizimki yolda.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Bağla
settings-browser-connect-tip = { $browser } için kurulumu yap ve uzantıyı ekle
settings-browser-reinstall = Yeniden kur
settings-browser-reinstall-tip = { $browser } için kurulumu yenile ve uzantıyı yeniden ekle
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Chromium tabanlı başka bir tarayıcı
settings-browser-other-note = Uzantıyı elle ekleyin. Çoğunda çalışır.
settings-browser-get-file = Uzantı dosyasını al
settings-browser-get-file-tip = Uzantıyı kaydet ve nasıl ekleneceğini gör
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Dosyalarda sağ tık
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Yeniden ekle
settings-browser-privacy = Uzantı, linkleri doğrudan bu bilgisayardaki uygulamaya iletir. Hiçbir ağ bağlantı noktası açmaz ve başka hiçbir yere bir şey göndermez.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Uzantıyı { $browser } tarayıcısına ekleyin
ext-steps-title-other = Uzantıyı tarayıcınıza ekleyin
ext-steps-open = { $browser } tarayıcısında { $page } adresini açın.
ext-steps-open-other = Tarayıcınızın uzantılar sayfasını açın. Çoğu tarayıcıda bu sayfa { $page } adresindedir.
ext-steps-open-button = Sayfayı aç
ext-steps-open-tip = { $page } adresini { $browser } tarayıcısında aç
ext-steps-developer = Geliştirici modunu açın.
ext-steps-load = “Paketlenmemiş öğe yükle” seçeneğine tıklayın, ardından bu klasörü seçin:
ext-steps-show-folder = Klasörü göster
ext-steps-show-folder-tip = Uzantının bulunduğu klasörü aç
ext-steps-done = Ardından buraya dönün: Uzantı eklenince { $browser } için Bağlı görünür.
ext-steps-done-other = Ardından tarayıcınızda uzantının düğmesine tıklayın: Rustium Downloader'a ulaştığında Bağlı yazar.
ext-steps-github = Aynı uzantı, SHA-256 kontrolüyle birlikte GitHub'daki her sürümde yer alır.
ext-steps-github-button = Sürüm sayfası
ext-steps-github-tip = GitHub'daki sürüm sayfasını aç
# { $error } is the computer's own reason, in English.
ext-save-failed = Uzantı kaydedilemedi: { $error }
ext-open-failed = { $browser } açılamadı: { $error }

## Settings > Torrents

settings-torrents-line = Magnet linkleri ve .torrent dosyaları
# Card title.
settings-torrents-peers = Eş bulma
# Switch.
settings-torrents-incoming = Eşlerin size bağlanmasına izin ver
settings-torrents-incoming-note = Az eşi olan torrentlere yardımcı olur. Bilgisayarınız ağda buna izin vermenizi isteyebilir
# Note under the port.
settings-torrents-later = Rustium Downloader yeniden açıldığında uygulanır
settings-torrents-dht = DHT
settings-torrents-dht-note = İzleyici olmadan eş bulur. Rustium Downloader yeniden açıldığında uygulanır
# Card title.
settings-torrents-seeding = Bittikten sonra yükleme
settings-torrents-seeding-note = Rustium, bir torrent biter bitmez sürüden ayrılır. Bu sınırlar şimdi kaydedilir ve bitişten sonra yükleme özelliği eklendiğinde geçerli olur.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Şu kadarını geri gönderene kadar yüklemeye devam et
settings-torrents-ratio-none = Hemen dur
settings-torrents-ratio-half = Yarısını
settings-torrents-ratio-all = Tamamını
settings-torrents-ratio-twice = İki katını
# Row title; the choices below are times.
settings-torrents-time = Veya en fazla şu süre
settings-torrents-time-none = Sınır yok
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } saat
       *[other] { $count } saat
    }

## Settings > TV and phone

settings-sharing-line = İndirdiklerinizi aynı Wi-Fi ağındaki herhangi bir tarayıcıda izleyin
# Card title.
settings-sharing-home = Ev ağında yayın
settings-sharing-name = TV'lerde ve telefonlarda görünen ad
settings-sharing-name-note = Bu bilgisayarın adını kullanmak için boş bırakın
settings-sharing-port-note = Kullanımdaysa Rustium sonraki birkaçını dener
settings-sharing-apply = Değişiklikler, yayını bir sonraki başlatışınızda geçerli olur.
# Card title.
settings-sharing-privacy = Wi-Fi ağında gizlilik
settings-sharing-privacy-note = Yayın açıkken aynı Wi-Fi ağındaki herkes, yalnızca yayınlamayı seçtiğiniz dosyaları açabilir. Evde veya işte yayınlayın, herkese açık Wi-Fi ağlarında yayını durdurun. Hiçbir şey ağınızın dışına çıkmaz.

## Settings > Help and tour

settings-help-line = Rustium Downloader'ın her bölümü için kısa kılavuzlar
settings-help-tour = Tanıtım turu
settings-help-tour-note = Ana pencerenin her bölümünü tek tek gösterir
# Button.
settings-help-tour-button = Turu başlat
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = Ana pencerede bir dakikalık tur  { $key }
# Button above a guide.
settings-help-back = Tüm kılavuzlar
settings-help-back-tip = Kılavuz listesine dön
# Settings > Help: a card for when something goes wrong.
settings-help-report = Bir sorun mu var?
settings-help-report-note = Uygulamanın son zamanlarda ne yaptığını gösteren bir rapor kopyalayın ve e-postaya ya da mesaja yapıştırın. Raporda siteler ve hızlar olur; tam linkler, dosya adları ya da klasörler asla olmaz.
# Button.
settings-help-report-button = Raporu kopyala
# The button's label for a moment after it is pressed.
settings-help-report-copied = Kopyalandı
# Tooltip of the button.
settings-help-report-tip = Raporu panoya koyar. Kendiliğinden hiçbir şey gönderilmez.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = İndirme ekle
help-add-line = Linkler, yapıştırılan linkler ve bırakılan dosyalar
help-add-step-1 = Herhangi bir yerden bir indirme linki kopyalayın, sonra uygulamada Ctrl+V tuşlarına basın. İndirme hemen başlar.
help-add-step-2 = Ya da + düğmesine basın (Ctrl+N), linki yapıştırın ve İndir'e basın.
help-add-step-3 = .torrent dosyalarını pencereye bırakın veya Ctrl+O ile açın.
help-add-step-4 = Tamamlanan dosyalar İndirilenler klasörünüze kaydedilir. Ayarlar > İndirmeler bölümünden her türe ayrı bir klasör verebilirsiniz.
help-pause-title = Duraklatma, devam ettirme ve yeniden deneme
help-pause-line = İndirmeler kaldıkları yerden devam eder
help-pause-step-1 = Bir indirmeyi kendi duraklat düğmesiyle veya işaretçi üzerindeyken Ctrl+P tuşlarına basarak duraklatın.
help-pause-step-2 = Tümünü duraklat (Ctrl+Shift+P) ve Tümünü devam ettir (Ctrl+Shift+R) başlık çubuğundadır.
help-pause-step-3 = Başarısız bir indirmede tekrar dene düğmesi görünür. Rustium'u istediğiniz zaman kapatabilirsiniz: tamamlanmayan indirmeler duraklatılmış olarak geri gelir.
help-networks-title = Tüm ağlar aynı anda
help-networks-line = Tek dosyada Wi-Fi, Ethernet ve telefon
help-networks-step-1 = İkinci bir ağ bağlayın: Ethernet veya USB ile bağlanan telefonunuz.
help-networks-step-2 = Rustium onu birkaç saniye içinde bulur ve her web indirmesini hepsine böler.
help-networks-step-3 = Kenar çubuğunda bir ağı kapatın ya da tek ağ kullanmak için Ayarlar > Ağlar bölümünde Ağları birleştir seçeneğini kapatın.
help-networks-step-4 = Durum çubuğu her ağın rengini ve hızını gösterir.
help-tv-title = TV'nizde veya telefonunuzda izleyin
help-tv-line = Tamamlanan videoları, şarkıları ve fotoğrafları yayınlayın
help-tv-step-1 = TV düğmesine basın (Ctrl+T). Liste, yayınlanabilecekleri gösterir.
help-tv-step-2 = Bir video veya şarkı ya da en fazla 20 fotoğraf işaretleyin ve Yayını başlat'a basın.
help-tv-step-3 = QR kodunu telefonunuzla tarayın veya adresi TV'nizin tarayıcısında açın. İkisinin de aynı Wi-Fi ağında olması gerekir.
help-tv-step-4 = Yayını durdurmak için TV düğmesine yeniden basın.
help-torrents-title = Torrentler
help-torrents-line = Magnet linkleri ve .torrent dosyaları
help-torrents-step-1 = Bir Magnet linkini diğer linkler gibi yapıştırın veya bir .torrent dosyası açın.
help-torrents-step-2 = Eşlerine yeniden bağlanmak, verisini yeniden denetlemek veya zorla başlatmak için bir torrente sağ tıklayın.
help-torrents-step-3 = Ayrıntılar paneli eşlerini, dosyalarını ve izleyicilerini gösterir.
help-limits-title = Hız sınırları
help-limits-line = Diğer her şeye yer bırakın
help-limits-step-1 = Tüm indirme ve yüklemelere sınır koymak için durum çubuğundaki Hız sınırları düğmesine basın (Ctrl+L).
help-limits-step-2 = Bir indirmeye kendi sınırını vermek veya kullandığı bağlantı sayısını değiştirmek için ona sağ tıklayın.
help-dashboard-title = Panel
help-dashboard-line = Ne kadar, ne hızlı ve nereden
help-dashboard-step-1 = Kenar çubuğunun en üstünden açın (Ctrl+0).
help-dashboard-step-2 = Genel ilerlemeyi, son dakikalardaki hızı ve günlere veya saatlere göre indirdiklerinizi görün.
help-extension-title = Tarayıcı uzantısı
help-extension-line = Tarayıcınızda herhangi bir linke sağ tıklayın
help-extension-step-1 = Ayarlar > Tarayıcı bölümünde, tarayıcınızın yanındaki Bağla'ya basın.
help-extension-step-2 = Bir linke, resme veya videoya sağ tıklayıp “Rustium Downloader ile indir” seçeneğine tıklayın.
help-extension-step-3 = Bir tarayıcı çalışmayı bırakırsa orada Yeniden kur'a basın.
help-video-title = Sitelerden videolar
help-video-line = YouTube, Instagram, Facebook, TikTok ve X
help-video-step-1 = Sayfanın linkini kopyalayıp Rustium'a yapıştırın.
help-video-step-2 = Bir kalite veya yalnızca ses seçin. Her zamanki seçimi Ayarlar > Video siteleri bölümünden belirleyebilirsiniz.
help-video-step-3 = Oynatma listelerinde istediğiniz videoları işaretleyin.
help-keys-title = Klavye kısayolları
help-keys-line = Tüm tuşlar ve nerede bulunacakları
help-keys-step-1 = Ne yaptığını ve tuşunu görmek için herhangi bir düğmenin üzerine gelin.
help-keys-step-2 = Tam liste için Ctrl+/ tuşlarına basın veya Ayarlar > Kısayollar bölümünü açıp arayın.

## Settings > Updates

updates-line = Yeni sürümler GitHub'daki Rustium Downloader sürüm sayfasından gelir
# Before the version number, such as "This version 0.1.0".
updates-this-version = Bu sürüm
updates-not-checked = Henüz denetlenmedi
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Son denetim: bugün { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Son denetim: { $date }
updates-checked-earlier = Son denetim bir süre önce
# While it asks GitHub.
updates-checking = Denetleniyor
updates-latest = En son sürümü kullanıyorsunuz
# { $version } is the new version, such as "0.2.0".
updates-newer = { $version } sürümü çıktı
# Button.
updates-get = İndir
updates-get-tip = Sürüm sayfasını açar
# Button.
updates-check-now = Şimdi denetle
updates-check-now-tip = En yeni sürümü GitHub'a sor
# Switch.
updates-automatic = Otomatik denetle
updates-automatic-note = Rustium Downloader açıldığında günde bir kez. Hakkınızda hiçbir şey gönderilmez
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = Yeni bir sürüm çıktı
# { $version } is the new version, such as "0.2.0".
updates-ready = { $version } sürümü hazır. Ayarlar > Güncellemeler bölümünde bulabilirsiniz.
# When a check fails.
updates-error-unreadable = GitHub, Rustium'un okuyamadığı bir yanıt gönderdi
updates-error-no-curl = Bu bilgisayarda denetim için curl yok
updates-error-none-published = Henüz yayımlanmış bir sürüm yok
updates-error-unreachable = Rustium GitHub'a ulaşamadı. Bağlantıyı kontrol edip yeniden deneyin

## Settings > About

about-tagline = Mac ve Windows için Rust ile yazılmış, ücretsiz ve açık kaynak bir indirme yöneticisi
# Card title.
about-this-build = Bu derleme
about-version = Sürüm
# The day this copy was built.
about-built = Derleme tarihi
about-commit = Commit
# When the build has no commit.
about-not-recorded = Kaydedilmedi
about-licence = Lisans
about-licence-note = Kullanmak, değiştirmek ve dağıtmak serbest
about-open-source = Açık kaynak bileşenler
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } paket, her biri kendi lisansıyla
       *[other] { $count } paket, her biri kendi lisansıyla
    }
# Buttons that open and close the list of open-source parts.
about-show = Göster
about-hide = Gizle
about-notices-tip = Üçüncü taraf bildirimleri
# Card title.
about-find-us = Bizi bulun
about-website = Web sitesi
about-source = Kaynak kod ve sorunlar
# Label beside "Rustium Browser".
about-coming-soon = Çok yakında
about-browser-note = Ailedeki bir sonraki uygulama. rustium.app'ten takip edin.
about-support-title = Rustium'u destekleyin
about-support-note = Rustium Downloader ücretsizdir. Bir bağış, böyle kalmasına yardımcı olur
# Button.
about-support = Destekle

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = Sırada ne var
about-coming-01 = Kuyruklar ve zamanlama: gece başlat, belirli bir saatte durdur, bitince bilgisayarı kapat
about-coming-02 = Bir sayfadaki tüm linkleri toplayan bir link toplayıcı
about-coming-03 = Tamamlanan bir dosyanın bozulmadığını kanıtlayan sağlama toplamları
about-coming-04 = Siz çalışırken üstte kalan küçük bir pencere
about-coming-05 = Site başına kurallar: üst bilgiler, çerezler ve proxy
about-coming-06 = Listenizi diğer indirme yöneticilerinden aktarın
about-coming-07 = Mac'te tüm ağlar aynı anda
about-coming-08 = Daha fazla dil
about-coming-09 = Betikler ve asistanlar için komut satırı ve yerel API
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = En iyi
prefs-quality-audio-only = Yalnızca ses

## The speed test page.

speed-title = Hız testi
speed-subtitle = Ağlarınız gerçekte ne kadar hızlı
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = İndirme
speed-stage-upload = Yükleme
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = En hızlı: { $name }
speed-choose-then-start = Nasıl test edileceğini seçin, sonra başlatın
speed-press-start = Ölçmek için Başlat'a basın
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = İndirmelerde { $speed }
speed-caption-uploads = Yüklemelerde { $speed }
speed-caption-idle = Ping, indirme ve yükleme, her ağ için ayrı
# Buttons and their tooltips.
speed-stop = Durdur
speed-stop-tip = Testi durdur
speed-start = Başlat
speed-test-again = Tekrar test et
speed-start-tip = Hız testini başlat
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = Mobil veri testi tarifenizden en fazla { $mb } MB kullanır.
# The two ways to test, each a title with a line under it.
speed-mode-every = Tüm ağlar
speed-mode-every-sub = Önce tek tek, sonra hepsi birlikte
speed-mode-one = Tek ağ
speed-mode-one-sub = Birini seçin
# Title of the card for all networks at once.
speed-all-together = Hepsi birlikte
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +%{ $percent }
speed-gain-note = en hızlı tek ağa göre
speed-failed = Bu ağda hız testi sunucusuna ulaşılamadı
# Labels over each figure in a network's card.
speed-result-download = İndirme
speed-result-upload = Yükleme
speed-result-ping = Ping
speed-result-for-downloads = İndirmeler için
# In place of a figure that is not there yet.
speed-measuring = Ölçülüyor
speed-not-measured = Ölçülmedi
speed-waiting = Bekleniyor
# Button that makes the share picture, and its tooltip.
speed-share = Sonucu paylaş
speed-share-tip = Sosyal medya için resim oluştur: kaydedilir ve yapıştırmak için kopyalanır
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = { $folder } klasörüne kaydedildi ve kopyalandı
speed-show-in-folder = Klasörde göster
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Cloudflare hız testi sunucularıyla ölçülür. Şu an devam eden indirmeler de aynı ağları kullanıyor.
speed-footnote = Cloudflare hız testi sunucularıyla ölçülür. Sonuçlar bilgisayara, ağlarına ve günün saatine bağlıdır.

## The speed test's share picture: notifications once it is made.

picture-ready = Hız resminiz hazır
picture-copied = Ayrıca kopyalandı: bir gönderiye veya sohbete yapıştırın.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = Kopyalanamadı ({ $error }). Paylaşmak için klasörden açın.
picture-failed = Resim oluşturulamadı

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Panoyu başka bir program kullanıyor
clip-not-cleared = Pano temizlenemedi
clip-no-memory = Resim için yeterli bellek yok
clip-not-taken = Pano resmi almadı

## The speed limits dialog.

limits-title = Hız sınırları
# In place of a file name when the limits are for everything.
limits-all-downloads = Tüm indirmeler birlikte
limits-download = İndirme
limits-upload = Yükleme
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = Saniyede kilobayt
limits-unit-mb-tip = Saniyede megabayt
# { $note } is one of the three limits-note messages below.
limits-help = 0, sınır yok demektir. Okları, Yukarı ve Aşağı tuşlarını veya fare tekerleğini kullanın. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = Torrentte seçilecek bölme yoktur: bulduğu her eşten, aynı anda en fazla 128 eşten parça alır. Sınırları { $least } değerinin altına inemez.
limits-note-web = Bu indirmenin tüm bağlantıları birlikte bu sınırın altında kalır.
limits-note-all = Web indirmeleri ve torrentler birlikte tek bir indirme sınırının altında kalır. Yükleme sınırı torrentler içindir; torrentler indirirken sahip olduklarını yükler.
limits-connections = Bağlantılar
# Button: the app picks the number of connections.
limits-connections-auto = Otomatik
limits-connections-auto-tip = Rustium seçsin
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] Bu indirme için { $count } bağlantı
       *[other] Bu indirme için { $count } bağlantı
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] Dosyanın aynı anda kaç parça halinde alındığı. Otomatik, her ağda { $count } kullanır.
       *[other] Dosyanın aynı anda kaç parça halinde alındığı. Otomatik, her ağda { $count } kullanır.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = Sınır yok
limits-no-limit-tip = İki sınırı da temizle, sonra Uygula'ya bas
# Buttons; each is also its own tooltip.
limits-cancel = İptal
limits-apply = Uygula

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = TV'nizde Rustium
tv-open-address = Bu adresi TV'nizdeki, telefonunuzdaki veya dizüstü bilgisayarınızdaki tarayıcıda açın. Bu cihazlar, bu bilgisayarla aynı Wi-Fi ağında olmalıdır.
tv-files-shared =
    { $count ->
        [one] { $count } dosya yayında.
       *[other] { $count } dosya yayında.
    }
tv-stop-sharing = Yayını durdur
tv-stop-sharing-tip = Wi-Fi ağınızdaki yayını durdur
tv-choose-files = Dosya seç
tv-choose-files-tip = Yayınlanacakları seç
# Button; also its own tooltip.
tv-done = Tamam

## Watch on your TV or phone: the address of one shared file.

home-title = TV'nizde veya telefonunuzda izleyin
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Telefonunuzla tarayın veya bu adresi aynı Wi-Fi ağındaki herhangi bir tarayıcıda açın: { $title }, slayt gösterisi olarak oynatılır.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = “{ $title }” dosyasını oynatmak için telefonunuzla tarayın veya bu adresi aynı Wi-Fi ağındaki herhangi bir tarayıcıda açın.
# { $title } is what plays, such as "4 files".
home-scan-in-order = Telefonunuzla tarayın veya bu adresi aynı Wi-Fi ağındaki herhangi bir tarayıcıda açın: { $title }, seçtiğiniz sırayla oynatılır.
home-tvs = Ağınızdaki TV'ler
home-play-on-tv = TV'de oynat
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = { $name } üzerinde oynat
home-play-started = Birazdan TV'de başlamalı.
home-play-failed = TV bunu kabul etmedi

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Henüz bir şey seçilmedi
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } dosya seçildi, bu sırayla oynatılır
       *[other] { $count } dosya seçildi, bu sırayla oynatılır
    }
stream-selected-video = 1 video seçildi
stream-selected-song = 1 şarkı seçildi
stream-selected-file = 1 dosya seçildi
stream-selected-photos =
    { $count ->
        [one] { $count } fotoğraf seçildi
       *[other] { $count } fotoğraf seçildi
    }
# The Stream button, with what it will stream.
stream-start = Yayınla
stream-start-video = Videoyu yayınla
stream-start-song = Şarkıyı yayınla
stream-start-file = Dosyayı yayınla
stream-start-photos =
    { $count ->
        [one] { $count } fotoğrafı yayınla
       *[other] { $count } fotoğrafı yayınla
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] { $count } dosyayı yayınla
       *[other] { $count } dosyayı yayınla
    }
stream-start-tip = Yayını başlat
stream-cancel = İptal
stream-cancel-tip = Yayın modundan çık
# Notification titles.
stream-share-failed = Yayın başlatılamadı
# { $name } is a file name.
stream-share-file-failed = { $name } yayınlanamadı
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } fotoğraf
       *[other] { $count } fotoğraf
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } dosya
       *[other] { $count } dosya
    }

## The Add dialog's video part.

video-look-for = Bu sayfada video ara
video-look-for-tip = yt-dlp'ye bu sayfada indirebileceği bir video olup olmadığını sor
video-looking = Video aranıyor
video-try-again = Tekrar dene
video-try-again-tip = Linki yeniden sorgula
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } video
       *[other] { $count } video
    }
video-live = Canlı yayınlar henüz indirilemiyor.
video-needs-sign-in = { $site } bu video için oturum açmanızı istiyor. Aşağıdaki Oturum açma bölümünden siteyi kullandığınız tarayıcıyı seçin ve tekrar deneyin.
video-setup-needed = Video indirmeleri için birkaç ücretsiz yardımcı program (yt-dlp ve araçları) bir kez indirilir: { $size }. Her dosya kullanılmadan önce doğrulanır.
video-setup-get = Video araçlarını al
video-setup-tip = Şimdi indir ve her dosyayı yayımlanan sağlama toplamıyla karşılaştır
video-setup-running = Video araçları alınıyor
video-setup-progress = { $done } / { $total }
video-setup-starting = Başlatılıyor
video-setup-failed = Video araçları kurulamadı: { $reason }
video-setup-first = Önce video araçlarını alın, sonra videoyu ekleyin.
video-setup-first-title = Önce bir adım
# Labels in front of each row of choices.
video-quality = Kalite
video-sound-only = Yalnızca ses
video-subtitles = Altyazılar
video-sign-in = Oturum açma
# The first quality button; the others are "1080p" and the like.
video-quality-best = En iyi
video-quality-best-tip = Mevcut en iyi görüntü ve ses
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] En fazla { $count } satırlık görüntü
       *[other] En fazla { $count } satırlık görüntü
    }
video-quality-unreachable-tip = Bu video bu kadar net değil
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = ffmpeg gerekiyor ama yok; ses sitedeki haliyle tutulur
video-mp3-tip = Yalnızca ses, mp3 dosyası olarak
video-m4a-tip = Yalnızca ses, m4a dosyası olarak (kalite kaybı yok)
# Subtitle choice: none.
video-subtitles-off = Kapalı
video-subtitles-off-tip = Altyazı yok
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Sitenin konuşma tanıma özelliğiyle oluşturuldu
video-subtitles-file-tip = Video dosyasına eklenir
# The subtitle choice for a playlist.
video-subtitles-english = Varsa İngilizce
# Sign-in choice: no browser.
video-sign-in-off = Kapalı
video-sign-in-tip = Oturum açmanızı gerektiren videolar için. O tarayıcıdaki oturumunuzu kullanır ve yalnızca bu bilgisayarda okunur. Bir tarayıcı seçmedikçe kapalıdır.
# The playlist checklist.
video-select-all = Tümünü seç
video-select-all-tip = Listedeki tüm videoları işaretle veya işaretleri kaldır
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $count } / { $total } seçildi
       *[other] { $count } / { $total } seçildi
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (indirilemez)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = Tek ağ
video-one-network-tip = Video siteleri her linki tek bir internet adresi için imzalar, bu yüzden video tüm ağlar yerine tek bir ağ üzerinden iner.
video-no-ffmpeg = ffmpeg yok: yalnızca tek dosyalı biçimler
video-ytdlp-checking = Daha yeni bir yt-dlp aranıyor
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp, { $version } sürümüne güncellendi
video-ytdlp-up-to-date = yt-dlp { $version }, güncel
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = Güncellenemedi: { $error }
video-check-update = Güncellemeyi denetle
video-update-tip = Şimdi daha yeni bir yt-dlp ara. Siteler sık değiştiği için günde bir kez de kendiliğinden denetler.
# Notifications: each title, then its text.
video-still-looking-title = Hâlâ aranıyor
video-still-looking = Video aranırken biraz bekleyin.
video-cannot-download-title = Bu video indirilemiyor
video-nothing-chosen-title = Hiçbir şey seçilmedi
video-nothing-chosen = En az bir video işaretleyin.
video-add-failed-title = Bir video eklenemedi
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } video linki dışarıda kaldı
       *[other] { $count } video linki dışarıda kaldı
    }
video-links-left-out = Her birinin kalitesini seçebilmeniz için video linkleri tek tek açılır.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Tarayıcılar
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = Tarayıcı uzantısı, indirmeleri ve videoları Rustium Downloader'a iletir. Bir tarayıcıda “Onarılmalı” yazıyorsa Onar'a basın.
integrations-no-browser = Desteklenen tarayıcı bulunamadı. Rustium; Chrome, Edge, Brave, Opera, Vivaldi ve Firefox ile çalışır.
integrations-get-extension = Uzantıyı edin
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = { $browser } uzantısının sayfasını aç
integrations-repair = Onar
integrations-repair-tip = { $browser } için kurulumu yenile ve bağlantıyı test et
integrations-repaired-title = Onarıldı
integrations-repaired = { $browser } artık Rustium Downloader'a ulaşabiliyor.
integrations-not-connected = { $browser } hâlâ bağlı değil
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader kendi kurulumunu bulamıyor
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder Hızlı Eylemi
integrations-shell-explorer = Dosya Gezgini sağ tık öğesi
integrations-shell-finder-repair-tip = Finder Hızlı Eylemi'ni yeniden ekle
integrations-shell-explorer-repair-tip = Dosya Gezgini sağ tık öğesini yeniden ekle
integrations-shell-ready = Hazır
integrations-shell-not-added = Eklenmedi
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Bir videoya veya şarkıya sağ tıklayıp “{ $label }” seçeneğine tıklayın.
integrations-shell-added-title = Eklendi
integrations-shell-added = Yayınlamak için bir videoya veya şarkıya sağ tıklayın.
# { $error } is the reason, from the system.
integrations-shell-failed = Öğeler eklenemedi ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Yayınlanacak bir şey yok
integrations-file-gone = Bu dosya artık yok.
integrations-share-failed = Yayın başlatılamadı
# { $name } is a file name.
integrations-share-file-failed = { $name } yayınlanamadı

## Updates: the button in the status bar.

update-restart = Yeniden başlat ve güncelle
# { $version } is a version such as "0.5.0".
update-ready-tip = { $version } sürümü hazır: kurmak için yeniden başlatın
update-available = { $version } sürümü çıktı
update-available-tip = Sürüm sayfasını aç

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Hızınızı paylaşın
# The two shapes of the picture, as on social apps.
picture-story = Hikaye
picture-square = Kare
# Shown in place of the picture while it is drawn.
picture-making = Resim hazırlanıyor
picture-note = Resimler klasörünüze kaydedilir ve kopyalanır; bir gönderiye yapıştırmaya hazır.
# Button.
picture-save = Kaydet ve kopyala
# Button.
picture-cancel = İptal
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Telefon (mobil veri)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Hız testi
# Above the big figure when every network was measured together.
card-all-networks = Tüm ağlar birlikte
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = Ethernet
card-net-phone = Mobil veri
card-net-other = Ağ
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = Hepsi birlikte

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
ask-placeholder = İngilizce bir komut yazın, örneğin { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = Konuşmak için basın  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Dinleniyor
# Shown beside the orb while spoken words are turned into text.
ask-thinking = İşleniyor

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Tümünü duraklat
ask-cmd-resume-all = Tümünü devam ettir
ask-cmd-pause = Duraklat: { $name }
ask-cmd-resume = Devam ettir: { $name }
ask-cmd-cancel = İptal et: { $name }
ask-cmd-finish-one = { $name } ne zaman biter
ask-cmd-finish-all = Her şey ne zaman biter
ask-cmd-left = Ne kaldı
ask-cmd-download-copied = Kopyaladığımı indir
ask-cmd-stream = TV'ye yayınla: { $name }
ask-cmd-pick-stream = TV'de veya telefonda ne izleneceğini seç
ask-cmd-show-in-folder = Klasöründe göster: { $name }
ask-cmd-open-folder = İndirme klasörünü aç
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Hızı sınırla: { $speed }
ask-cmd-no-limit = Hız sınırını kaldır
ask-cmd-only-wifi = Yalnızca Wi-Fi kullan
ask-cmd-every-network = Tüm ağları kullan
ask-cmd-help = Ne diyebilirim
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = o indirme
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = Uyan komut yok
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = Uyan komut yok. "{ $first }" veya "{ $second }" deneyin

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = Listede "{ $words }" adlı indirme yok
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Bir hız da söyleyin, örneğin "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Hangisinin iptal edileceğini söyleyin, örneğin "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = Ne yapılacağı anlaşılmadı. "{ $first }" veya "{ $second }" deneyin

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = Bu indirme artık listede yok
ask-nothing-downloading = Şu an indirme yok
ask-paused-count =
    { $count ->
        [one] { $count } indirme duraklatıldı
       *[other] { $count } indirme duraklatıldı
    }
ask-nothing-paused = Duraklatılmış bir şey yok
ask-resumed-count =
    { $count ->
        [one] { $count } indirme devam ettirildi
       *[other] { $count } indirme devam ettirildi
    }
ask-already-done = { $name } zaten tamamlandı
ask-already-paused = { $name } zaten duraklatıldı
ask-already-downloading = { $name } zaten indiriliyor
ask-paused-one = Duraklatıldı: { $name }
ask-resumed-one = Devam ettirildi: { $name }
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } zaten tamamlandı. Menüsünden kaldırabilirsiniz
ask-cancelled = İptal edildi: { $name }
ask-finish-done = { $name } tamamlandı
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } yaklaşık { $time } içinde biter
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } duraklatıldı, { $size } kaldı
ask-finish-paused = { $name } duraklatıldı
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } durdu: { $reason }
ask-finish-queued = { $name } sırasını bekliyor
ask-finish-starting = { $name } başlıyor, henüz süre yok
# { $time } is a time from "About a time" below.
ask-all-finish-in = Her şey yaklaşık { $time } içinde biter
ask-all-no-time =
    { $count ->
        [one] { $count } indirme sürüyor, henüz süre yok
       *[other] { $count } indirme sürüyor, henüz süre yok
    }
ask-nothing-left = Bir şey kalmadı. Hepsi tamam
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] { $count } indirme kaldı
       *[other] { $count } indirme kaldı
    }
ask-left-size =
    { $count ->
        [one] { $count } indirme kaldı, { $size } daha
       *[other] { $count } indirme kaldı, { $size } daha
    }
ask-left-time =
    { $count ->
        [one] { $count } indirme kaldı, yaklaşık { $time }
       *[other] { $count } indirme kaldı, yaklaşık { $time }
    }
ask-left-size-time =
    { $count ->
        [one] { $count } indirme kaldı, { $size } daha, yaklaşık { $time }
       *[other] { $count } indirme kaldı, { $size } daha, yaklaşık { $time }
    }
ask-no-link = Panoda indirme linki yok
ask-bad-link = Bu link indirilemiyor
ask-started-count =
    { $count ->
        [one] { $count } indirme başlatıldı
       *[other] { $count } indirme başlatıldı
    }
ask-still-downloading = { $name } hâlâ indiriliyor
ask-cant-play = { $name } TV'de oynatılamaz
ask-streaming = Yayınlanıyor: { $name }
ask-nothing-to-watch = İzlenecek tamamlanmış bir şey yok
ask-pick-watch = Ne izleneceğini seçin
# The download's file was shown in its folder.
ask-showing = Gösteriliyor: { $name }
ask-opened-folder = İndirme klasörü açıldı
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Hız sınırı { $speed }
ask-limit-off = Hız sınırı yok
ask-no-wifi = Bu bilgisayarda Wi-Fi ağı yok
ask-only-wifi-done = Yalnızca Wi-Fi kullanılıyor
# Every network was turned on, and the computer has only one.
ask-one-network = Tek ağınız kullanılıyor
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] { $count } ağın hepsi kullanılıyor
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = "{ $first }", "{ $second }" veya "{ $third }" deneyin

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = bir dakika
ask-about-minutes =
    { $count ->
        [one] { $count } dakika
       *[other] { $count } dakika
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = Anlaşılmadı. Küreye basıp konuşun
# Words were heard but no command in them.
ask-heard-no-command = Komut anlaşılmadı
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = İptal için { $key } tuşuna basın: { $name }
ask-mic-off = Sistem ayarlarında Rustium için mikrofon erişimi kapalı
ask-no-mic = Mikrofon bulunamadı
# { $error } is the reason, from the system, in English.
ask-hear-failed = Duyulamadı: { $error }
ask-voice-busy = Ses modeli meşgul
ask-voice-load-failed = Ses modeli yüklenemedi

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Rustium ile konuşun
ask-offer-text = Sesli komut bu bilgisayarda çalışır. Rustium, GitHub'daki sherpa-onnx projesinden küçük bir İngilizce konuşma modelini ({ $size }, Moonshine Tiny, MIT lisansı) bir kez indirir, doğrular ve kendi klasöründe saklar. Söyledikleriniz asla kaydedilmez ve hiçbir yere gönderilmez.
# Button. Two spaces before the size.
ask-offer-turn-on = Sesli komutları aç  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Tekrar dene  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Ses modelini bir kez indir
# Button that closes the card.
ask-offer-not-now = Şimdi değil
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Komut yazmaya devam edin  { $key } çubuğu kapatır
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Sesli komutları aç  { $size }, bu bilgisayarda kalır
# Tooltip on that link.
ask-voice-on-tip = Komutlarınızı çevrimdışı söyleyin
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Konuşmak için küreye veya { $keys } tuşlarına basın
ask-voice-stop = Bitirince küreye yeniden basın
# Link at the foot of the bar.
ask-voice-off = Sesli komutları kapat
# Tooltip on that link.
ask-voice-off-tip = Ses modelini sil
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Ses modeli indiriliyor  %{ $percent }
ask-voice-checking = Ses modeli doğrulanıyor
# Beside the orb once the voice model is in place.
ask-voice-ready = Sesli komut hazır. Küreye basıp konuşun
# After Turn voice off.
ask-voice-removed = Sesli komut kapalı. Model silindi

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } seç
# { $key } is the Enter key's name.
ask-keys-run = { $key } çalıştır
# { $key } is the Esc key's name.
ask-keys-close = { $key } kapat
ask-keys-cancel = { $key } iptal

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = Veri klasörü yok
ask-model-folder-failed = Ses klasörü oluşturulamadı: { $error }
ask-model-start-failed = İndirme başlatılamadı: { $error }
ask-model-unreachable = GitHub'a ulaşılamadı: { $error }
ask-model-save-failed = Ses modeli kaydedilemedi: { $error }
ask-model-stopped = İndirme durdu: { $error }
ask-model-too-big = Dosya, ses modelinin olması gerekenden büyüktü
ask-model-bad-fingerprint = Dosya ses modelinin parmak iziyle eşleşmedi, bu yüzden silindi
ask-model-unpack-failed = Ses modeli ayıklanamadı: { $error }
ask-model-open-failed = Ses modeli açılamadı: { $error }
ask-model-read-failed = Ses modeli okunamadı: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = Ses modelindeki { $file } dosyasının boyutu yanlış
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = Ses modelindeki { $file } dosyası parmak iziyle eşleşmedi
ask-model-missing-file = Ses modelinde bir dosya eksikti
ask-model-place-failed = Ses modeli yerine konamadı: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = Bağlı
handoff-state-add = Uzantıyı ekleyin
handoff-state-repair = Onarılmalı
handoff-detail-cant-reach = { $browser }, Rustium Downloader'a ulaşamıyor: { $why }.
handoff-detail-version = Uzantı { $version }, son bağlantı: { $ago }.
handoff-detail-heard = Son bağlantı: { $ago }.
handoff-detail-still-added = Son bağlantı: { $ago }. Uzantı, { $browser } tarayıcısında hâlâ ekli mi?
handoff-detail-ready = Rustium Downloader, { $browser } için hazır. Bitirmek için uzantıyı ekleyin.
handoff-ago-now = az önce
handoff-ago-minutes =
    { $count ->
        [one] { $count } dakika önce
       *[other] { $count } dakika önce
    }
handoff-ago-hours =
    { $count ->
        [one] { $count } saat önce
       *[other] { $count } saat önce
    }
handoff-ago-days =
    { $count ->
        [one] { $count } gün önce
       *[other] { $count } gün önce
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Telefonunuz
phone-menu-line = Telefonunuzdan bu bilgisayara link gönderin ve indirilmelerini takip edin.
phone-none = Henüz eşlenmiş telefon yok.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Telefon eşle
phone-pair-another = Başka bir telefon eşle
phone-pair-tip = Telefonunuzla taranacak bir kod göster
phone-remove = Kaldır
phone-remove-tip = Bu telefonu kaldır. Link göndermek için yeniden eşlenmesi gerekir.
phone-where = Telefonda: Rustium Downloader, Ayarlar, Bilgisayarınız.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Son kullanım: az önce
phone-used-minutes =
    { $count ->
        [one] Son kullanım: { $count } dakika önce
       *[other] Son kullanım: { $count } dakika önce
    }
phone-used-hours =
    { $count ->
        [one] Son kullanım: { $count } saat önce
       *[other] Son kullanım: { $count } saat önce
    }
phone-used-days =
    { $count ->
        [one] Son kullanım: dün
       *[other] Son kullanım: { $count } gün önce
    }
# The pairing screen.
phone-pair-title = Telefonunuzu eşleyin
phone-pair-scan = Telefonunuzda Rustium Downloader'ı açın, sonra Ayarlar içinde Bilgisayarınız bölümüne gidip bu kodu tarayın. Telefonun kamerası da işe yarar.
phone-pair-once = Kod bir kez ve 10 dakika boyunca çalışır. Telefonunuz ve bu bilgisayar aynı Wi-Fi ağında olmalıdır.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Bu telefonu hatırla
phone-remember-line = Aksi halde bu bilgisayar, Rustium Downloader kapandığında telefonu unutur.
# Under a phone paired without that tick.
phone-session = Rustium Downloader kapanınca unutulur
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = Güvendiğiniz bir ev ağı için: kendi Wi-Fi ağınızdaki bağlantı şifreli değildir.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = { $phone } ile eşlendi
phone-paired-line = Bu telefondan gönderdiğiniz linkler burada indirilmeye başlar.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = Gönderen: { $phone }
phone-no-network = Bu bilgisayar bir ev ağına bağlı değil. Bilgisayarı telefonunuzla aynı Wi-Fi ağına bağlayın.
# { $error } is the computer's own reason, in English.
phone-link-failed = Telefon bağlantısı başlatılamadı: { $error }
phone-no-data-folder = Rustium Downloader veri klasörünü bulamıyor.
