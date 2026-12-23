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
time-seconds = { $s } 秒
time-minutes = { $m } 分钟
time-minutes-seconds = { $m } 分 { $s } 秒
time-hours = { $h } 小时
time-hours-minutes = { $h } 小时 { $m } 分钟
# "12.4 MB of 340 MB"
format-progress = { $done } / { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = 周日
weekday-mon = 周一
weekday-tue = 周二
weekday-wed = 周三
weekday-thu = 周四
weekday-fri = 周五
weekday-sat = 周六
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
key-left = 向左键
key-right = 向右键
key-space = 空格键

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = 跟随系统（{ $name }）

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = 限速
status-speed-limits-tip = 限制所有下载和上传的速度
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = 限速 ↓ { $down }
status-limit-up = 限速 ↑ { $up }
status-limit-both = 限速 ↓ { $down }  ↑ { $up }
status-no-network = 未找到互联网连接

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = 添加链接
shortcut-paste-link = 粘贴链接
shortcut-open-torrent = 打开 .torrent 文件
shortcut-pause-all = 全部暂停
shortcut-resume-all = 全部继续
shortcut-speed-limits = 限速
shortcut-stream-mode = 在电视或手机上观看
# Opens the command bar where you type or say what you want.
shortcut-ask = 直接问
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = 暂停或继续
shortcut-open = 打开
shortcut-reveal = 在文件夹中显示
shortcut-remove = 从列表中移除
shortcut-stream = 投屏到电视或手机
# Tabs of the details panel.
shortcut-tab-overview = 详情：概览
shortcut-tab-flow = 详情：流向
shortcut-tab-files = 详情：文件
shortcut-tab-trackers = 详情：Tracker
shortcut-dashboard = 仪表盘
shortcut-speed-test = 测速
shortcut-all = 全部下载
shortcut-active = 正在下载
shortcut-completed = 已完成
shortcut-videos = 视频
shortcut-music = 音乐
shortcut-documents = 文档
shortcut-archives = 压缩包
shortcut-programs = 程序
shortcut-images = 图片
shortcut-search = 搜索
# The time range of the dashboard's charts.
shortcut-range-24h = 仪表盘：最近 24 小时
shortcut-range-7d = 仪表盘：最近 7 天
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = 开启或关闭网络 1
shortcut-network-2 = 开启或关闭网络 2
shortcut-network-3 = 开启或关闭网络 3
shortcut-network-4 = 开启或关闭网络 4
shortcut-network-5 = 开启或关闭网络 5
# The Esc key.
shortcut-back = 关闭详情，退出投屏模式或导览
# Switches between the light and the dark look.
shortcut-theme = 浅色或深色
shortcut-settings = 设置
shortcut-shortcuts = 键盘快捷键
shortcut-tour = 开始导览
shortcut-close-settings = 关闭设置
shortcut-mac-hide = 隐藏 Rustium Downloader（Mac）
shortcut-mac-quit = 退出 Rustium Downloader（Mac）
shortcut-win-minimise = 最小化窗口
shortcut-win-maximise = 最大化窗口
shortcut-win-close = 关闭窗口
shortcut-confirm = 确认对话框
shortcut-cancel = 取消对话框
shortcut-tour-next = 导览：下一步
shortcut-tour-back = 导览：上一步
shortcut-start-stream = 投屏模式：开始投屏

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = 下载
# Shortcuts that act on one download.
shortcut-group-selected = 鼠标指向或你选中的下载
shortcut-group-view = 导航
shortcut-group-window = 窗口和应用
shortcut-group-dialogs = 对话框、导览和投屏模式

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = 键盘快捷键
# Placeholder in the sheet's search field.
sheet-search-placeholder = 搜索快捷键
# Shown when the search finds nothing.
sheet-no-match = 没有匹配的快捷键
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = 所有快捷键一览。将鼠标悬停在按钮上可查看它的快捷键
# The same line on a Mac.
sheet-page-note-mac = 所有快捷键一览。⌘ 是 Command 键
# Button that opens the sheet over the main window.
sheet-page-open = 打开快捷键列表
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = 在主窗口上显示此列表  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = 检查更新…
menu-hide-app = 隐藏 Rustium Downloader
menu-hide-others = 隐藏其他
menu-show-all = 全部显示
menu-quit = 退出 Rustium Downloader

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = 搜索下载
# Placeholder in the link field of the Add dialog.
app-link-placeholder = 粘贴网页链接或 Magnet 链接
# Notification title; the reason comes below it.
app-link-failed-title = 无法下载此链接
# Notification when the last network that is on is switched off.
app-only-network-title = 这是你唯一的网络
app-only-network = Rustium Downloader 至少需要一个网络才能下载。
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = 剪贴板中没有链接
app-no-link = 复制一个下载链接，然后在这里按 Ctrl+V。
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = 这里没有可投屏的内容
app-cannot-stream = 只有已完成的视频、歌曲和照片可以投屏。

## Sidebar rows and the list's title for each view.

filter-all = 全部下载
filter-active = 正在下载
filter-completed = 已完成

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = 视频
kind-music = 音乐
kind-documents = 文档
kind-archives = 压缩包
kind-programs = 程序
kind-images = 图片
kind-other = 其他

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = 浅色外观
# Tooltip of the same button in the light look.
toolbar-dark-appearance = 深色外观
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = 停止选择投屏内容
toolbar-tv-sharing = 正在你的 Wi-Fi 上共享。点击查看地址
toolbar-tv-choose = 选择要在电视或手机上观看的内容
toolbar-stream = 投屏

## Sidebar.

# Group headings.
sidebar-library = 资料库
sidebar-kinds = 类型
sidebar-networks = 网络
sidebar-dashboard = 仪表盘
sidebar-speed-test = 测速
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = 使用{ $name }下载

## The download list.

# Title of the list in stream mode.
list-stream-title = 选择要投屏的内容
# Line under the title in stream mode.
list-stream-order-hint = 按想要的播放顺序，点选要在电视或手机上播放的内容。再点一次即可取消。
# Line under the title before anything was added.
list-ready = 随时可以开始
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
       *[other] { $count }个项目
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
       *[other] { $count }个下载中，速度 { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = 还没有下载
list-empty = 在任意位置复制链接后按 Ctrl+V，或手动添加。
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = 这里没有内容
list-empty-filtered = 符合此视图的下载会显示在这里。
# Empty list in stream mode.
list-empty-stream-title = 这里没有可投屏的内容
list-empty-stream = 已完成的视频、歌曲和照片可以投屏，它们会显示在这里。
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = 粘贴链接
list-add-link = 添加链接
list-open-torrent = 打开 .torrent
# Tooltip of the Open .torrent button.
list-open-torrent-tip = 打开 .torrent 文件

## One download in the list.

# Badges next to the name.
row-paused = 已暂停
row-queued = 等待中
row-failed = 失败
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
       *[other] 通过{ $count }个网络
    }
row-torrent-details = 正在获取种子详情
row-video-details = 正在获取视频详情
row-video-needs-sign-in = 需要登录：请在“添加下载”的“登录”中选择你的浏览器，然后重试
row-connecting = 正在连接
row-checking = 正在检查磁盘上的文件
row-finding-peers = 正在寻找共享用户
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
       *[other] { $count }个用户
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = 剩余 { $time }
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = 限速 { $limit }
# Button for a finished file (its tooltip says the same).
row-open = 打开
# Tooltips of the row's small buttons.
row-reveal-tip = 在文件夹中显示
row-resume-tip = 继续
row-retry-tip = 重试
row-pause-tip = 暂停
row-remove-tip = 从列表中移除（保留文件）

## A download's right-click menu.

rowmenu-open = 打开
rowmenu-pause = 暂停
rowmenu-resume = 继续
# Resume for a download that failed.
rowmenu-retry = 重试
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = 强制开始
rowmenu-reconnect = 重新连接用户
# Checks a torrent's files on disk again.
rowmenu-recheck = 强制重新校验
# Submenus for this download's own speed limits.
rowmenu-download-limit = 下载限速
rowmenu-upload-limit = 上传限速
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = 下载限速：{ $limit }
rowmenu-upload-limit-set = 上传限速：{ $limit }
rowmenu-no-limit = 不限速
# Opens the speed limits dialog for this download.
rowmenu-set-number = 设置数值…
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = 连接数
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = 连接数：{ $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
       *[other] 自动（每个网络{ $count }个）
    }
rowmenu-reveal = 在文件夹中显示
rowmenu-copy-link = 复制链接
rowmenu-copy-magnet = 复制 Magnet 链接
# Opens the details panel.
rowmenu-details = 详情
rowmenu-remove-from-list = 从列表中移除
rowmenu-remove-delete = 移除并删除文件
# Takes an unfinished download off the list.
rowmenu-remove = 移除
# Notification after Copy link.
rowmenu-link-copied = 链接已复制到剪贴板。

## The dialog that asks before a finished file is deleted.

remove-title = 要删除此文件吗？
# { $name } is the file's name, such as "holiday.mp4".
remove-body = “{ $name }”将从此电脑中删除，并从列表中移除。此操作无法撤销。
# Button that closes the dialog (its tooltip says the same).
remove-keep = 保留文件
# Button that deletes the file.
remove-delete = 删除
remove-delete-tip = 删除文件

## The Add link dialog.

add-title = 添加下载
# Note under the link field.
add-help = 网页链接会分配到你连接的所有网络上同时下载。Magnet 链接和 .torrent 文件以种子方式下载。你也可以把 .torrent 文件拖放到窗口中。
# The same note in editions that download from video sites.
add-help-video = 网页链接会分配到你连接的所有网络上同时下载。来自 YouTube、Instagram、TikTok 和其他视频网站的链接会在这里显示可选项。Magnet 链接和 .torrent 文件以种子方式下载。
# Button.
add-open-torrent = 打开 .torrent 文件
add-open-torrent-tip = 选择此电脑上的 .torrent 文件
# Buttons (each tooltip says the same).
add-cancel = 取消
add-download = 下载

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = 打开
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = 无法下载“{ $name }”
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [1] 这不是 .torrent 文件
       *[other] 有文件不是 .torrent 文件
    }
torrent-not-torrent = 这里只能打开 .torrent 文件。网页链接或 Magnet 链接请使用“添加链接”。

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = 最小化
window-maximise = 最大化
window-restore = 向下还原
window-close = 关闭

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } / { $total }
tour-welcome-title = 欢迎使用 Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = 带你快速看一圈，大约只需一分钟。之后随时可以通过 ? 按钮再看一遍。
tour-add-title = 添加下载
tour-add = 在这里粘贴网页链接或 Magnet 链接，也可以从这里打开 .torrent 文件。快捷键是 Ctrl+N 和 Ctrl+O，你也可以把 .torrent 文件拖放到窗口中。
tour-pause-title = 全部暂停或继续
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = 琥珀色按钮暂停所有下载，绿色按钮让它们从停下的地方全部继续。
tour-tv-title = 在电视或手机上观看
tour-tv = 点击电视按钮，在列表中勾选一个视频或最多20张照片，然后用手机扫描二维码，或在电视的浏览器中打开地址。
tour-search-title = 查找下载
tour-search = 输入名称的一部分即可筛选列表。按 Ctrl+F 可跳到这里。
tour-sidebar-title = 浏览你的下载
tour-sidebar = 查看正在下载或已完成的内容，或只看视频、音乐、照片等。底部是你的网络：Rustium Downloader 可以把一个网页下载分配到所有网络上，你也可以关闭其中某个。
tour-details-title = 下载详情
tour-details = 点击任意下载，查看它的分块图、速度、用户和文件。
tour-replay-title = 再看一遍导览
tour-replay = 随时点击 ? 按钮即可再次查看此导览。祝你使用 Rustium Downloader 愉快！
# Buttons on the cards (each tooltip says the same).
tour-start = 开始导览
tour-finish = 完成
tour-next = 下一步
tour-not-now = 以后再说
tour-skip = 跳过导览
tour-back = 上一步

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = 仪表盘
# Under the title while nothing downloads.
dash-summary-idle = 当前没有下载
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
       *[other] { $count }个下载中，速度 { $speed }
    }
# Button that opens the speed test.
dash-speed-test = 测速

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = 总体进度
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = 剩余 { $time }
dash-progress-working-out-size = 正在计算大小
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = 等待数据
dash-progress-all-finished = 所有下载均已完成
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = 没有剩余内容
dash-progress-nothing-running = 没有进行中的下载
# "it" is the glass ball.
dash-progress-start-hint = 开始下载即可将它填满

## Dashboard card: live speed.

dash-speed-title = 速度
# Under the title: what the chart covers.
dash-speed-span = 最近 3 分钟
# Above the live download and upload speeds.
dash-speed-download = 下载
dash-speed-upload = 上传

## Dashboard card: downloaded over time.

dash-history-title = 下载量趋势
# Buttons that pick what the chart covers.
dash-range-24h = 24 小时
dash-range-7d = 7 天
# Tooltips on those buttons.
dash-range-24h-tip = 最近 24 小时
dash-range-7d-tip = 最近 7 天
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = 最近 24 小时共 { $size }
dash-history-total-7d = 最近 7 天共 { $size }

## Dashboard card: results (finished against failed or stuck).

dash-results-title = 结果
# Under the number of finished downloads.
dash-results-finished = 已完成
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = 失败或卡住
dash-results-none-finished = 还没有完成的下载
dash-results-none-stuck = 没有卡住的下载
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
       *[other] { $count }个需要查看
    }

## Dashboard card: downloaded and left.

dash-left-title = 已下载与剩余
# Under the amount on disk.
dash-left-downloaded = 已下载
# Under the amount still to come.
dash-left-to-go = 剩余
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = 还需 { $time }
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
       *[other] { $count }个已暂停
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = 每天添加
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = 种子

## Dashboard card: the hours grid.

dash-busy-title = 下载时段
dash-busy-note = 颜色越亮，该时段下载量越大

## Dashboard card: the 3D speed ridges.

dash-ridges-title = 最近 10 分钟的速度
dash-ridges-empty = 下载时这里会逐渐出现波峰
dash-ridges-note = 越高表示在该速度停留越久

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = 下载来源
dash-sources-empty = 网站会显示在这里
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = 种子用户
dash-networks-title = 按网络
dash-networks-empty = 未找到网络
dash-biggest-title = 最大的下载

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = 今天
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = 用时 { $time }
tile-week = 最近 7 天
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
       *[other] { $count } 天有下载
    }
tile-average = 平均速度
tile-average-note = 今天下载期间
tile-peak = 最高速度
tile-peak-note = 今天最快
tile-time-left = 剩余时间
# Stands in for the number when there is none.
tile-none = 无
tile-left-idle = 没有进行中的下载
# { $count } downloads are running.
tile-left-running =
    { $count ->
       *[other] { $count }个进行中
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
       *[other] { $running } 个进行
    }，{ $waiting ->
       *[other] { $waiting } 个等待
    }
# Time saved by downloading each file over several connections at once.
tile-saved = 最多节省
tile-saved-note = 通过分段下载
tile-connections = 连接数
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = 每个 { $speed }
tile-connections-none = 没有连接
tile-peers = 种子用户
tile-peers-none = 没有进行中的种子
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
       *[other] 来自{ $count }个种子
    }
tile-uploaded = 今天上传
tile-uploaded-note = 给种子用户
# Uploaded against downloaded, such as "0.25".
tile-ratio = 回馈
tile-ratio-note = 每下载 1 份
# The number is a time of day, such as "14:00".
tile-busiest = 高峰时段
# Under "None" when nothing was downloaded.
tile-busiest-none = 最近 24 小时
tile-added = 今天添加
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
       *[other] 列表中共{ $count }个
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = 现在
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time }前
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = 没有添加
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
       *[other] { $count }个下载
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = 开始
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $time }：{ $speed }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = 速度记录
history-hint = 点击一项查看图表
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = 最快 { $speed }  ·  用时 { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = 最快
# { $time } such as "4 min".
history-ran = 用时 { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = 投屏
details-stream-photos = 投屏照片
details-stream-tip = 通过 Wi-Fi 在电视或手机上观看
details-close-tip = 关闭详情
# Tabs.
details-tab-overview = 概览
details-tab-flow = 流向
details-tab-files = 文件
details-tab-trackers = Tracker
# The download's state, beside its name.
details-state-queued = 排队等待中
details-state-connecting = 正在连接
details-state-downloading = 正在下载
details-state-paused = 已暂停
details-state-finished = 已完成
details-state-failed = 因出错而停止
# Key under the strip that shows which parts of the file are done.
details-legend-done = 已完成
details-legend-arriving = 正在接收
details-legend-missing = 缺失
details-legend-not-yet = 尚未下载
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
       *[other] { $count }个分块，每块 { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
       *[other] 分配到{ $count }个连接
    }
details-map-resumable = 支持暂停和继续
# Said in place of the strip.
details-map-no-size = 服务器没有提供文件大小，因此无法显示分块图。
details-map-waiting = 数据开始到达后就会显示分块图。
details-map-idle = 此下载运行后就会显示分块图。
# Labels over the numbers under the strip.
details-downloaded = 已下载
details-download-speed = 下载速度
details-upload-speed = 上传速度
details-speed = 速度
details-time-left = 剩余时间
details-peers = 用户
details-seeds = 做种用户
details-peers-found = 已发现用户
details-uploaded = 已上传
details-connections = 连接数
details-networks = 网络
# The web server the file comes from.
details-server = 服务器
details-resume = 暂停与继续
# When the download was added.
details-added = 添加时间
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed }（限速 { $limit }）
details-checking = 正在检查文件
# { $count } peers are connected.
details-peers-connected =
    { $count ->
       *[other] 已连接{ $count }个
    }
# Under "Pause and resume".
details-supported = 支持
details-not-supported = 不支持
# Under "Added".
details-added-now = 刚刚
details-added-minutes =
    { $count ->
       *[other] { $count } 分钟前
    }
details-added-hours =
    { $count ->
       *[other] { $count } 小时前
    }
details-added-days =
    { $count ->
       *[other] { $count } 天前
    }
details-files-empty = 文件列表会随种子详情一起从其他用户那里获取。
details-trackers-empty = 此种子没有列出 Tracker，因此 Rustium Downloader 会改用 DHT 网络寻找用户。

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = 网络
flow-caption-connections = 连接数
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
       *[other] 已打开
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
       *[other] 已使用
    }
flow-caption-file = 文件
flow-caption-files = 文件
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = 共 { $size }
flow-caption-peers = 用户
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
       *[other] 已连接
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
       *[other] 提供过数据
    }
flow-caption-pieces = 分块
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = 共 { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = 连接 { $number }
flow-earlier-connections = 之前的连接
flow-other-connections = 其他连接
# Peers grouped together after the busiest few.
flow-other-peers = 其他用户
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
       *[other] 其他{ $count }个文件
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = 分块
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = 正在上传
flow-sent = 已上传
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
       *[other] { $figure } · { $count }个用户
    }
flow-nothing-received = 还没有从用户那里收到数据
flow-nothing-sent = 还没有向其他用户上传数据
# Said in place of the picture.
flow-empty-torrent = 用户开始发送数据后，这里就会显示流向图。
flow-empty-web = 数据开始到达后，这里就会显示流向图。
flow-empty-video = 视频下载只使用一个网络，因此没有分配情况可显示。
flow-empty-idle = 此下载运行时会显示流向图。

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Rustium Downloader 设置
# The title at the top of the Settings window.
settings-title = 设置
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = 版本 { $version }
settings-section-general = 常规
settings-section-downloads = 下载
settings-section-networks = 网络
settings-section-browser = 浏览器
settings-section-video-sites = 视频网站
settings-section-torrents = 种子
settings-section-sharing = 电视和手机
settings-section-shortcuts = 快捷键
settings-section-help = 帮助和导览
settings-section-updates = 更新
settings-section-about = 关于
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = 搜索快捷键
# Row title, shared by the torrent port and the home sharing port.
settings-port = 端口

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = 更改
# Tooltip of the Change button.
settings-folder-change-tip = 选择其他文件夹
# Tooltip of the folder icon button.
settings-folder-open-tip = 打开此文件夹
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = 改回使用主文件夹
# Button in the system's folder picker.
settings-folder-pick = 使用此文件夹

## Settings > General

settings-general-line = Rustium Downloader 的启动、关闭和通知方式
# Card title.
settings-general-starting = 启动和关闭
# Switch on a Mac.
settings-general-start-mac = 随 Mac 启动
# Switch on Windows.
settings-general-start-computer = 开机时启动
settings-general-start-note = 登录时在后台静默打开，让下载继续进行
settings-general-tray = 关闭时最小化到托盘
settings-general-tray-note = 关闭窗口后，应用和下载仍会继续运行
# Card title.
settings-general-notifications = 通知
settings-general-notify = 下载完成时通知我
settings-general-notify-note = 在窗口角落显示简短提示
settings-general-language = 语言
settings-general-language-note = 应用中显示的文字

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [1] 下载已完成
       *[other] { $count }个下载已完成
    }

## Settings > Downloads

settings-downloads-line = 已完成的文件保存在哪里，以及 Rustium 怎样下载它们
# Card title.
settings-downloads-where = 文件保存位置
settings-downloads-main = 主文件夹
settings-downloads-main-note = 所有文件都保存在这里，除非该类型有自己的文件夹
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = 与主文件夹相同
# Card title.
settings-downloads-speed = 速度与稳定性
# How many downloads run at the same time.
settings-downloads-at-once = 同时下载数
settings-downloads-at-once-note = 其余的排队等待
settings-downloads-connections = 每个网络的连接数
settings-downloads-connections-note = 每个网页下载会在每个已开启的网络上打开这么多连接
settings-downloads-retries = 重试次数
settings-downloads-retries-note = 连接中断后，在放弃之前重新尝试的次数
settings-downloads-apply-note = 更改立即生效。正在进行的下载会在几秒内使用新的连接数。

## Settings > Video sites (only in editions with video sites)

settings-video-line = 用于来自 YouTube、Instagram、Facebook、TikTok 和 X 的链接
# Card title.
settings-video-saving = 保存视频
settings-video-folder = 文件夹
settings-video-folder-own = 来自网站的视频保存在这里
settings-video-folder-same = 与“视频”文件夹相同
settings-video-quality = 画质
settings-video-quality-note = 链接提供多种画质时使用。单个视频仍可另选
settings-video-rights = 请只下载你有权保存的内容。有些网站的条款不允许下载。

## Settings > Networks

settings-networks-line = Rustium 可以通过你的所有连接同时下载一个文件
# Card title.
settings-networks-all = 同时使用所有网络
# Switch.
settings-networks-combine = 合并网络
settings-networks-combine-note = 将每个网页下载分配到 Wi-Fi、以太网和已连接的手机上同时进行
# Row title, before a choice of networks.
settings-networks-only = 仅使用
settings-networks-only-note = 下载只通过此网络进行
# Card title.
settings-networks-yours = 你的网络
settings-networks-none = 还没有找到网络。下载将使用此电脑的常规连接。
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  已传输 { $size }
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
       *[other] { $ip }  ·  正在传输{ $count }个下载
    }
settings-networks-last-on = 最后一个开启的网络会始终保持开启，确保下载有网络可用。种子使用电脑的常规路由。

## Settings > Browser

settings-browser-line = 右键单击任意链接，然后选择“使用 Rustium Downloader 下载”
# Card title.
settings-browser-card = 各浏览器中的扩展
# A browser's state.
settings-browser-connected = 已连接
settings-browser-not-connected = 未连接
settings-browser-not-installed = 此电脑上未安装
# The extension worked in this browser before and something broke since.
settings-browser-broken = 无法使用
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } 无法再连接到 Rustium Downloader。
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = 即将推出
settings-browser-firefox-note = Firefox 只能添加经过 Mozilla 审核的附加组件。我们的附加组件正在准备中。
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = 连接
settings-browser-connect-tip = 设置 { $browser } 并添加扩展
settings-browser-reinstall = 重新安装
settings-browser-reinstall-tip = 重新设置 { $browser } 并再次添加扩展
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = 其他基于 Chromium 的浏览器
settings-browser-other-note = 手动添加扩展。大多数此类浏览器都适用。
settings-browser-get-file = 获取扩展文件
settings-browser-get-file-tip = 保存扩展并查看如何添加
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = 文件右键菜单
# Button beside the right-click entry when it is missing.
settings-browser-add-again = 重新添加
settings-browser-privacy = 扩展会把链接直接交给此电脑上的应用。它不会打开任何网络端口，也不会向其他任何地方发送数据。

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = 将扩展添加到 { $browser }
ext-steps-title-other = 将扩展添加到你的浏览器
ext-steps-open = 在 { $browser } 中打开 { $page }。
ext-steps-open-other = 打开浏览器的扩展页面。在大多数浏览器中，它是 { $page }。
ext-steps-open-button = 打开页面
ext-steps-open-tip = 在 { $browser } 中打开 { $page }
ext-steps-developer = 打开“开发者模式”。
ext-steps-load = 选择“加载未打包的扩展程序”，然后选择此文件夹：
ext-steps-show-folder = 显示文件夹
ext-steps-show-folder-tip = 打开扩展所在的文件夹
ext-steps-done = 然后回到这里：扩展添加好后，{ $browser } 会显示“已连接”。
ext-steps-done-other = 然后在浏览器中点击扩展的按钮：连接到 Rustium Downloader 后，它会显示“已连接”。
ext-steps-github = GitHub 上的每个版本都附带同一扩展及其 SHA-256 校验值。
ext-steps-github-button = 发布页面
ext-steps-github-tip = 在 GitHub 上打开发布页面
# { $error } is the computer's own reason, in English.
ext-save-failed = 无法保存扩展：{ $error }
ext-open-failed = 无法打开 { $browser }：{ $error }

## Settings > Torrents

settings-torrents-line = Magnet 链接和 .torrent 文件
# Card title.
settings-torrents-peers = 寻找用户
# Switch.
settings-torrents-incoming = 允许用户连接到你
settings-torrents-incoming-note = 对用户较少的种子有帮助。你的电脑可能会询问是否允许它访问网络
# Note under the port.
settings-torrents-later = 下次启动 Rustium Downloader 时生效
settings-torrents-dht = DHT
settings-torrents-dht-note = 无需 Tracker 即可寻找用户。下次启动 Rustium Downloader 时生效
# Card title.
settings-torrents-seeding = 完成后继续上传
settings-torrents-seeding-note = 种子一下载完成，Rustium 就会立即停止上传。这些限制现在就会保存，待“完成后继续上传”功能推出后生效。
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = 持续上传，直到上传量达到
settings-torrents-ratio-none = 立即停止
settings-torrents-ratio-half = 下载量的一半
settings-torrents-ratio-all = 与下载量相同
settings-torrents-ratio-twice = 下载量的两倍
# Row title; the choices below are times.
settings-torrents-time = 或最多持续
settings-torrents-time-none = 不限时
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
       *[other] { $count } 小时
    }

## Settings > TV and phone

settings-sharing-line = 在同一 Wi-Fi 下的任意浏览器中观看你下载的内容
# Card title.
settings-sharing-home = 家庭共享
settings-sharing-name = 在电视和手机上显示的名称
settings-sharing-name-note = 留空则使用此电脑的名称
settings-sharing-port-note = 如果端口已被占用，Rustium 会依次尝试后面几个
settings-sharing-apply = 更改会在下次开始共享时生效。
# Card title.
settings-sharing-privacy = Wi-Fi 上的隐私
settings-sharing-privacy-note = 共享开启期间，同一 Wi-Fi 下的任何人都能打开你选择共享的文件，且仅限这些文件。请在家里或公司共享，在公共 Wi-Fi 上请停止共享。所有数据都不会离开你的网络。

## Settings > Help and tour

settings-help-line = Rustium Downloader 各部分的简短指南
settings-help-tour = 功能导览
settings-help-tour-note = 逐一介绍主窗口的各个部分
# Button.
settings-help-tour-button = 开始导览
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = 花一分钟了解主窗口  { $key }
# Button above a guide.
settings-help-back = 所有指南
settings-help-back-tip = 返回指南列表
# Settings > Help: a card for when something goes wrong.
settings-help-report = 遇到问题了？
settings-help-report-note = 复制一份应用近期运行情况的报告，粘贴到邮件或消息里。报告只含网站和速度，绝不含完整链接、文件名或文件夹。
# Button.
settings-help-report-button = 复制报告
# The button's label for a moment after it is pressed.
settings-help-report-copied = 已复制
# Tooltip of the button.
settings-help-report-tip = 把报告放到剪贴板。不会自动发送任何内容。

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = 添加下载
help-add-line = 链接、粘贴的链接和拖入的文件
help-add-step-1 = 在任意位置复制下载链接，然后在应用中按 Ctrl+V，下载会立即开始。
help-add-step-2 = 或点击 + 按钮（Ctrl+N），粘贴链接后点击“下载”。
help-add-step-3 = 将 .torrent 文件拖放到窗口中，或按 Ctrl+O 打开。
help-add-step-4 = 已完成的文件会保存到“下载”文件夹。在“设置 > 下载”中可以为每种类型单独指定文件夹。
help-pause-title = 暂停、继续和重试
help-pause-line = 下载会从停下的地方继续
help-pause-step-1 = 点击某个下载的暂停按钮即可暂停它，也可以将鼠标指向它并按 Ctrl+P。
help-pause-step-2 = “全部暂停”（Ctrl+Shift+P）和“全部继续”（Ctrl+Shift+R）位于标题栏中。
help-pause-step-3 = 失败的下载会显示重试按钮。你可以随时关闭 Rustium：未完成的下载会以暂停状态恢复。
help-networks-title = 同时使用所有网络
help-networks-line = 用 Wi-Fi、以太网和手机下载同一个文件
help-networks-step-1 = 连接第二个网络：以太网，或通过 USB 网络共享连接手机。
help-networks-step-2 = Rustium 会在几秒内找到它，并把每个网页下载分配到所有网络上。
help-networks-step-3 = 在侧边栏中关闭某个网络，或在“设置 > 网络”中关闭“合并网络”，只使用一个网络。
help-networks-step-4 = 状态栏会显示每个网络的颜色和速度。
help-tv-title = 在电视或手机上观看
help-tv-line = 投屏已完成的视频、歌曲和照片
help-tv-step-1 = 点击电视按钮（Ctrl+T）。列表会显示可以投屏的内容。
help-tv-step-2 = 勾选一个视频或一首歌曲，或最多20张照片，然后点击“投屏”。
help-tv-step-3 = 用手机扫描二维码，或在电视的浏览器中打开地址。设备需与此电脑连接同一个 Wi-Fi。
help-tv-step-4 = 再次点击电视按钮即可停止共享。
help-torrents-title = 种子
help-torrents-line = Magnet 链接和 .torrent 文件
help-torrents-step-1 = 像粘贴其他链接一样粘贴 Magnet 链接，或打开 .torrent 文件。
help-torrents-step-2 = 右键单击种子，可以重新连接用户、重新校验数据或强制开始。
help-torrents-step-3 = 详情面板会显示它的用户、文件和 Tracker。
help-limits-title = 限速
help-limits-line = 为其他用途留出带宽
help-limits-step-1 = 点击状态栏中的“限速”（Ctrl+L），可以限制所有下载和上传的速度。
help-limits-step-2 = 右键单击某个下载，可以为它单独设置限速，或更改它使用的连接数。
help-dashboard-title = 仪表盘
help-dashboard-line = 下载了多少、有多快、来自哪里
help-dashboard-step-1 = 从侧边栏顶部打开（Ctrl+0）。
help-dashboard-step-2 = 查看总体进度、最近几分钟的速度，以及按天或按小时统计的下载量。
help-extension-title = 浏览器扩展
help-extension-line = 在浏览器中右键单击任意链接
help-extension-step-1 = 在“设置 > 浏览器”中，点击你的浏览器旁边的“连接”。
help-extension-step-2 = 右键单击链接、图片或视频，然后选择“使用 Rustium Downloader 下载”。
help-extension-step-3 = 如果某个浏览器无法正常使用，请在那里点击“重新安装”。
help-video-title = 来自网站的视频
help-video-line = YouTube、Instagram、Facebook、TikTok 和 X
help-video-step-1 = 复制页面链接并粘贴到 Rustium 中。
help-video-step-2 = 选择画质，或选择仅音频。在“设置 > 视频网站”中可以设置默认选项。
help-video-step-3 = 对于播放列表，勾选你想要的视频。
help-keys-title = 键盘快捷键
help-keys-line = 所有快捷键及其位置
help-keys-step-1 = 将鼠标悬停在任意按钮上，可以查看它的作用和快捷键。
help-keys-step-2 = 按 Ctrl+/ 查看完整列表，或打开“设置 > 快捷键”进行搜索。

## Settings > Updates

updates-line = 新版本来自 GitHub 上的 Rustium Downloader 发布页
# Before the version number, such as "This version 0.1.0".
updates-this-version = 当前版本
updates-not-checked = 尚未检查
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = 上次检查：今天 { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = 上次检查：{ $date }
updates-checked-earlier = 上次检查：较早之前
# While it asks GitHub.
updates-checking = 正在检查
updates-latest = 已是最新版本
# { $version } is the new version, such as "0.2.0".
updates-newer = 版本 { $version } 已发布
# Button.
updates-get = 获取
updates-get-tip = 打开发布页面
# Button.
updates-check-now = 立即检查
updates-check-now-tip = 向 GitHub 查询最新版本
# Switch.
updates-automatic = 自动检查
updates-automatic-note = Rustium Downloader 启动时每天检查一次。不会发送任何关于你的信息
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = 新版本已发布
# { $version } is the new version, such as "0.2.0".
updates-ready = 版本 { $version } 已就绪，可在“设置 > 更新”中获取。
# When a check fails.
updates-error-unreadable = GitHub 返回了 Rustium 无法读取的响应
updates-error-no-curl = 此电脑上没有可用于检查的 curl
updates-error-none-published = 尚未发布任何版本
updates-error-unreachable = Rustium 无法连接到 GitHub。请检查网络连接后重试

## Settings > About

about-tagline = 免费开源的 Mac 和 Windows 下载管理器，使用 Rust 编写
# Card title.
about-this-build = 构建信息
about-version = 版本
# The day this copy was built.
about-built = 构建日期
about-commit = 提交
# When the build has no commit.
about-not-recorded = 未记录
about-licence = 许可证
about-licence-note = 可自由使用、修改和分发
about-open-source = 开源组件
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
       *[other] { $count }个 crate，各自使用自己的许可证
    }
# Buttons that open and close the list of open-source parts.
about-show = 显示
about-hide = 隐藏
about-notices-tip = 第三方声明
# Card title.
about-find-us = 相关链接
about-website = 网站
about-source = 源代码和问题反馈
# Label beside "Rustium Browser".
about-coming-soon = 即将推出
about-browser-note = 同系列的下一款应用。欢迎在 rustium.app 关注最新进展。
about-support-title = 支持 Rustium
about-support-note = Rustium Downloader 是免费的。你的赞助能让它一直免费
# Button.
about-support = 赞助

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = 后续计划
about-coming-01 = 队列和计划任务：夜间开始、定时停止、完成后关机
about-coming-02 = 链接抓取器，收集页面上的所有链接
about-coming-03 = 校验和，确认已完成的文件完好无损
about-coming-04 = 工作时始终置顶的小窗口
about-coming-05 = 按网站设置规则：请求头、Cookie 和代理
about-coming-06 = 从其他下载管理器导入下载列表
about-coming-07 = 在 Mac 上同时使用所有网络
about-coming-08 = 更多语言
about-coming-09 = 命令行和本地 API，供脚本和助手使用
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = 最佳
prefs-quality-audio-only = 仅音频

## The speed test page.

speed-title = 测速
speed-subtitle = 你的网络到底有多快
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = 延迟
speed-stage-download = 下载
speed-stage-upload = 上传
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = 最快：{ $name }
speed-choose-then-start = 选择测速方式，然后开始
speed-press-start = 点击“开始”进行测速
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = 下载速度 { $speed }
speed-caption-uploads = 上传速度 { $speed }
speed-caption-idle = 逐个网络测试延迟、下载和上传速度
# Buttons and their tooltips.
speed-stop = 停止
speed-stop-tip = 停止测试
speed-start = 开始
speed-test-again = 再测一次
speed-start-tip = 开始测速
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = 测试移动数据最多会消耗 { $mb } MB 流量。
# The two ways to test, each a title with a line under it.
speed-mode-every = 所有网络
speed-mode-every-sub = 先逐个测，再一起测
speed-mode-one = 单个网络
speed-mode-one-sub = 选择一个
# Title of the card for all networks at once.
speed-all-together = 全部一起
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = 高于最快的单个网络
speed-failed = 此网络无法连接到测速服务器
# Labels over each figure in a network's card.
speed-result-download = 下载
speed-result-upload = 上传
speed-result-ping = 延迟
speed-result-for-downloads = 下载速度
# In place of a figure that is not there yet.
speed-measuring = 正在测量
speed-not-measured = 未测量
speed-waiting = 等待中
# Button that makes the share picture, and its tooltip.
speed-share = 分享结果
speed-share-tip = 生成一张发到社交媒体的图片：会保存并复制，方便粘贴
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = 已保存到 { $folder } 并复制
speed-show-in-folder = 在文件夹中显示
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = 使用 Cloudflare 的测速服务器测量。正在进行的下载会与测试共用网络。
speed-footnote = 使用 Cloudflare 的测速服务器测量。结果受电脑、网络和测试时段影响。

## The speed test's share picture: notifications once it is made.

picture-ready = 你的测速图片已生成
picture-copied = 也已复制：可以粘贴到动态或聊天中。
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = 无法复制（{ $error }）。请从文件夹中打开图片再发布。
picture-failed = 无法生成图片

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = 另一个程序正在使用剪贴板
clip-not-cleared = 无法清空剪贴板
clip-no-memory = 内存不足，无法放入图片
clip-not-taken = 剪贴板未能接收图片

## The speed limits dialog.

limits-title = 限速
# In place of a file name when the limits are for everything.
limits-all-downloads = 所有下载共用
limits-download = 下载
limits-upload = 上传
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = 千字节/秒
limits-unit-mb-tip = 兆字节/秒
# { $note } is one of the three limits-note messages below.
limits-help = 0 表示不限速。可以使用箭头按钮、上下方向键或鼠标滚轮调整。{ $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = 种子无需选择分段数：它会从找到的每个用户那里获取分块，最多同时128个。它的限速不能低于 { $least }。
limits-note-web = 此下载的所有连接合计不超过此限速。
limits-note-all = 网页下载和种子共用一个下载限速。上传限速仅适用于种子，种子在下载的同时会上传已有的部分。
limits-connections = 连接数
# Button: the app picks the number of connections.
limits-connections-auto = 自动
limits-connections-auto-tip = 由 Rustium 决定
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
       *[other] 此下载使用{ $count }个连接
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
       *[other] 文件同时分成几段获取。“自动”在每个网络上使用{ $count }个。
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = 不限速
limits-no-limit-tip = 清除两项限速，然后点击“应用”
# Buttons; each is also its own tooltip.
limits-cancel = 取消
limits-apply = 应用

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = 电视上的 Rustium
tv-open-address = 在电视、手机或笔记本电脑的浏览器中打开此地址。这些设备需要与此电脑连接同一个 Wi-Fi。
tv-files-shared =
    { $count ->
       *[other] 已共享{ $count }个文件。
    }
tv-stop-sharing = 停止共享
tv-stop-sharing-tip = 停止在 Wi-Fi 上共享
tv-choose-files = 选择文件
tv-choose-files-tip = 选择要共享的内容
# Button; also its own tooltip.
tv-done = 完成

## Watch on your TV or phone: the address of one shared file.

home-title = 在电视或手机上观看
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = 用手机扫码，或在同一 Wi-Fi 下的任意浏览器中打开此地址，以幻灯片形式观看{ $title }。
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = 用手机扫码，或在同一 Wi-Fi 下的任意浏览器中打开此地址，播放“{ $title }”。
# { $title } is what plays, such as "4 files".
home-scan-in-order = 用手机扫码，或在同一 Wi-Fi 下的任意浏览器中打开此地址，按所选顺序播放{ $title }。
home-tvs = 你网络中的电视
home-play-on-tv = 在电视上播放
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = 在{ $name }上播放
home-play-started = 电视很快就会开始播放。
home-play-failed = 电视未接受播放请求

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = 尚未选择
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
       *[other] 已选择{ $count }个文件，按此顺序播放
    }
stream-selected-video = 已选择一个视频
stream-selected-song = 已选择一首歌曲
stream-selected-file = 已选择一个文件
stream-selected-photos =
    { $count ->
       *[other] 已选择{ $count }张照片
    }
# The Stream button, with what it will stream.
stream-start = 投屏
stream-start-video = 投屏视频
stream-start-song = 投屏歌曲
stream-start-file = 投屏文件
stream-start-photos =
    { $count ->
       *[other] 投屏{ $count }张照片
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
       *[other] 投屏{ $count }个文件
    }
stream-start-tip = 开始投屏
stream-cancel = 取消
stream-cancel-tip = 退出投屏模式
# Notification titles.
stream-share-failed = 无法开始共享
# { $name } is a file name.
stream-share-file-failed = 无法共享“{ $name }”
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
       *[other] { $count }张照片
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
       *[other] { $count }个文件
    }

## The Add dialog's video part.

video-look-for = 在此页面上查找视频
video-look-for-tip = 让 yt-dlp 检查此页面是否有可下载的视频
video-looking = 正在查找视频
video-try-again = 重试
video-try-again-tip = 重新查找此链接
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
       *[other] { $count }个视频
    }
video-live = 暂时无法下载直播。
video-needs-sign-in = { $site } 要求登录后才能获取此视频。请在下方“登录”中选择你访问该网站所用的浏览器，然后重试。
video-setup-needed = 下载视频需要几个免费的辅助程序（yt-dlp 及其工具），只需下载一次：{ $size }。每个文件在使用前都会校验。
video-setup-get = 获取视频工具
video-setup-tip = 立即下载，并用公布的校验值核对每个文件
video-setup-running = 正在获取视频工具
video-setup-progress = { $done } / { $total }
video-setup-starting = 正在开始
video-setup-failed = 无法设置视频工具：{ $reason }
video-setup-first = 请先获取视频工具，然后再添加视频。
video-setup-first-title = 先做一步
# Labels in front of each row of choices.
video-quality = 画质
video-sound-only = 仅音频
video-subtitles = 字幕
video-sign-in = 登录
# The first quality button; the others are "1080p" and the like.
video-quality-best = 最佳
video-quality-best-tip = 最好的画质和音质
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
       *[other] 最高 { $count }p
    }
video-quality-unreachable-tip = 此视频没有这么高的清晰度
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = 需要 ffmpeg，但未找到；将保留网站提供的音频格式
video-mp3-tip = 仅音频，保存为 mp3 文件
video-m4a-tip = 仅音频，保存为 m4a 文件（不损失音质）
# Subtitle choice: none.
video-subtitles-off = 关
video-subtitles-off-tip = 无字幕
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = 由网站的语音识别生成
video-subtitles-file-tip = 嵌入视频文件中
# The subtitle choice for a playlist.
video-subtitles-english = 英语（如有）
# Sign-in choice: no browser.
video-sign-in-off = 关
video-sign-in-tip = 用于需要登录才能观看的视频。将使用该浏览器的登录信息，仅在此电脑上读取。除非你选择一个浏览器，否则保持关闭。
# The playlist checklist.
video-select-all = 全选
video-select-all-tip = 勾选或取消勾选列表中的所有视频
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
       *[other] 已选择{ $count }个，共{ $total }个
    }
# { $title } is a video's title.
video-item-unavailable = { $title }（无法下载）
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = 单个网络
video-one-network-tip = 视频网站会把每个链接绑定到一个网络地址，因此视频只能通过一个网络下载，而不是所有网络。
video-no-ffmpeg = 缺少 ffmpeg：仅支持单文件格式
video-ytdlp-checking = 正在检查 yt-dlp 新版本
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp 已更新到 { $version }
video-ytdlp-up-to-date = yt-dlp { $version }，已是最新
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = 更新失败：{ $error }
video-check-update = 检查更新
video-update-tip = 立即查找 yt-dlp 新版本。网站经常变化，所以它也会每天检查一次。
# Notifications: each title, then its text.
video-still-looking-title = 仍在查找
video-still-looking = 正在查找视频，请稍候。
video-cannot-download-title = 无法下载此视频
video-nothing-chosen-title = 未选择任何内容
video-nothing-chosen = 请至少勾选一个视频。
video-add-failed-title = 有视频未能添加
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
       *[other] { $count }个视频链接未添加
    }
video-links-left-out = 视频链接一次只打开一个，以便你为每个视频选择画质。

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = 浏览器
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = 浏览器扩展会把下载和视频交给 Rustium Downloader。如果某个浏览器显示“需要修复”，请点击“修复”。
integrations-no-browser = 未找到支持的浏览器。Rustium 支持 Chrome、Edge、Brave、Opera、Vivaldi 和 Firefox。
integrations-get-extension = 获取扩展
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = 打开 { $browser } 扩展的页面
integrations-repair = 修复
integrations-repair-tip = 重新设置 { $browser } 并测试连接
integrations-repaired-title = 已修复
integrations-repaired = { $browser } 已可以连接 Rustium Downloader。
integrations-not-connected = { $browser } 仍未连接
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader 找不到自身的安装位置
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = 访达快速操作
integrations-shell-explorer = 文件资源管理器右键菜单项
integrations-shell-finder-repair-tip = 重新添加访达快速操作
integrations-shell-explorer-repair-tip = 重新添加文件资源管理器右键菜单项
integrations-shell-ready = 就绪
integrations-shell-not-added = 未添加
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = 右键单击视频或歌曲，然后选择“{ $label }”。
integrations-shell-added-title = 已添加
integrations-shell-added = 右键单击视频或歌曲即可投屏。
# { $error } is the reason, from the system.
integrations-shell-failed = 无法添加菜单项（{ $error }）
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = 没有可投屏的内容
integrations-file-gone = 该文件已不存在。
integrations-share-failed = 无法开始共享
# { $name } is a file name.
integrations-share-file-failed = 无法共享“{ $name }”

## Updates: the button in the status bar.

update-restart = 重启以更新
# { $version } is a version such as "0.5.0".
update-ready-tip = 版本 { $version } 已就绪：重启即可安装
update-available = 版本 { $version } 已发布
update-available-tip = 打开发布页面

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = 分享你的速度
# The two shapes of the picture, as on social apps.
picture-story = 竖版
picture-square = 方形
# Shown in place of the picture while it is drawn.
picture-making = 正在生成图片
picture-note = 已保存到“图片”文件夹并复制，可直接粘贴到动态中。
# Button.
picture-save = 保存并复制
# Button.
picture-cancel = 取消
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = 手机（移动数据）

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = 测速
# Above the big figure when every network was measured together.
card-all-networks = 所有网络一起
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = 以太网
card-net-phone = 移动数据
card-net-other = 网络
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = 全部一起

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
ask-placeholder = 输入英文命令，例如“{ $example }”
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = 点击说话  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = 正在聆听
# Shown beside the orb while spoken words are turned into text.
ask-thinking = 正在识别

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = 全部暂停
ask-cmd-resume-all = 全部继续
ask-cmd-pause = 暂停“{ $name }”
ask-cmd-resume = 继续“{ $name }”
ask-cmd-cancel = 取消“{ $name }”
ask-cmd-finish-one = “{ $name }”什么时候完成
ask-cmd-finish-all = 全部什么时候完成
ask-cmd-left = 还剩多少
ask-cmd-download-copied = 下载我复制的内容
ask-cmd-stream = 将“{ $name }”投屏到电视
ask-cmd-pick-stream = 选择要在电视或手机上观看的内容
ask-cmd-show-in-folder = 在文件夹中显示“{ $name }”
ask-cmd-open-folder = 打开下载文件夹
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = 将速度限制为 { $speed }
ask-cmd-no-limit = 取消限速
ask-cmd-only-wifi = 仅使用 Wi-Fi
ask-cmd-every-network = 使用所有网络
ask-cmd-help = 我可以说什么
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = 该下载
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = 没有匹配的命令
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = 没有匹配的命令。试试“{ $first }”或“{ $second }”

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = 列表中没有名为“{ $words }”的下载
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = 还要说出速度，例如“{ $example }”
# { $example } is a command the user types: "cancel the movie".
ask-say-which = 请说明要取消哪个，例如“{ $example }”
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = 不确定要做什么。试试“{ $first }”或“{ $second }”

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = 该下载已不在列表中
ask-nothing-downloading = 没有正在进行的下载
ask-paused-count =
    { $count ->
       *[other] 已暂停{ $count }个下载
    }
ask-nothing-paused = 没有已暂停的下载
ask-resumed-count =
    { $count ->
       *[other] 已继续{ $count }个下载
    }
ask-already-done = “{ $name }”已完成
ask-already-paused = “{ $name }”已暂停
ask-already-downloading = “{ $name }”已在下载中
ask-paused-one = 已暂停“{ $name }”
ask-resumed-one = 已继续“{ $name }”
# Cancel was asked for a download that has finished.
ask-cancel-done = “{ $name }”已完成。可以在它的菜单中移除
ask-cancelled = 已取消“{ $name }”
ask-finish-done = “{ $name }”已完成
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = “{ $name }”约 { $time }后完成
# { $size } is a size such as "600 MB".
ask-finish-paused-left = “{ $name }”已暂停，还剩 { $size }
ask-finish-paused = “{ $name }”已暂停
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = “{ $name }”已停止：{ $reason }
ask-finish-queued = “{ $name }”正在排队等待
ask-finish-starting = “{ $name }”正在启动，暂时无法估算时间
# { $time } is a time from "About a time" below.
ask-all-finish-in = 全部约 { $time }后完成
ask-all-no-time =
    { $count ->
       *[other] { $count }个下载正在进行，暂时无法估算时间
    }
ask-nothing-left = 没有剩余了，全部完成
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
       *[other] 还剩{ $count }个下载
    }
ask-left-size =
    { $count ->
       *[other] 还剩{ $count }个下载，共 { $size }
    }
ask-left-time =
    { $count ->
       *[other] 还剩{ $count }个下载，约 { $time }
    }
ask-left-size-time =
    { $count ->
       *[other] 还剩{ $count }个下载，共 { $size }，约 { $time }
    }
ask-no-link = 剪贴板中没有下载链接
ask-bad-link = 无法下载此链接
ask-started-count =
    { $count ->
       *[other] 已开始{ $count }个下载
    }
ask-still-downloading = “{ $name }”仍在下载中
ask-cant-play = “{ $name }”无法在电视上播放
ask-streaming = 正在投屏“{ $name }”
ask-nothing-to-watch = 还没有可观看的已完成下载
ask-pick-watch = 选择要观看的内容
# The download's file was shown in its folder.
ask-showing = 已在文件夹中显示“{ $name }”
ask-opened-folder = 已打开下载文件夹
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = 限速 { $speed }
ask-limit-off = 不限速
ask-no-wifi = 此电脑上没有 Wi-Fi 网络
ask-only-wifi-done = 仅使用 Wi-Fi
# Every network was turned on, and the computer has only one.
ask-one-network = 正在使用你唯一的网络
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] 正在使用全部{ $count }个网络
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = 试试“{ $first }”、“{ $second }”或“{ $third }”

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = 1 分钟
ask-about-minutes =
    { $count ->
       *[other] { $count } 分钟
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = 没听清。请点击光球再说话
# Words were heard but no command in them.
ask-heard-no-command = 没听出命令
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = 按 { $key } 取消“{ $name }”
ask-mic-off = 系统设置中已关闭 Rustium 的麦克风权限
ask-no-mic = 未找到麦克风
# { $error } is the reason, from the system, in English.
ask-hear-failed = 无法识别语音：{ $error }
ask-voice-busy = 语音模型正忙
ask-voice-load-failed = 无法加载语音模型

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = 用语音操作 Rustium
ask-offer-text = 语音在此电脑上运行。Rustium 会从 GitHub 上的 sherpa-onnx 项目下载一次小型英语语音模型（{ $size }，Moonshine Tiny，MIT 许可证），校验后保存在它自己的文件夹中。你说的话不会被保存，也不会发送到任何地方。
# Button. Two spaces before the size.
ask-offer-turn-on = 开启语音  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = 重试  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = 下载一次语音模型
# Button that closes the card.
ask-offer-not-now = 以后再说
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = 继续输入命令  { $key } 关闭命令栏
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = 开启语音  { $size }，仅在本机运行
# Tooltip on that link.
ask-voice-on-tip = 用语音说出命令，无需联网
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = 点击光球或按 { $keys } 说话
ask-voice-stop = 说完后再点一下光球
# Link at the foot of the bar.
ask-voice-off = 关闭语音
# Tooltip on that link.
ask-voice-off-tip = 删除语音模型
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = 正在下载语音模型  { $percent }%
ask-voice-checking = 正在校验语音模型
# Beside the orb once the voice model is in place.
ask-voice-ready = 语音已就绪。点击光球说话
# After Turn voice off.
ask-voice-removed = 语音已关闭，模型已删除

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } 选择
# { $key } is the Enter key's name.
ask-keys-run = { $key } 运行
# { $key } is the Esc key's name.
ask-keys-close = { $key } 关闭
ask-keys-cancel = { $key } 取消

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = 没有数据文件夹
ask-model-folder-failed = 无法创建语音文件夹：{ $error }
ask-model-start-failed = 无法开始下载：{ $error }
ask-model-unreachable = 无法连接到 GitHub：{ $error }
ask-model-save-failed = 无法保存语音模型：{ $error }
ask-model-stopped = 下载已停止：{ $error }
ask-model-too-big = 文件超出了语音模型应有的大小
ask-model-bad-fingerprint = 文件与语音模型的校验值不符，已丢弃
ask-model-unpack-failed = 无法解压语音模型：{ $error }
ask-model-open-failed = 无法打开语音模型：{ $error }
ask-model-read-failed = 无法读取语音模型：{ $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = 语音模型中的 { $file } 大小不正确
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = 语音模型中的 { $file } 校验值不符
ask-model-missing-file = 语音模型缺少一个文件
ask-model-place-failed = 无法安装语音模型：{ $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = 已连接
handoff-state-add = 添加扩展
handoff-state-repair = 需要修复
handoff-detail-cant-reach = { $browser } 无法连接 Rustium Downloader：{ $why }。
handoff-detail-version = 扩展 { $version }，上次联系：{ $ago }。
handoff-detail-heard = 上次联系：{ $ago }。
handoff-detail-still-added = 上次联系：{ $ago }。{ $browser } 中还装有这个扩展吗？
handoff-detail-ready = Rustium Downloader 已可用于 { $browser }。添加扩展即可完成。
handoff-ago-now = 刚刚
handoff-ago-minutes =
    { $count ->
       *[other] { $count } 分钟前
    }
handoff-ago-hours =
    { $count ->
       *[other] { $count } 小时前
    }
handoff-ago-days =
    { $count ->
       *[other] { $count } 天前
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = 你的手机
phone-menu-line = 从手机把链接发送到此电脑，并查看下载进度。
phone-none = 还没有配对的手机。
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = 配对手机
phone-pair-another = 配对另一部手机
phone-pair-tip = 显示二维码，用手机扫描
phone-remove = 移除
phone-remove-tip = 移除这部手机。之后要发送链接，需要重新配对。
phone-where = 在手机上：Rustium Downloader、设置、你的电脑。
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = 上次使用：刚刚
phone-used-minutes =
    { $count ->
       *[other] 上次使用：{ $count } 分钟前
    }
phone-used-hours =
    { $count ->
       *[other] 上次使用：{ $count } 小时前
    }
phone-used-days =
    { $count ->
       *[other] 上次使用：{ $count } 天前
    }
# The pairing screen.
phone-pair-title = 配对你的手机
phone-pair-scan = 在手机上打开 Rustium Downloader，进入“设置”中的“你的电脑”，然后扫描这个二维码。也可以用手机相机扫描。
phone-pair-once = 二维码只能用一次，10 分钟内有效。手机和此电脑需要连接同一个 Wi-Fi。
# A tick box on the pairing screen, unticked for each new code.
phone-remember = 记住这部手机
phone-remember-line = 否则，Rustium Downloader 关闭时这台电脑会忘记这部手机。
# Under a phone paired without that tick.
phone-session = Rustium Downloader 关闭时将被忘记
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = 适用于你信任的家庭网络：你自己的 Wi-Fi 上的连接没有加密。
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = 已与 { $phone } 配对
phone-paired-line = 从这部手机发送的链接会在这里开始下载。
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = 来自 { $phone }
phone-no-network = 此电脑没有连接家庭网络。请把它连接到与手机相同的 Wi-Fi。
# { $error } is the computer's own reason, in English.
phone-link-failed = 无法启动手机连接：{ $error }
phone-no-data-folder = Rustium Downloader 找不到它的数据文件夹。
