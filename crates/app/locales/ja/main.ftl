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
time-seconds = { $s }秒
time-minutes = { $m }分
time-minutes-seconds = { $m }分{ $s }秒
time-hours = { $h }時間
time-hours-minutes = { $h }時間{ $m }分
# "12.4 MB of 340 MB"
format-progress = { $done } / { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = 日
weekday-mon = 月
weekday-tue = 火
weekday-wed = 水
weekday-thu = 木
weekday-fri = 金
weekday-sat = 土
month-1 = 1月
month-2 = 2月
month-3 = 3月
month-4 = 4月
month-5 = 5月
month-6 = 6月
month-7 = 7月
month-8 = 8月
month-9 = 9月
month-10 = 10月
month-11 = 11月
month-12 = 12月
# A short date: "18 Dec".
date-day-month = { $month }{ $day }日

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
key-left = ←
key-right = →
key-space = Space

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = パソコンと同じ（{ $name }）

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = 速度制限
status-speed-limits-tip = すべてのダウンロードとアップロードの速度を制限
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = 制限 ↓ { $down }
status-limit-up = 制限 ↑ { $up }
status-limit-both = 制限 ↓ { $down }  ↑ { $up }
status-no-network = インターネット接続が見つかりません

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = リンクを追加
shortcut-paste-link = リンクを貼り付け
shortcut-open-torrent = .torrent ファイルを開く
shortcut-pause-all = すべて一時停止
shortcut-resume-all = すべて再開
shortcut-speed-limits = 速度制限
shortcut-stream-mode = テレビやスマートフォンで見る
# Opens the command bar where you type or say what you want.
shortcut-ask = 質問する
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = 一時停止 / 再開
shortcut-open = 開く
shortcut-reveal = フォルダーに表示
shortcut-remove = リストから削除
shortcut-stream = テレビやスマートフォンで再生
# Tabs of the details panel.
shortcut-tab-overview = 詳細：概要
shortcut-tab-flow = 詳細：フロー
shortcut-tab-files = 詳細：ファイル
shortcut-tab-trackers = 詳細：トラッカー
shortcut-dashboard = ダッシュボード
shortcut-speed-test = 速度テスト
shortcut-all = すべてのダウンロード
shortcut-active = ダウンロード中
shortcut-completed = 完了
shortcut-videos = 動画
shortcut-music = 音楽
shortcut-documents = ドキュメント
shortcut-archives = 圧縮ファイル
shortcut-programs = プログラム
shortcut-images = 画像
shortcut-search = 検索
# The time range of the dashboard's charts.
shortcut-range-24h = ダッシュボード：過去24時間
shortcut-range-7d = ダッシュボード：過去7日間
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = ネットワーク1のオン / オフ
shortcut-network-2 = ネットワーク2のオン / オフ
shortcut-network-3 = ネットワーク3のオン / オフ
shortcut-network-4 = ネットワーク4のオン / オフ
shortcut-network-5 = ネットワーク5のオン / オフ
# The Esc key.
shortcut-back = 詳細を閉じる、ストリーミングモードやツアーを終了
# Switches between the light and the dark look.
shortcut-theme = ライト / ダークの切り替え
shortcut-settings = 設定
shortcut-shortcuts = キーボードショートカット
shortcut-tour = ツアーを見る
shortcut-close-settings = 設定を閉じる
shortcut-mac-hide = Rustium Downloader を非表示（Mac）
shortcut-mac-quit = Rustium Downloader を終了（Mac）
shortcut-win-minimise = ウィンドウを最小化
shortcut-win-maximise = ウィンドウを最大化
shortcut-win-close = ウィンドウを閉じる
shortcut-confirm = ダイアログを確定
shortcut-cancel = ダイアログをキャンセル
shortcut-tour-next = ツアー：次へ
shortcut-tour-back = ツアー：戻る
shortcut-start-stream = ストリーミングモード：再生を開始

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = ダウンロード
# Shortcuts that act on one download.
shortcut-group-selected = ポインターを合わせた、または選択したダウンロード
shortcut-group-view = 画面の移動
shortcut-group-window = ウィンドウとアプリ
shortcut-group-dialogs = ダイアログ、ツアー、ストリーミングモード

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = キーボードショートカット
# Placeholder in the sheet's search field.
sheet-search-placeholder = ショートカットを検索
# Shown when the search finds nothing.
sheet-no-match = 一致するショートカットはありません
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = すべてのキーをここにまとめています。各ボタンのキーは、ポインターを合わせると表示されます
# The same line on a Mac.
sheet-page-note-mac = すべてのキーをここにまとめています。⌘ は Command キーです
# Button that opens the sheet over the main window.
sheet-page-open = 一覧を開く
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = この一覧をメインウィンドウの上に表示  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = アップデートを確認…
menu-hide-app = Rustium Downloader を非表示
menu-hide-others = ほかを非表示
menu-show-all = すべてを表示
menu-quit = Rustium Downloader を終了

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = ダウンロードを検索
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Web リンクまたは Magnet リンクを貼り付け
# Notification title; the reason comes below it.
app-link-failed-title = このリンクはダウンロードできません
# Notification when the last network that is on is switched off.
app-only-network-title = これが唯一のネットワークです
app-only-network = Rustium Downloader でダウンロードするには、ネットワークが1つ以上必要です。
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = クリップボードにリンクがありません
app-no-link = ダウンロードリンクをコピーしてから、ここで Ctrl+V を押してください。
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = ストリーミングできるものがありません
app-cannot-stream = ストリーミングできるのは、完了した動画、曲、写真だけです。

## Sidebar rows and the list's title for each view.

filter-all = すべてのダウンロード
filter-active = ダウンロード中
filter-completed = 完了

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = 動画
kind-music = 音楽
kind-documents = ドキュメント
kind-archives = 圧縮ファイル
kind-programs = プログラム
kind-images = 画像
kind-other = その他

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = ライトモード
# Tooltip of the same button in the light look.
toolbar-dark-appearance = ダークモード
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = ストリーミングするものの選択を終了
toolbar-tv-sharing = Wi-Fi で共有中。クリックしてアドレスを表示
toolbar-tv-choose = テレビやスマートフォンで見るものを選択
toolbar-stream = ストリーミング

## Sidebar.

# Group headings.
sidebar-library = ライブラリ
sidebar-kinds = 種類
sidebar-networks = ネットワーク
sidebar-dashboard = ダッシュボード
sidebar-speed-test = 速度テスト
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = ダウンロードに{ $name }を使用

## The download list.

# Title of the list in stream mode.
list-stream-title = ストリーミングするものを選択
# Line under the title in stream mode.
list-stream-order-hint = テレビやスマートフォンで再生したいものを、再生する順にクリックしてください。もう一度クリックすると外せます。
# Line under the title before anything was added.
list-ready = いつでも開始できます
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
       *[other] { $count }件
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
       *[other] { $count }件を{ $speed }でダウンロード中
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = まだダウンロードはありません
list-empty = どこかでリンクをコピーして Ctrl+V を押すか、手動で追加してください。
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = ここには何もありません
list-empty-filtered = この表示に当てはまるダウンロードがここに表示されます。
# Empty list in stream mode.
list-empty-stream-title = ストリーミングできるものがありません
list-empty-stream = 完了した動画、曲、写真をストリーミングできます。ここに表示されます。
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = リンクを貼り付け
list-add-link = リンクを追加
list-open-torrent = .torrent を開く
# Tooltip of the Open .torrent button.
list-open-torrent-tip = .torrent ファイルを開く

## One download in the list.

# Badges next to the name.
row-paused = 一時停止中
row-queued = 待機中
row-failed = 失敗
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
       *[other] { $count }つのネットワーク経由
    }
row-torrent-details = トレント情報を取得中
row-video-details = 動画情報を取得中
row-video-needs-sign-in = サインインが必要です: ダウンロードを追加のサインインでブラウザーを選んでから再試行してください
row-connecting = 接続中
row-checking = 保存済みのデータを確認中
row-finding-peers = 共有中のユーザーを検索中
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
       *[other] { $count }件のピア
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = 残り{ $time }
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = 制限{ $limit }
# Button for a finished file (its tooltip says the same).
row-open = 開く
# Tooltips of the row's small buttons.
row-reveal-tip = フォルダーに表示
row-resume-tip = 再開
row-retry-tip = 再試行
row-pause-tip = 一時停止
row-remove-tip = リストから削除（ファイルは残ります）

## A download's right-click menu.

rowmenu-open = 開く
rowmenu-pause = 一時停止
rowmenu-resume = 再開
# Resume for a download that failed.
rowmenu-retry = 再試行
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = 強制開始
rowmenu-reconnect = ピアに再接続
# Checks a torrent's files on disk again.
rowmenu-recheck = 強制再チェック
# Submenus for this download's own speed limits.
rowmenu-download-limit = ダウンロード制限
rowmenu-upload-limit = アップロード制限
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = ダウンロード制限：{ $limit }
rowmenu-upload-limit-set = アップロード制限：{ $limit }
rowmenu-no-limit = 制限なし
# Opens the speed limits dialog for this download.
rowmenu-set-number = 数値を指定...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = 接続数
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = 接続数：{ $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
       *[other] 自動（ネットワークごとに{ $count }本）
    }
rowmenu-reveal = フォルダーに表示
rowmenu-copy-link = リンクをコピー
rowmenu-copy-magnet = Magnet リンクをコピー
# Opens the details panel.
rowmenu-details = 詳細
rowmenu-remove-from-list = リストから削除
rowmenu-remove-delete = リストから削除してファイルも削除
# Takes an unfinished download off the list.
rowmenu-remove = リストから削除
# Notification after Copy link.
rowmenu-link-copied = リンクをクリップボードにコピーしました。

## The dialog that asks before a finished file is deleted.

remove-title = このファイルを削除しますか？
# { $name } is the file's name, such as "holiday.mp4".
remove-body = 「{ $name }」をこのパソコンから削除し、リストからも外します。この操作は元に戻せません。
# Button that closes the dialog (its tooltip says the same).
remove-keep = ファイルを残す
# Button that deletes the file.
remove-delete = 削除
remove-delete-tip = ファイルを削除

## The Add link dialog.

add-title = ダウンロードを追加
# Note under the link field.
add-help = Web リンクは、接続中のすべてのネットワークに分けてダウンロードします。Magnet リンクと .torrent ファイルはトレントとしてダウンロードします。.torrent ファイルをウィンドウにドロップすることもできます。
# The same note in editions that download from video sites.
add-help-video = Web リンクは、接続中のすべてのネットワークに分けてダウンロードします。YouTube、Instagram、TikTok などの動画サイトのリンクは、ここに選択肢が表示されます。Magnet リンクと .torrent ファイルはトレントとしてダウンロードします。
# Button.
add-open-torrent = .torrent ファイルを開く
add-open-torrent-tip = このパソコンの .torrent ファイルを選択
# Buttons (each tooltip says the same).
add-cancel = キャンセル
add-download = ダウンロード

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = 開く
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = { $name }をダウンロードできません
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [1] これは .torrent ファイルではありません
       *[other] .torrent ファイルではないものが含まれています
    }
torrent-not-torrent = ここで開けるのは .torrent ファイルだけです。Web リンクや Magnet リンクは「リンクを追加」を使ってください。

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = 最小化
window-maximise = 最大化
window-restore = 元に戻す
window-close = 閉じる

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } / { $total }
tour-welcome-title = Rustium Downloader へようこそ
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = 主な機能を簡単にご紹介します。1分ほどで終わります。? ボタンからいつでも見直せます。
tour-add-title = ダウンロードを追加
tour-add = ここに Web リンクや Magnet リンクを貼り付けるか、ここから .torrent ファイルを開きます。ショートカットは Ctrl+N と Ctrl+O です。.torrent ファイルをウィンドウにドロップすることもできます。
tour-pause-title = すべて一時停止または再開
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = 黄色のボタンはすべてのダウンロードを一時停止します。緑のボタンは、止まったところからすべて再開します。
tour-tv-title = テレビやスマートフォンで見る
tour-tv = テレビのボタンを押し、リストで動画を1つ、または写真を20枚までチェックします。次にスマートフォンで QR コードをスキャンするか、テレビのブラウザでアドレスを開きます。
tour-search-title = ダウンロードを検索
tour-search = 名前の一部を入力すると、リストを絞り込めます。Ctrl+F でここに移動します。
tour-sidebar-title = ダウンロードを閲覧
tour-sidebar = ダウンロード中や完了したもの、または動画、音楽、写真などだけを表示できます。下にはネットワークがあります。Rustium Downloader は Web ダウンロードをすべてのネットワークに分けて取得でき、個別にオフにすることもできます。
tour-details-title = ダウンロードの詳細
tour-details = ダウンロードをクリックすると、チャンクマップ、速度、ピア、ファイルが表示されます。
tour-replay-title = ツアーをもう一度見る
tour-replay = いつでも ? を押すと、このツアーをもう一度見られます。Rustium Downloader をお楽しみください！
# Buttons on the cards (each tooltip says the same).
tour-start = ツアーを開始
tour-finish = 終了
tour-next = 次へ
tour-not-now = 後で
tour-skip = ツアーをスキップ
tour-back = 戻る

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = ダッシュボード
# Under the title while nothing downloads.
dash-summary-idle = 現在、ダウンロード中のものはありません
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
       *[other] { $count }件を{ $speed }でダウンロード中
    }
# Button that opens the speed test.
dash-speed-test = 速度テスト

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = 全体の進行状況
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = 残り{ $time }
dash-progress-working-out-size = サイズを計算中
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = データを待機中
dash-progress-all-finished = すべて完了しました
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = 残りはありません
dash-progress-nothing-running = 進行中なし
# "it" is the glass ball.
dash-progress-start-hint = ダウンロードを始めましょう

## Dashboard card: live speed.

dash-speed-title = 速度
# Under the title: what the chart covers.
dash-speed-span = 過去3分間
# Above the live download and upload speeds.
dash-speed-download = ダウンロード
dash-speed-upload = アップロード

## Dashboard card: downloaded over time.

dash-history-title = ダウンロード量の推移
# Buttons that pick what the chart covers.
dash-range-24h = 24時間
dash-range-7d = 7日間
# Tooltips on those buttons.
dash-range-24h-tip = 過去24時間
dash-range-7d-tip = 過去7日間
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = 過去24時間で{ $size }
dash-history-total-7d = 過去7日間で{ $size }

## Dashboard card: results (finished against failed or stuck).

dash-results-title = 結果
# Under the number of finished downloads.
dash-results-finished = 完了
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = 失敗または停滞
dash-results-none-finished = まだ完了していません
dash-results-none-stuck = 停滞はありません
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
       *[other] { $count }件の確認が必要です
    }

## Dashboard card: downloaded and left.

dash-left-title = ダウンロード済みと残り
# Under the amount on disk.
dash-left-downloaded = ダウンロード済み
# Under the amount still to come.
dash-left-to-go = 残り
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = 残り{ $time }
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
       *[other] { $count }件一時停止中
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = 日ごとの追加
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = トレント

## Dashboard card: the hours grid.

dash-busy-title = ダウンロードする時間帯
dash-busy-note = 明るいほどデータ量が多い時間帯です

## Dashboard card: the 3D speed ridges.

dash-ridges-title = 過去10分間の速度
dash-ridges-empty = ダウンロード中に山が描かれます
dash-ridges-note = 高いほど、その速度だった時間が長くなります

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = ダウンロード元
dash-sources-empty = サイトがここに表示されます
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = トレントのピア
dash-networks-title = ネットワーク別
dash-networks-empty = ネットワークが見つかりません
dash-biggest-title = サイズの大きいダウンロード

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = 今日
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = { $time }で受信
tile-week = 過去7日間
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
       *[other] 稼働{ $count }日
    }
tile-average = 平均速度
tile-average-note = 今日、ダウンロード中
tile-peak = 最高速度
tile-peak-note = 今日の最速
tile-time-left = 残り時間
# Stands in for the number when there is none.
tile-none = なし
tile-left-idle = 進行中なし
# { $count } downloads are running.
tile-left-running =
    { $count ->
       *[other] { $count }件進行中
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
       *[other] { $running }件実行
    }、{ $waiting ->
       *[other] { $waiting }件待機
    }
# Time saved by downloading each file over several connections at once.
tile-saved = 最大短縮時間
tile-saved-note = ファイル分割で
tile-connections = 接続数
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = 各{ $speed }
tile-connections-none = 接続なし
tile-peers = トレントのピア
tile-peers-none = 進行中のトレントなし
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
       *[other] { $count }件のトレント
    }
tile-uploaded = 今日のアップロード
tile-uploaded-note = トレントのピアへ
# Uploaded against downloaded, such as "0.25".
tile-ratio = 還元率
tile-ratio-note = ダウンロード1あたり
# The number is a time of day, such as "14:00".
tile-busiest = ピーク時間帯
# Under "None" when nothing was downloaded.
tile-busiest-none = 過去24時間
tile-added = 今日の追加
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
       *[other] リストに{ $count }件
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = 現在
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time }前
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = 追加なし
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
       *[other] { $count }件のダウンロード
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day }曜 { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = 開始
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $time }時点  { $speed }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = 速度の履歴
history-hint = クリックしてグラフを表示
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = 最速{ $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = 最速
# { $time } such as "4 min".
history-ran = 実行時間{ $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = ストリーミング
details-stream-photos = 写真をストリーミング
details-stream-tip = テレビやスマートフォンで見る（Wi-Fi 経由）
details-close-tip = 詳細を閉じる
# Tabs.
details-tab-overview = 概要
details-tab-flow = フロー
details-tab-files = ファイル
details-tab-trackers = トラッカー
# The download's state, beside its name.
details-state-queued = 順番待ち
details-state-connecting = 接続中
details-state-downloading = ダウンロード中
details-state-paused = 一時停止中
details-state-finished = 完了
details-state-failed = エラーで停止
# Key under the strip that shows which parts of the file are done.
details-legend-done = 完了
details-legend-arriving = 受信中
details-legend-missing = 欠落
details-legend-not-yet = 未取得
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
       *[other] { $count }個のピース（各{ $size }）
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
       *[other] { $count }本の接続に分割
    }
details-map-resumable = 一時停止と再開に対応
# Said in place of the strip.
details-map-no-size = サーバーがファイルサイズを返さなかったため、チャンクマップは表示できません。
details-map-waiting = データの受信が始まると、チャンクマップが表示されます。
details-map-idle = このダウンロードが実行されると、チャンクマップが表示されます。
# Labels over the numbers under the strip.
details-downloaded = ダウンロード済み
details-download-speed = ダウンロード速度
details-upload-speed = アップロード速度
details-speed = 速度
details-time-left = 残り時間
details-peers = ピア
details-seeds = シード
details-peers-found = 検出済みのピア
details-uploaded = アップロード済み
details-connections = 接続数
details-networks = ネットワーク
# The web server the file comes from.
details-server = サーバー
details-resume = 一時停止と再開
# When the download was added.
details-added = 追加日時
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed }（制限{ $limit }）
details-checking = ファイルを確認中
# { $count } peers are connected.
details-peers-connected =
    { $count ->
       *[other] { $count }件接続中
    }
# Under "Pause and resume".
details-supported = 対応
details-not-supported = 非対応
# Under "Added".
details-added-now = たった今
details-added-minutes =
    { $count ->
       *[other] { $count }分前
    }
details-added-hours =
    { $count ->
       *[other] { $count }時間前
    }
details-added-days =
    { $count ->
       *[other] { $count }日前
    }
details-files-empty = ファイルの一覧は、ほかのピアからトレント情報を受け取ると表示されます。
details-trackers-empty = このトレントにはトラッカーがないため、Rustium Downloader は DHT ネットワークでピアを探します。

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = ネットワーク
flow-caption-connections = 接続数
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
       *[other] 接続中
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
       *[other] 使用済み
    }
flow-caption-file = ファイル
flow-caption-files = ファイル
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = / { $size }
flow-caption-peers = ピア
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
       *[other] 接続中
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
       *[other] データ送信済み
    }
flow-caption-pieces = ピース
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = / { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = 接続{ $number }
flow-earlier-connections = 以前の接続
flow-other-connections = その他の接続
# Peers grouped together after the busiest few.
flow-other-peers = その他のピア
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
       *[other] ほか{ $count }個のファイル
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = ピース
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = 送信中
flow-sent = 送信済み
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
       *[other] { $figure } · { $count }件のピア
    }
flow-nothing-received = ピアからまだ何も受信していません
flow-nothing-sent = ほかのピアにまだ何も送信していません
# Said in place of the picture.
flow-empty-torrent = ピアからデータが届き始めると、フローが表示されます。
flow-empty-web = データの受信が始まると、フローが表示されます。
flow-empty-video = 動画のダウンロードは1つのネットワークだけを使うため、分割は表示されません。
flow-empty-idle = フローはこのダウンロードの実行中に表示されます。

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader の設定
# The title at the top of the Settings window.
settings-title = 設定
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = バージョン { $version }
settings-section-general = 一般
settings-section-downloads = ダウンロード
settings-section-networks = ネットワーク
settings-section-browser = ブラウザ
settings-section-video-sites = 動画サイト
settings-section-torrents = トレント
settings-section-sharing = テレビとスマートフォン
settings-section-shortcuts = ショートカット
settings-section-help = ヘルプとツアー
settings-section-updates = アップデート
settings-section-about = 情報
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = ショートカットを検索
# Row title, shared by the torrent port and the home sharing port.
settings-port = ポート

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = 変更
# Tooltip of the Change button.
settings-folder-change-tip = 別のフォルダーを選択
# Tooltip of the folder icon button.
settings-folder-open-tip = このフォルダーを開く
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = メインフォルダーに戻す
# Button in the system's folder picker.
settings-folder-pick = このフォルダーを使用

## Settings > General

settings-general-line = Rustium Downloader の起動、終了、お知らせの方法
# Card title.
settings-general-starting = 起動と終了
# Switch on a Mac.
settings-general-start-mac = Mac の起動時に開く
# Switch on Windows.
settings-general-start-computer = パソコンの起動時に開く
settings-general-start-note = サインイン時にバックグラウンドで静かに起動し、ダウンロードを再開します
settings-general-tray = 閉じるとタスクトレイに格納
settings-general-tray-note = ウィンドウを閉じても、アプリとダウンロードは動作し続けます
# Card title.
settings-general-notifications = 通知
settings-general-notify = ダウンロード完了時に通知
settings-general-notify-note = ウィンドウの隅に短いお知らせを表示します
settings-general-language = 言語
settings-general-language-note = アプリの表示言語

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [1] ダウンロードが完了しました
       *[other] { $count }件のダウンロードが完了しました
    }

## Settings > Downloads

settings-downloads-line = 完了したファイルの保存先と、Rustium のダウンロード方法
# Card title.
settings-downloads-where = ファイルの保存先
settings-downloads-main = メインフォルダー
settings-downloads-main-note = 種類ごとのフォルダーがない限り、すべてここに保存されます
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = メインフォルダーと同じ
# Card title.
settings-downloads-speed = 速度と安定性
# How many downloads run at the same time.
settings-downloads-at-once = 同時ダウンロード数
settings-downloads-at-once-note = 残りは順番を待ちます
settings-downloads-connections = ネットワークごとの接続数
settings-downloads-connections-note = 各 Web ダウンロードは、オンになっているすべてのネットワークでこの数の接続を開きます
settings-downloads-retries = 再試行回数
settings-downloads-retries-note = 切れた接続が、あきらめるまでに再試行する回数です
settings-downloads-apply-note = 変更はすぐに反映されます。実行中のダウンロードにも、数秒以内に新しい接続数が適用されます。

## Settings > Video sites (only in editions with video sites)

settings-video-line = YouTube、Instagram、Facebook、TikTok、X のリンク用
# Card title.
settings-video-saving = 動画の保存
settings-video-folder = フォルダー
settings-video-folder-own = サイトの動画はここに保存されます
settings-video-folder-same = 「動画」フォルダーと同じ
settings-video-quality = 画質
settings-video-quality-note = リンクに複数の画質がある場合に使います。動画ごとに別の画質も選べます
settings-video-rights = 保存する権利があるものだけをダウンロードしてください。利用規約でダウンロードを認めていないサイトもあります。

## Settings > Networks

settings-networks-line = Rustium は、お使いのすべての接続で1つのファイルを取得できます
# Card title.
settings-networks-all = すべてのネットワークを同時に
# Switch.
settings-networks-combine = ネットワークを併用
settings-networks-combine-note = 各 Web ダウンロードを Wi-Fi、イーサネット、接続したスマートフォンに分けて同時に取得します
# Row title, before a choice of networks.
settings-networks-only = 次のみ使用
settings-networks-only-note = このネットワークだけでダウンロードします
# Card title.
settings-networks-yours = お使いのネットワーク
settings-networks-none = ネットワークがまだ見つかりません。ダウンロードにはこのパソコンの通常の接続を使います。
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  転送量{ $size }
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
       *[other] { $ip }  ·  { $count }件をダウンロード中
    }
settings-networks-last-on = 最後の1つになったネットワークは常にオンのままなので、ダウンロードの経路がなくなることはありません。トレントはパソコンの通常の経路を使います。

## Settings > Browser

settings-browser-line = リンクを右クリックして「Rustium Downloader でダウンロード」を選択
# Card title.
settings-browser-card = 各ブラウザの拡張機能
# A browser's state.
settings-browser-connected = 接続済み
settings-browser-not-connected = 未接続
settings-browser-not-installed = このパソコンにはありません
# The extension worked in this browser before and something broke since.
settings-browser-broken = 動作していません
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } から Rustium Downloader に接続できなくなりました。
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = 近日公開
settings-browser-firefox-note = Firefox に追加できるのは、Mozilla が確認したアドオンだけです。こちらのアドオンは準備中です。
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = 接続
settings-browser-connect-tip = { $browser }を設定して拡張機能を追加
settings-browser-reinstall = 再インストール
settings-browser-reinstall-tip = { $browser }をもう一度設定して拡張機能を追加し直す
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Chromium ベースのその他のブラウザ
settings-browser-other-note = 拡張機能を手動で追加してください。ほとんどのブラウザで使えます。
settings-browser-get-file = 拡張機能ファイルを入手
settings-browser-get-file-tip = 拡張機能を保存して、追加方法を確認
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = ファイルの右クリックメニュー
# Button beside the right-click entry when it is missing.
settings-browser-add-again = もう一度追加
settings-browser-privacy = 拡張機能は、リンクをこのパソコン上のアプリに直接渡します。ネットワークポートを開くことはなく、ほかの場所には何も送信しません。

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = { $browser }に拡張機能を追加
ext-steps-title-other = ブラウザに拡張機能を追加
ext-steps-open = { $browser }で { $page } を開きます。
ext-steps-open-other = ブラウザの拡張機能ページを開きます。ほとんどのブラウザでは { $page } です。
ext-steps-open-button = ページを開く
ext-steps-open-tip = { $browser }で { $page } を開く
ext-steps-developer = 「デベロッパー モード」をオンにします。
ext-steps-load = 「パッケージ化されていない拡張機能を読み込む」を選び、このフォルダーを選択します：
ext-steps-show-folder = フォルダーを表示
ext-steps-show-folder-tip = 拡張機能のフォルダーを開く
ext-steps-done = 次にここへ戻ります。拡張機能が追加されると、{ $browser }に「接続済み」と表示されます。
ext-steps-done-other = 次にブラウザで拡張機能のボタンをクリックします。Rustium Downloader に接続できると「接続済み」と表示されます。
ext-steps-github = 同じ拡張機能は、GitHub の各リリースにも SHA-256 チェックサム付きで含まれています。
ext-steps-github-button = リリースページ
ext-steps-github-tip = GitHub のリリースページを開く
# { $error } is the computer's own reason, in English.
ext-save-failed = 拡張機能を保存できませんでした：{ $error }
ext-open-failed = { $browser }を開けませんでした：{ $error }

## Settings > Torrents

settings-torrents-line = Magnet リンクと .torrent ファイル
# Card title.
settings-torrents-peers = ピアの検索
# Switch.
settings-torrents-incoming = ピアからの接続を許可
settings-torrents-incoming-note = ピアの少ないトレントに役立ちます。ネットワークでの許可を求められる場合があります
# Note under the port.
settings-torrents-later = Rustium Downloader の次回起動時に適用されます
settings-torrents-dht = DHT
settings-torrents-dht-note = トラッカーなしでピアを見つけます。Rustium Downloader の次回起動時に適用されます
# Card title.
settings-torrents-seeding = 完了後のアップロード
settings-torrents-seeding-note = 現在、Rustium はトレントが完了するとすぐにスウォームから離れます。これらの制限は保存されますが、有効になるのは完了後のアップロード機能が組み込まれてからです。
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = アップロードを続ける量
settings-torrents-ratio-none = すぐに停止
settings-torrents-ratio-half = 受信量の半分
settings-torrents-ratio-all = 受信量と同じ
settings-torrents-ratio-twice = 受信量の2倍
# Row title; the choices below are times.
settings-torrents-time = または最長で
settings-torrents-time-none = 制限なし
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
       *[other] { $count }時間
    }

## Settings > TV and phone

settings-sharing-line = 同じ Wi-Fi 上のブラウザで、ダウンロードしたものを見られます
# Card title.
settings-sharing-home = ホーム共有
settings-sharing-name = テレビやスマートフォンでの表示名
settings-sharing-name-note = 空欄にすると、このパソコンの名前を使います
settings-sharing-port-note = 使用中の場合、Rustium は続く番号のポートをいくつか試します
settings-sharing-apply = 変更は、次に共有を開始したときに適用されます。
# Card title.
settings-sharing-privacy = Wi-Fi でのプライバシー
settings-sharing-privacy-note = 共有中は、同じ Wi-Fi 上の誰でも、共有を選んだファイルを開けます（それ以外は開けません）。共有は自宅や職場で行い、公共の Wi-Fi では共有を停止してください。データがネットワークの外に出ることはありません。

## Settings > Help and tour

settings-help-line = Rustium Downloader の各機能の簡単なガイド
settings-help-tour = ガイドツアー
settings-help-tour-note = メインウィンドウの各部分を1つずつ紹介します
# Button.
settings-help-tour-button = ツアーを見る
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = メインウィンドウを1分で案内  { $key }
# Button above a guide.
settings-help-back = すべてのガイド
settings-help-back-tip = ガイドの一覧に戻る
# Settings > Help: a card for when something goes wrong.
settings-help-report = 問題が起きましたか？
settings-help-report-note = アプリの最近の動作レポートをコピーして、メールやメッセージに貼り付けてください。サイト名と速度だけが含まれ、完全なリンク、ファイル名、フォルダーは含まれません。
# Button.
settings-help-report-button = レポートをコピー
# The button's label for a moment after it is pressed.
settings-help-report-copied = コピーしました
# Tooltip of the button.
settings-help-report-tip = レポートをクリップボードに入れます。自動で送信されることはありません。

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = ダウンロードを追加
help-add-line = リンク、貼り付けたリンク、ドロップしたファイル
help-add-step-1 = どこかでダウンロードリンクをコピーし、アプリで Ctrl+V を押します。すぐに開始します。
help-add-step-2 = または + タイル（Ctrl+N）を押し、リンクを貼り付けて「ダウンロード」を押します。
help-add-step-3 = ウィンドウに .torrent ファイルをドロップするか、Ctrl+O で開きます。
help-add-step-4 = 完了したファイルは「ダウンロード」フォルダーに保存されます。「設定 > ダウンロード」で、種類ごとに専用のフォルダーを指定できます。
help-pause-title = 一時停止、再開、再試行
help-pause-line = ダウンロードは止まったところから再開します
help-pause-step-1 = 1つのダウンロードを一時停止するには、その一時停止ボタンを押すか、ポインターを合わせて Ctrl+P を押します。
help-pause-step-2 = 「すべて一時停止」（Ctrl+Shift+P）と「すべて再開」（Ctrl+Shift+R）はタイトルバーにあります。
help-pause-step-3 = 失敗したダウンロードには再試行ボタンが表示されます。Rustium はいつ閉じても大丈夫です。未完了のダウンロードは一時停止の状態で戻ります。
help-networks-title = すべてのネットワークを同時に
help-networks-line = Wi-Fi、イーサネット、スマートフォンで1つのファイルを
help-networks-step-1 = 2つ目のネットワークを接続します。イーサネット、または USB テザリングでスマートフォンをつなぎます。
help-networks-step-2 = Rustium は数秒以内にそれを見つけ、各 Web ダウンロードをすべてのネットワークに分けます。
help-networks-step-3 = 1つだけを使うには、サイドバーでネットワークをオフにするか、「設定 > ネットワーク」で「ネットワークを併用」をオフにします。
help-networks-step-4 = ステータスバーに各ネットワークの色と速度が表示されます。
help-tv-title = テレビやスマートフォンで見る
help-tv-line = 完了した動画、曲、写真をストリーミング
help-tv-step-1 = テレビのタイル（Ctrl+T）を押します。ストリーミングできるものがリストに表示されます。
help-tv-step-2 = 動画か曲を1つ、または写真を20枚までチェックし、「ストリーミング」を押します。
help-tv-step-3 = スマートフォンで QR コードをスキャンするか、テレビのブラウザでアドレスを開きます。どちらも同じ Wi-Fi に接続している必要があります。
help-tv-step-4 = もう一度テレビのタイルを押すと、共有を停止します。
help-torrents-title = トレント
help-torrents-line = Magnet リンクと .torrent ファイル
help-torrents-step-1 = Magnet リンクはほかのリンクと同じように貼り付けるか、.torrent ファイルを開きます。
help-torrents-step-2 = トレントを右クリックすると、ピアへの再接続、データの再チェック、強制開始ができます。
help-torrents-step-3 = 詳細パネルにピア、ファイル、トラッカーが表示されます。
help-limits-title = 速度制限
help-limits-line = ほかの用途のために余裕を残す
help-limits-step-1 = ステータスバーの「速度制限」（Ctrl+L）を押すと、すべてのダウンロードとアップロードに上限を設定できます。
help-limits-step-2 = ダウンロードを右クリックすると、そのダウンロードだけの制限を設定したり、使う接続数を変更したりできます。
help-dashboard-title = ダッシュボード
help-dashboard-line = 量、速度、ダウンロード元
help-dashboard-step-1 = サイドバーの一番上から開きます（Ctrl+0）。
help-dashboard-step-2 = 全体の進行状況、直近数分間の速度、日別や時間帯別のダウンロード量を確認できます。
help-extension-title = ブラウザ拡張機能
help-extension-line = ブラウザでリンクを右クリック
help-extension-step-1 = 「設定 > ブラウザ」で、お使いのブラウザの横にある「接続」を押します。
help-extension-step-2 = リンク、画像、動画を右クリックし、「Rustium Downloader でダウンロード」を選びます。
help-extension-step-3 = ブラウザが動作しなくなったら、そこで「再インストール」を押します。
help-video-title = サイトの動画
help-video-line = YouTube、Instagram、Facebook、TikTok、X
help-video-step-1 = ページのリンクをコピーし、Rustium に貼り付けます。
help-video-step-2 = 画質か「音声のみ」を選びます。通常の選択は「設定 > 動画サイト」で決められます。
help-video-step-3 = 再生リストの場合は、必要な動画にチェックを入れます。
help-keys-title = キーボードショートカット
help-keys-line = すべてのキーとその確認方法
help-keys-step-1 = ボタンにポインターを合わせると、その機能とキーが表示されます。
help-keys-step-2 = Ctrl+/ を押すと一覧が表示されます。「設定 > ショートカット」で検索することもできます。

## Settings > Updates

updates-line = 新しいバージョンは GitHub の Rustium Downloader リリースから入手します
# Before the version number, such as "This version 0.1.0".
updates-this-version = このバージョン
updates-not-checked = まだ確認していません
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = 最終確認：今日の{ $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = 最終確認：{ $date }
updates-checked-earlier = 最終確認：しばらく前
# While it asks GitHub.
updates-checking = 確認中
updates-latest = 最新バージョンです
# { $version } is the new version, such as "0.2.0".
updates-newer = バージョン{ $version }が公開されました
# Button.
updates-get = 入手
updates-get-tip = リリースページを開く
# Button.
updates-check-now = 今すぐ確認
updates-check-now-tip = GitHub で最新バージョンを確認
# Switch.
updates-automatic = 自動で確認
updates-automatic-note = Rustium Downloader の起動時に1日1回確認します。あなたに関する情報は送信されません
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = 新しいバージョンが公開されました
# { $version } is the new version, such as "0.2.0".
updates-ready = バージョン{ $version }の準備ができました。「設定」の「アップデート」から入手できます。
# When a check fails.
updates-error-unreadable = GitHub から Rustium が読み取れない応答が返されました
updates-error-no-curl = このパソコンには確認に使う curl がありません
updates-error-none-published = まだリリースが公開されていません
updates-error-unreachable = Rustium は GitHub に接続できませんでした。接続を確認して、もう一度お試しください

## Settings > About

about-tagline = Rust で開発された、Mac と Windows 向けの無料オープンソースのダウンロードマネージャー
# Card title.
about-this-build = このビルド
about-version = バージョン
# The day this copy was built.
about-built = ビルド日
about-commit = コミット
# When the build has no commit.
about-not-recorded = 記録なし
about-licence = ライセンス
about-licence-note = 自由に使用、改変、再配布できます
about-open-source = オープンソースのコンポーネント
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
       *[other] { $count }個のクレート（それぞれ独自のライセンス）
    }
# Buttons that open and close the list of open-source parts.
about-show = 表示
about-hide = 非表示
about-notices-tip = サードパーティの通知
# Card title.
about-find-us = 関連リンク
about-website = Web サイト
about-source = ソースコードと問題の報告
# Label beside "Rustium Browser".
about-coming-soon = 近日公開
about-browser-note = ファミリーの次のアプリです。最新情報は rustium.app でご確認ください。
about-support-title = Rustium を支援
about-support-note = Rustium Downloader は無料です。寄付をいただくと、無料のまま続けられます
# Button.
about-support = 支援する

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = 今後の予定
about-coming-01 = キューとスケジュール：夜に開始、指定時刻に停止、完了したらシャットダウン
about-coming-02 = ページ上のすべてのリンクを集めるリンク収集機能
about-coming-03 = 完了したファイルが壊れていないことを確かめるチェックサム
about-coming-04 = 作業中も最前面に表示される小さなウィンドウ
about-coming-05 = サイトごとのルール：ヘッダー、Cookie、プロキシ
about-coming-06 = ほかのダウンロードマネージャーからリストを移行
about-coming-07 = Mac でもすべてのネットワークを同時に使用
about-coming-08 = 対応言語の追加
about-coming-09 = スクリプトやアシスタント向けのコマンドラインとローカル API
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = 最高
prefs-quality-audio-only = 音声のみ

## The speed test page.

speed-title = 速度テスト
speed-subtitle = ネットワークの実際の速さ
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = ダウンロード
speed-stage-upload = アップロード
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = 最速：{ $name }
speed-choose-then-start = テスト方法を選んで開始
speed-press-start = 「開始」を押して測定
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed }でダウンロード
speed-caption-uploads = { $speed }でアップロード
speed-caption-idle = Ping、ダウンロード、アップロードをネットワークごとに測定
# Buttons and their tooltips.
speed-stop = 停止
speed-stop-tip = テストを停止
speed-start = 開始
speed-test-again = 再テスト
speed-start-tip = 速度テストを開始
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = モバイルデータのテストでは、最大{ $mb } MB のデータ通信量を使用します。
# The two ways to test, each a title with a line under it.
speed-mode-every = すべてのネットワーク
speed-mode-every-sub = 個別に、その後すべて同時に
speed-mode-one = 単一ネットワーク
speed-mode-one-sub = どれかを選択
# Title of the card for all networks at once.
speed-all-together = すべて同時
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = 単独で最速のネットワーク比
speed-failed = このネットワークでは速度テストサーバーに接続できませんでした
# Labels over each figure in a network's card.
speed-result-download = ダウンロード
speed-result-upload = アップロード
speed-result-ping = Ping
speed-result-for-downloads = ダウンロード速度
# In place of a figure that is not there yet.
speed-measuring = 測定中
speed-not-measured = 未測定
speed-waiting = 待機中
# Button that makes the share picture, and its tooltip.
speed-share = 結果をシェア
speed-share-tip = SNS 用の画像を作成（保存して、貼り付け用にコピー）
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = { $folder }に保存し、コピーしました
speed-show-in-folder = フォルダーに表示
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Cloudflare の速度テストサーバーで測定しています。実行中のダウンロードがテストと同じネットワークを使っています。
speed-footnote = Cloudflare の速度テストサーバーで測定しています。結果はパソコン、ネットワーク、時間帯によって変わります。

## The speed test's share picture: notifications once it is made.

picture-ready = 速度の画像ができました
picture-copied = コピーもしました。投稿やチャットに貼り付けられます。
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = コピーできませんでした（{ $error }）。投稿するには、フォルダーから開いてください。
picture-failed = 画像を作成できませんでした

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = 別のプログラムがクリップボードを使用しています
clip-not-cleared = クリップボードをクリアできませんでした
clip-no-memory = 画像に必要なメモリが足りません
clip-not-taken = クリップボードに画像を格納できませんでした

## The speed limits dialog.

limits-title = 速度制限
# In place of a file name when the limits are for everything.
limits-all-downloads = すべてのダウンロードの合計
limits-download = ダウンロード
limits-upload = アップロード
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = キロバイト/秒
limits-unit-mb-tip = メガバイト/秒
# { $note } is one of the three limits-note messages below.
limits-help = 0 は制限なしです。矢印ボタン、上下の方向キー、マウスホイールで変更できます。{ $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = トレントには分割数の設定はありません。見つかったすべてのピアから、同時に最大128個のピースを取得します。制限は{ $least }未満にはできません。
limits-note-web = このダウンロードのすべての接続の合計が、この制限内に収まります。
limits-note-all = Web ダウンロードとトレントの合計が、1つのダウンロード制限内に収まります。アップロード制限はトレント用です。トレントはダウンロード中に、取得済みの部分をアップロードします。
limits-connections = 接続数
# Button: the app picks the number of connections.
limits-connections-auto = 自動
limits-connections-auto-tip = Rustium に任せる
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
       *[other] このダウンロードで{ $count }本の接続を使用
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
       *[other] ファイルを同時にいくつに分けて取得するかを決めます。「自動」では各ネットワークで{ $count }本を使います。
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = 制限なし
limits-no-limit-tip = 両方の制限をクリアしてから「適用」を押します
# Buttons; each is also its own tooltip.
limits-cancel = キャンセル
limits-apply = 適用

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium をテレビで
tv-open-address = テレビ、スマートフォン、ノートパソコンのブラウザでこのアドレスを開いてください。このパソコンと同じ Wi-Fi に接続している必要があります。
tv-files-shared =
    { $count ->
       *[other] { $count }件のファイルを共有しています。
    }
tv-stop-sharing = 共有を停止
tv-stop-sharing-tip = Wi-Fi での共有を停止
tv-choose-files = ファイルを選択
tv-choose-files-tip = 共有するものを選択
# Button; also its own tooltip.
tv-done = 完了

## Watch on your TV or phone: the address of one shared file.

home-title = テレビやスマートフォンで見る
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = スマートフォンでスキャンするか、同じ Wi-Fi 上のブラウザでこのアドレスを開くと、{ $title }をスライドショーで見られます。
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = スマートフォンでスキャンするか、同じ Wi-Fi 上のブラウザでこのアドレスを開くと、「{ $title }」を再生できます。
# { $title } is what plays, such as "4 files".
home-scan-in-order = スマートフォンでスキャンするか、同じ Wi-Fi 上のブラウザでこのアドレスを開くと、{ $title }を選んだ順に再生できます。
home-tvs = ネットワーク上のテレビ
home-play-on-tv = テレビで再生
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = { $name }で再生
home-play-started = まもなくテレビで再生が始まります。
home-play-failed = テレビが受け付けませんでした

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = まだ何も選んでいません
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
       *[other] { $count }個のファイルを選択中（この順に再生）
    }
stream-selected-video = 動画を1つ選択中
stream-selected-song = 曲を1つ選択中
stream-selected-file = ファイルを1つ選択中
stream-selected-photos =
    { $count ->
       *[other] 写真を{ $count }枚選択中
    }
# The Stream button, with what it will stream.
stream-start = ストリーミング
stream-start-video = 動画をストリーミング
stream-start-song = 曲をストリーミング
stream-start-file = ファイルをストリーミング
stream-start-photos =
    { $count ->
       *[other] 写真{ $count }枚をストリーミング
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
       *[other] { $count }個のファイルをストリーミング
    }
stream-start-tip = ストリーミングを開始
stream-cancel = キャンセル
stream-cancel-tip = ストリーミングモードを終了
# Notification titles.
stream-share-failed = 共有を開始できませんでした
# { $name } is a file name.
stream-share-file-failed = { $name }を共有できませんでした
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
       *[other] 写真{ $count }枚
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
       *[other] { $count }個のファイル
    }

## The Add dialog's video part.

video-look-for = このページの動画を探す
video-look-for-tip = このページにダウンロードできる動画があるか yt-dlp で確認
video-looking = 動画を読み込み中
video-try-again = 再試行
video-try-again-tip = リンクをもう一度調べる
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
       *[other] { $count }本の動画
    }
video-live = ライブ配信はまだダウンロードできません。
video-needs-sign-in = この動画には { $site } へのサインインが必要です。下のサインインで、そのサイトを使っているブラウザーを選んでから再試行してください。
video-setup-needed = 動画のダウンロードには無料の補助プログラム (yt-dlp とそのツール) が必要で、一度だけダウンロードします: { $size }。各ファイルは使う前に検証されます。
video-setup-get = 動画ツールを入手
video-setup-tip = 今すぐダウンロードし、各ファイルを公開チェックサムと照合します
video-setup-running = 動画ツールを取得中
video-setup-progress = { $done } / { $total }
video-setup-starting = 開始しています
video-setup-failed = 動画ツールを準備できませんでした: { $reason }
video-setup-first = 先に動画ツールを入手してから、動画を追加してください。
video-setup-first-title = 先にひとつ
# Labels in front of each row of choices.
video-quality = 画質
video-sound-only = 音声のみ
video-subtitles = 字幕
video-sign-in = サインイン
# The first quality button; the others are "1080p" and the like.
video-quality-best = 最高
video-quality-best-tip = 利用できる最高の画質と音質
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
       *[other] 最大{ $count }p の画質
    }
video-quality-unreachable-tip = この動画はこの画質では提供されていません
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = ffmpeg が必要ですが見つかりません。音声はサイトの形式のまま保存されます
video-mp3-tip = 音声のみ、mp3 ファイルとして保存
video-m4a-tip = 音声のみ、m4a ファイルとして保存（音質の劣化なし）
# Subtitle choice: none.
video-subtitles-off = オフ
video-subtitles-off-tip = 字幕なし
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = サイトの音声認識で作成された字幕
video-subtitles-file-tip = 動画ファイルに埋め込み
# The subtitle choice for a playlist.
video-subtitles-english = 英語（ある場合）
# Sign-in choice: no browser.
video-sign-in-off = オフ
video-sign-in-tip = サインインが必要な動画用です。そのブラウザのサインイン情報を、このパソコン上でのみ読み取ります。ブラウザを選ばない限りオフです。
# The playlist checklist.
video-select-all = すべて選択
video-select-all-tip = リストのすべての動画にチェックを入れる、または外す
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
       *[other] { $total }本中{ $count }本を選択
    }
# { $title } is a video's title.
video-item-unavailable = { $title }（ダウンロードできません）
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = 1つのネットワーク
video-one-network-tip = 動画サイトは各リンクを1つのインターネットアドレス用に署名するため、動画はすべてではなく1つのネットワークでダウンロードされます。
video-no-ffmpeg = ffmpeg がありません：単一ファイル形式のみ
video-ytdlp-checking = yt-dlp の新しいバージョンを確認中
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp を{ $version }に更新しました
video-ytdlp-up-to-date = yt-dlp { $version }、最新の状態です
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = 更新できませんでした：{ $error }
video-check-update = 更新を確認
video-update-tip = 今すぐ yt-dlp の新しいバージョンを探します。サイトはよく変わるため、1日1回も自動で確認します。
# Notifications: each title, then its text.
video-still-looking-title = まだ読み込み中です
video-still-looking = 動画を調べています。しばらくお待ちください。
video-cannot-download-title = この動画はダウンロードできません
video-nothing-chosen-title = 何も選択されていません
video-nothing-chosen = 少なくとも1本の動画にチェックを入れてください。
video-add-failed-title = 動画を追加できませんでした
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
       *[other] { $count }件の動画リンクは追加されませんでした
    }
video-links-left-out = 動画リンクは1つずつ開くので、それぞれの画質を選べます。

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = ブラウザ
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = ブラウザ拡張機能は、ダウンロードや動画を Rustium Downloader に渡します。ブラウザに「修復が必要」と表示されたら、「修復」を押してください。
integrations-no-browser = 対応しているブラウザが見つかりません。Rustium は Chrome、Edge、Brave、Opera、Vivaldi、Firefox に対応しています。
integrations-get-extension = 拡張機能を入手
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = { $browser }用の拡張機能のページを開く
integrations-repair = 修復
integrations-repair-tip = { $browser }を再設定して接続をテスト
integrations-repaired-title = 修復しました
integrations-repaired = { $browser }から Rustium Downloader に接続できます。
integrations-not-connected = { $browser }はまだ接続されていません
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader のインストール場所が見つかりません
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Finder のクイックアクション
integrations-shell-explorer = エクスプローラーの右クリックメニュー
integrations-shell-finder-repair-tip = Finder のクイックアクションを再追加
integrations-shell-explorer-repair-tip = エクスプローラーの右クリックメニューに再追加
integrations-shell-ready = 準備完了
integrations-shell-not-added = 未追加
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = 動画や曲を右クリックして「{ $label }」を選びます。
integrations-shell-added-title = 追加しました
integrations-shell-added = 動画や曲を右クリックすると、ストリーミングできます。
# { $error } is the reason, from the system.
integrations-shell-failed = 項目を追加できませんでした（{ $error }）
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = ストリーミングできるものがありません
integrations-file-gone = そのファイルはもうありません。
integrations-share-failed = 共有を開始できませんでした
# { $name } is a file name.
integrations-share-file-failed = { $name }を共有できませんでした

## Updates: the button in the status bar.

update-restart = 再起動して更新
# { $version } is a version such as "0.5.0".
update-ready-tip = バージョン{ $version }の準備ができました。再起動してインストールします
update-available = バージョン{ $version }が公開されました
update-available-tip = リリースページを開く

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = 速度をシェア
# The two shapes of the picture, as on social apps.
picture-story = ストーリー
picture-square = 正方形
# Shown in place of the picture while it is drawn.
picture-making = 画像を作成中
picture-note = 「ピクチャ」フォルダーに保存してコピーします。そのまま投稿に貼り付けられます。
# Button.
picture-save = 保存してコピー
# Button.
picture-cancel = キャンセル
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = スマートフォン（モバイルデータ）

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = 速度テスト
# Above the big figure when every network was measured together.
card-all-networks = 全ネットワーク同時
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = イーサネット
card-net-phone = モバイルデータ
card-net-other = ネットワーク
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = すべて同時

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
ask-placeholder = 英語でコマンドを入力（例：{ $example }）
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = 押して話す  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = 聞き取り中
# Shown beside the orb while spoken words are turned into text.
ask-thinking = 認識中

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = すべて一時停止
ask-cmd-resume-all = すべて再開
ask-cmd-pause = { $name }を一時停止
ask-cmd-resume = { $name }を再開
ask-cmd-cancel = { $name }をキャンセル
ask-cmd-finish-one = { $name }の完了予定
ask-cmd-finish-all = すべての完了予定
ask-cmd-left = 残りのダウンロード
ask-cmd-download-copied = コピーしたリンクをダウンロード
ask-cmd-stream = { $name }をテレビでストリーミング
ask-cmd-pick-stream = テレビやスマートフォンで見るものを選択
ask-cmd-show-in-folder = { $name }をフォルダーに表示
ask-cmd-open-folder = ダウンロードフォルダーを開く
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = 速度を{ $speed }に制限
ask-cmd-no-limit = 速度制限を解除
ask-cmd-only-wifi = Wi-Fi だけを使用
ask-cmd-every-network = すべてのネットワークを使用
ask-cmd-help = 使えるコマンド
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = そのダウンロード
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = 一致するコマンドがありません
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = 一致するコマンドがありません。「{ $first }」や「{ $second }」を試してください

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = 「{ $words }」という名前のダウンロードはリストにありません
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = 速度も指定してください。例：「{ $example }」
# { $example } is a command the user types: "cancel the movie".
ask-say-which = キャンセルするものを指定してください。例：「{ $example }」
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = 何をすればよいかわかりません。「{ $first }」や「{ $second }」を試してください

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = そのダウンロードはもうリストにありません
ask-nothing-downloading = ダウンロード中のものはありません
ask-paused-count =
    { $count ->
       *[other] { $count }件を一時停止しました
    }
ask-nothing-paused = 一時停止中のものはありません
ask-resumed-count =
    { $count ->
       *[other] { $count }件を再開しました
    }
ask-already-done = { $name }はすでに完了しています
ask-already-paused = { $name }はすでに一時停止中です
ask-already-downloading = { $name }はすでにダウンロード中です
ask-paused-one = { $name }を一時停止しました
ask-resumed-one = { $name }を再開しました
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name }はすでに完了しています。メニューの「リストから削除」で外せます
ask-cancelled = { $name }をキャンセルしました
ask-finish-done = { $name }は完了しています
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name }はあと約{ $time }で完了します
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name }は一時停止中です（残り{ $size }）
ask-finish-paused = { $name }は一時停止中です
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name }は停止しました：{ $reason }
ask-finish-queued = { $name }は順番待ちです
ask-finish-starting = { $name }は開始中です。残り時間はまだわかりません
# { $time } is a time from "About a time" below.
ask-all-finish-in = すべてあと約{ $time }で完了します
ask-all-no-time =
    { $count ->
       *[other] { $count }件がダウンロード中です。残り時間はまだわかりません
    }
ask-nothing-left = 残りはありません。すべて完了しました
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
       *[other] 残り{ $count }件
    }
ask-left-size =
    { $count ->
       *[other] 残り{ $count }件、あと{ $size }
    }
ask-left-time =
    { $count ->
       *[other] 残り{ $count }件、約{ $time }
    }
ask-left-size-time =
    { $count ->
       *[other] 残り{ $count }件、あと{ $size }、約{ $time }
    }
ask-no-link = クリップボードにダウンロードリンクがありません
ask-bad-link = このリンクはダウンロードできません
ask-started-count =
    { $count ->
       *[other] { $count }件のダウンロードを開始しました
    }
ask-still-downloading = { $name }はまだダウンロード中です
ask-cant-play = { $name }はテレビで再生できません
ask-streaming = { $name }をストリーミング中
ask-nothing-to-watch = 見られる完了済みのものはまだありません
ask-pick-watch = 見るものを選んでください
# The download's file was shown in its folder.
ask-showing = { $name }をフォルダーに表示しました
ask-opened-folder = ダウンロードフォルダーを開きました
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = 速度制限：{ $speed }
ask-limit-off = 速度制限なし
ask-no-wifi = このパソコンには Wi-Fi ネットワークがありません
ask-only-wifi-done = Wi-Fi だけを使用中
# Every network was turned on, and the computer has only one.
ask-one-network = 使えるネットワークは1つだけです
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] { $count }つのネットワークをすべて使用中
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = 「{ $first }」「{ $second }」「{ $third }」などを試してください

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = 1分
ask-about-minutes =
    { $count ->
       *[other] { $count }分
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = 聞き取れませんでした。オーブを押して話してください
# Words were heard but no command in them.
ask-heard-no-command = コマンドを聞き取れませんでした
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = { $key }を押すと{ $name }をキャンセルします
ask-mic-off = システム設定で Rustium のマイクへのアクセスがオフになっています
ask-no-mic = マイクが見つかりません
# { $error } is the reason, from the system, in English.
ask-hear-failed = 聞き取れませんでした：{ $error }
ask-voice-busy = 音声モデルは使用中です
ask-voice-load-failed = 音声モデルを読み込めませんでした

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Rustium に話しかける
ask-offer-text = 音声はこのパソコン上で処理されます。Rustium は GitHub の sherpa-onnx プロジェクトから小さな英語音声モデル（{ $size }、Moonshine Tiny、MIT ライセンス）を一度だけ取得し、検証して専用フォルダーに保存します。話した内容が保存されたり、どこかに送信されたりすることはありません。
# Button. Two spaces before the size.
ask-offer-turn-on = 音声をオン  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = 再試行  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = 音声モデルを一度だけ取得
# Button that closes the card.
ask-offer-not-now = 後で
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = コマンドの入力を続ける  { $key }でバーを閉じる
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = 音声をオン  { $size }、このパソコン内で処理
# Tooltip on that link.
ask-voice-on-tip = オフラインで音声コマンドを使用
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = オーブか{ $keys }を押して話します
ask-voice-stop = 話し終えたら、もう一度オーブを押してください
# Link at the foot of the bar.
ask-voice-off = 音声をオフ
# Tooltip on that link.
ask-voice-off-tip = 音声モデルを削除
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = 音声モデルを取得中  { $percent }%
ask-voice-checking = 音声モデルを確認中
# Beside the orb once the voice model is in place.
ask-voice-ready = 音声を使えます。オーブを押して話してください
# After Turn voice off.
ask-voice-removed = 音声をオフにしました。モデルは削除されました

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } 選択
# { $key } is the Enter key's name.
ask-keys-run = { $key } 実行
# { $key } is the Esc key's name.
ask-keys-close = { $key } 閉じる
ask-keys-cancel = { $key } キャンセル

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = データフォルダーがありません
ask-model-folder-failed = 音声フォルダーを作成できませんでした：{ $error }
ask-model-start-failed = ダウンロードを開始できませんでした：{ $error }
ask-model-unreachable = GitHub に接続できませんでした：{ $error }
ask-model-save-failed = 音声モデルを保存できませんでした：{ $error }
ask-model-stopped = ダウンロードが停止しました：{ $error }
ask-model-too-big = ファイルが音声モデルとしては大きすぎます
ask-model-bad-fingerprint = ファイルが音声モデルのフィンガープリントと一致しなかったため、破棄しました
ask-model-unpack-failed = 音声モデルを展開できませんでした：{ $error }
ask-model-open-failed = 音声モデルを開けませんでした：{ $error }
ask-model-read-failed = 音声モデルを読み込めませんでした：{ $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = 音声モデル内の{ $file }のサイズが正しくありません
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = 音声モデル内の{ $file }がフィンガープリントと一致しませんでした
ask-model-missing-file = 音声モデルにファイルが不足していました
ask-model-place-failed = 音声モデルを配置できませんでした：{ $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = 接続済み
handoff-state-add = 拡張機能を追加
handoff-state-repair = 修復が必要
handoff-detail-cant-reach = { $browser } から Rustium Downloader に接続できません：{ $why }。
handoff-detail-version = 拡張機能 { $version }、最終接続：{ $ago }。
handoff-detail-heard = 最終接続：{ $ago }。
handoff-detail-still-added = 最終接続：{ $ago }。拡張機能は今も { $browser } に追加されていますか？
handoff-detail-ready = Rustium Downloader は { $browser } で使える状態です。拡張機能を追加すると完了します。
handoff-ago-now = たった今
handoff-ago-minutes =
    { $count ->
       *[other] { $count }分前
    }
handoff-ago-hours =
    { $count ->
       *[other] { $count }時間前
    }
handoff-ago-days =
    { $count ->
       *[other] { $count }日前
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = スマートフォン
phone-menu-line = スマートフォンからこのパソコンにリンクを送り、ダウンロードの進み具合を確認できます。
phone-none = ペアリングしたスマートフォンはまだありません。
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = スマートフォンをペアリング
phone-pair-another = 別のスマートフォンをペアリング
phone-pair-tip = スマートフォンでスキャンするコードを表示
phone-remove = 削除
phone-remove-tip = このスマートフォンを削除します。リンクを送るには、もう一度ペアリングが必要です。
phone-where = スマートフォンで：Rustium Downloader、設定、パソコン連携
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = 最終使用：たった今
phone-used-minutes =
    { $count ->
       *[other] 最終使用：{ $count }分前
    }
phone-used-hours =
    { $count ->
       *[other] 最終使用：{ $count }時間前
    }
phone-used-days =
    { $count ->
       *[other] 最終使用：{ $count }日前
    }
# The pairing screen.
phone-pair-title = スマートフォンとペアリング
phone-pair-scan = スマートフォンで Rustium Downloader を開き、「設定」の「パソコン連携」でこのコードをスキャンしてください。スマートフォンのカメラでも読み取れます。
phone-pair-once = コードは1回だけ、10分間使えます。スマートフォンとこのパソコンは同じ Wi-Fi に接続している必要があります。
# A tick box on the pairing screen, unticked for each new code.
phone-remember = このスマートフォンを記憶
phone-remember-line = チェックしないと、Rustium Downloader を閉じたときにこのパソコンはスマートフォンを忘れます。
# Under a phone paired without that tick.
phone-session = Rustium Downloader を閉じると忘れられます
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = 信頼できる家庭のネットワーク向けです。自分の Wi-Fi 上でもこの接続は暗号化されません。
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = { $phone } とペアリングしました
phone-paired-line = このスマートフォンから送ったリンクは、ここでダウンロードが始まります。
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = { $phone } から
phone-no-network = このパソコンはホームネットワークに接続していません。スマートフォンと同じ Wi-Fi に接続してください。
# { $error } is the computer's own reason, in English.
phone-link-failed = スマートフォン用の接続を開始できませんでした：{ $error }
phone-no-data-folder = Rustium Downloader のデータフォルダーが見つかりません。
