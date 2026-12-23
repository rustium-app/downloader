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
unit-b = { $value } Б
unit-kb = { $value } КБ
unit-mb = { $value } МБ
unit-gb = { $value } ГБ
unit-tb = { $value } ТБ
# A speed: { $size } is a size from above, such as "12.4 MB".
unit-per-second = { $size }/с
# Megabits per second, as speed tests count.
unit-mbps = Мбит/с
# Milliseconds, for ping.
unit-ms = мс
# Short times.
time-seconds = { $s } с
time-minutes = { $m } мин
time-minutes-seconds = { $m } мин { $s } с
time-hours = { $h } ч
time-hours-minutes = { $h } ч { $m } мин
# "12.4 MB of 340 MB"
format-progress = { $done } из { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = Вс
weekday-mon = Пн
weekday-tue = Вт
weekday-wed = Ср
weekday-thu = Чт
weekday-fri = Пт
weekday-sat = Сб
month-1 = янв
month-2 = фев
month-3 = мар
month-4 = апр
month-5 = мая
month-6 = июн
month-7 = июл
month-8 = авг
month-9 = сен
month-10 = окт
month-11 = ноя
month-12 = дек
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
key-left = Влево
key-right = Вправо
key-space = Пробел

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Как на компьютере ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Ограничения скорости
status-speed-limits-tip = Ограничить скорость всех загрузок и отдачи
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Ограничение ↓ { $down }
status-limit-up = Ограничение ↑ { $up }
status-limit-both = Ограничение ↓ { $down }  ↑ { $up }
status-no-network = Нет подключения к интернету

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Добавить ссылку
shortcut-paste-link = Вставить ссылку
shortcut-open-torrent = Открыть файл .torrent
shortcut-pause-all = Приостановить все
shortcut-resume-all = Продолжить все
shortcut-speed-limits = Ограничения скорости
shortcut-stream-mode = Смотреть на телевизоре или телефоне
# Opens the command bar where you type or say what you want.
shortcut-ask = Просто спросите
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Приостановить или продолжить
shortcut-open = Открыть
shortcut-reveal = Показать в папке
shortcut-remove = Убрать из списка
shortcut-stream = Транслировать на телевизор или телефон
# Tabs of the details panel.
shortcut-tab-overview = Сведения: общее
shortcut-tab-flow = Сведения: поток
shortcut-tab-files = Сведения: файлы
shortcut-tab-trackers = Сведения: трекеры
shortcut-dashboard = Обзор
shortcut-speed-test = Тест скорости
shortcut-all = Все загрузки
shortcut-active = Активные
shortcut-completed = Готово
shortcut-videos = Видео
shortcut-music = Музыка
shortcut-documents = Документы
shortcut-archives = Архивы
shortcut-programs = Программы
shortcut-images = Изображения
shortcut-search = Поиск
# The time range of the dashboard's charts.
shortcut-range-24h = Обзор: последние 24 часа
shortcut-range-7d = Обзор: последние 7 дней
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Включить или выключить сеть 1
shortcut-network-2 = Включить или выключить сеть 2
shortcut-network-3 = Включить или выключить сеть 3
shortcut-network-4 = Включить или выключить сеть 4
shortcut-network-5 = Включить или выключить сеть 5
# The Esc key.
shortcut-back = Закрыть сведения, выйти из режима трансляции или тура
# Switches between the light and the dark look.
shortcut-theme = Светлая или тёмная тема
shortcut-settings = Настройки
shortcut-shortcuts = Сочетания клавиш
shortcut-tour = Пройти тур
shortcut-close-settings = Закрыть настройки
shortcut-mac-hide = Скрыть Rustium Downloader (Mac)
shortcut-mac-quit = Завершить Rustium Downloader (Mac)
shortcut-win-minimise = Свернуть окно
shortcut-win-maximise = Развернуть окно
shortcut-win-close = Закрыть окно
shortcut-confirm = Подтвердить в диалоговом окне
shortcut-cancel = Отменить в диалоговом окне
shortcut-tour-next = Тур: далее
shortcut-tour-back = Тур: назад
shortcut-start-stream = Режим трансляции: начать

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = Загрузки
# Shortcuts that act on one download.
shortcut-group-selected = Загрузка под указателем или выбранная
shortcut-group-view = Навигация
shortcut-group-window = Окно и приложение
shortcut-group-dialogs = Диалоговые окна, тур и режим трансляции

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Сочетания клавиш
# Placeholder in the sheet's search field.
sheet-search-placeholder = Поиск сочетаний клавиш
# Shown when the search finds nothing.
sheet-no-match = Нет подходящих сочетаний
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Все клавиши в одном месте. Наведите указатель на кнопку, чтобы увидеть её сочетание
# The same line on a Mac.
sheet-page-note-mac = Все клавиши в одном месте. Значок ⌘ означает клавишу Command
# Button that opens the sheet over the main window.
sheet-page-open = Открыть список
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Показать этот список поверх главного окна  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Проверить обновления…
menu-hide-app = Скрыть Rustium Downloader
menu-hide-others = Скрыть остальные
menu-show-all = Показать все
menu-quit = Завершить Rustium Downloader

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = Поиск загрузок
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Вставьте веб- или Magnet-ссылку
# Notification title; the reason comes below it.
app-link-failed-title = Эту ссылку нельзя скачать
# Notification when the last network that is on is switched off.
app-only-network-title = Это ваша единственная сеть
app-only-network = Для загрузки Rustium Downloader нужна хотя бы одна сеть.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = В буфере обмена нет ссылки
app-no-link = Скопируйте ссылку для загрузки и нажмите здесь Ctrl+V.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Здесь нечего транслировать
app-cannot-stream = Транслировать можно только скачанные видео, музыку и фото.

## Sidebar rows and the list's title for each view.

filter-all = Все загрузки
filter-active = Активные
filter-completed = Готово

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Видео
kind-music = Музыка
kind-documents = Документы
kind-archives = Архивы
kind-programs = Программы
kind-images = Изображения
kind-other = Другое

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Светлая тема
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Тёмная тема
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Отменить выбор для трансляции
toolbar-tv-sharing = Доступно в вашей сети Wi-Fi. Нажмите, чтобы увидеть адрес
toolbar-tv-choose = Выбрать, что смотреть на телевизоре или телефоне
toolbar-stream = Трансляция

## Sidebar.

# Group headings.
sidebar-library = Библиотека
sidebar-kinds = Типы файлов
sidebar-networks = Сети
sidebar-dashboard = Обзор
sidebar-speed-test = Тест скорости
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = Использовать { $name } для загрузок

## The download list.

# Title of the list in stream mode.
list-stream-title = Выберите, что транслировать
# Line under the title in stream mode.
list-stream-order-hint = Нажимайте на то, что воспроизвести на телевизоре или телефоне, в нужном порядке. Нажмите ещё раз, чтобы убрать.
# Line under the title before anything was added.
list-ready = Готово к работе
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } загрузка
        [few] { $count } загрузки
        [many] { $count } загрузок
       *[other] { $count } загрузки
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $count } скачивается со скоростью { $speed }
        [few] { $count } скачиваются со скоростью { $speed }
        [many] { $count } скачиваются со скоростью { $speed }
       *[other] { $count } скачивается со скоростью { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = Загрузок пока нет
list-empty = Скопируйте ссылку где угодно и нажмите Ctrl+V или добавьте её вручную.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Здесь пусто
list-empty-filtered = Здесь появятся подходящие загрузки.
# Empty list in stream mode.
list-empty-stream-title = Здесь нечего транслировать
list-empty-stream = Транслировать можно скачанные видео, музыку и фото. Они появятся здесь.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Вставить ссылку
list-add-link = Добавить ссылку
list-open-torrent = Открыть .torrent
# Tooltip of the Open .torrent button.
list-open-torrent-tip = Открыть файл .torrent

## One download in the list.

# Badges next to the name.
row-paused = Приостановлено
row-queued = В очереди
row-failed = Ошибка
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] через { $count } сеть
        [few] через { $count } сети
        [many] через { $count } сетей
       *[other] через { $count } сети
    }
row-torrent-details = Получение данных торрента
row-video-details = Получение данных видео
row-video-needs-sign-in = Нужен вход: выберите браузер в разделе Вход окна Добавить загрузку и повторите
row-connecting = Подключение
row-checking = Проверка файлов на диске
row-finding-peers = Поиск пиров
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } пир
        [few] { $count } пира
        [many] { $count } пиров
       *[other] { $count } пира
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = Осталось { $time }
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = ограничение { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Открыть
# Tooltips of the row's small buttons.
row-reveal-tip = Показать в папке
row-resume-tip = Продолжить
row-retry-tip = Повторить
row-pause-tip = Пауза
row-remove-tip = Убрать из списка (файл останется)

## A download's right-click menu.

rowmenu-open = Открыть
rowmenu-pause = Пауза
rowmenu-resume = Продолжить
# Resume for a download that failed.
rowmenu-retry = Повторить
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Запустить вне очереди
rowmenu-reconnect = Переподключиться к пирам
# Checks a torrent's files on disk again.
rowmenu-recheck = Проверить заново
# Submenus for this download's own speed limits.
rowmenu-download-limit = Ограничение загрузки
rowmenu-upload-limit = Ограничение отдачи
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = Ограничение загрузки: { $limit }
rowmenu-upload-limit-set = Ограничение отдачи: { $limit }
rowmenu-no-limit = Без ограничений
# Opens the speed limits dialog for this download.
rowmenu-set-number = Задать число...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Соединения
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Соединения: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] Авто ({ $count } на сеть)
        [few] Авто ({ $count } на сеть)
        [many] Авто ({ $count } на сеть)
       *[other] Авто ({ $count } на сеть)
    }
rowmenu-reveal = Показать в папке
rowmenu-copy-link = Копировать ссылку
rowmenu-copy-magnet = Копировать Magnet-ссылку
# Opens the details panel.
rowmenu-details = Подробнее
rowmenu-remove-from-list = Убрать из списка
rowmenu-remove-delete = Убрать и удалить файл
# Takes an unfinished download off the list.
rowmenu-remove = Убрать
# Notification after Copy link.
rowmenu-link-copied = Ссылка скопирована в буфер обмена.

## The dialog that asks before a finished file is deleted.

remove-title = Удалить этот файл?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = Файл «{ $name }» будет удалён с этого компьютера и убран из списка. Это действие нельзя отменить.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Оставить файл
# Button that deletes the file.
remove-delete = Удалить
remove-delete-tip = Удалить файл

## The Add link dialog.

add-title = Добавить загрузку
# Note under the link field.
add-help = Веб-ссылки распределяются по всем сетям, к которым вы подключены. Magnet-ссылки и файлы .torrent скачиваются как торренты. Файлы .torrent можно также перетащить в окно.
# The same note in editions that download from video sites.
add-help-video = Веб-ссылки распределяются по всем сетям, к которым вы подключены. Для ссылок с YouTube, Instagram, TikTok и других видеосайтов здесь появятся варианты. Magnet-ссылки и файлы .torrent скачиваются как торренты.
# Button.
add-open-torrent = Открыть файл .torrent
add-open-torrent-tip = Выбрать файлы .torrent на этом компьютере
# Buttons (each tooltip says the same).
add-cancel = Отмена
add-download = Скачать

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Открыть
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = Не удаётся скачать «{ $name }»
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [1] Это не файл .torrent
        [one] Не все файлы в формате .torrent
        [few] Не все файлы в формате .torrent
        [many] Не все файлы в формате .torrent
       *[other] Не все файлы в формате .torrent
    }
torrent-not-torrent = Здесь можно открыть только файлы .torrent. Для веб- или Magnet-ссылки используйте «Добавить ссылку».

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Свернуть
window-maximise = Развернуть
window-restore = Свернуть в окно
window-close = Закрыть

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } из { $total }
tour-welcome-title = Добро пожаловать в Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Небольшой тур по приложению. Он займёт около минуты, и его всегда можно повторить кнопкой «?».
tour-add-title = Добавить загрузку
tour-add = Вставьте сюда веб-ссылку или Magnet-ссылку либо откройте файл .torrent. Сочетания клавиш: Ctrl+N и Ctrl+O. Файлы .torrent можно также перетащить в окно.
tour-pause-title = Приостановить или продолжить всё
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = Жёлтая кнопка приостанавливает все загрузки. Зелёная продолжает их с того места, где они остановились.
tour-tv-title = Смотрите на телевизоре или телефоне
tour-tv = Нажмите кнопку с телевизором, отметьте в списке видео или до 20 фото, затем отсканируйте QR-код телефоном или откройте адрес в браузере телевизора.
tour-search-title = Найти загрузку
tour-search = Введите часть имени, чтобы отфильтровать список. Сюда же ведёт Ctrl+F.
tour-sidebar-title = Ваши загрузки
tour-sidebar = Здесь можно показать активные или готовые загрузки либо только видео, музыку, фото и другое. Внизу ваши сети: Rustium Downloader может распределить веб-загрузку по всем сразу, а любую из них можно отключить.
tour-details-title = Сведения о загрузке
tour-details = Нажмите на любую загрузку, чтобы увидеть карту частей, скорость, пиров и файлы.
tour-replay-title = Повторить тур
tour-replay = Нажмите «?» в любой момент, чтобы снова пройти тур. Приятной работы с Rustium Downloader!
# Buttons on the cards (each tooltip says the same).
tour-start = Начать тур
tour-finish = Завершить
tour-next = Далее
tour-not-now = Не сейчас
tour-skip = Пропустить тур
tour-back = Назад

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Обзор
# Under the title while nothing downloads.
dash-summary-idle = Сейчас ничего не загружается
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $count } скачивается со скоростью { $speed }
        [few] { $count } скачиваются со скоростью { $speed }
        [many] { $count } скачиваются со скоростью { $speed }
       *[other] { $count } скачивается со скоростью { $speed }
    }
# Button that opens the speed test.
dash-speed-test = Тест скорости

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Общий прогресс
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = Осталось { $time }
dash-progress-working-out-size = Определение размера
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = Ожидание данных
dash-progress-all-finished = Всё завершено
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = Загружать больше нечего
dash-progress-nothing-running = Ничего не запущено
# "it" is the glass ball.
dash-progress-start-hint = Начните загрузку

## Dashboard card: live speed.

dash-speed-title = Скорость
# Under the title: what the chart covers.
dash-speed-span = Последние 3 минуты
# Above the live download and upload speeds.
dash-speed-download = Загрузка
dash-speed-upload = Отдача

## Dashboard card: downloaded over time.

dash-history-title = Динамика загрузок
# Buttons that pick what the chart covers.
dash-range-24h = 24 часа
dash-range-7d = 7 дней
# Tooltips on those buttons.
dash-range-24h-tip = Последние 24 часа
dash-range-7d-tip = Последние 7 дней
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = { $size } за 24 часа
dash-history-total-7d = { $size } за 7 дней

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Итоги
# Under the number of finished downloads.
dash-results-finished = Завершено
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = С ошибкой
dash-results-none-finished = Пока ничего не завершено
dash-results-none-stuck = Ничего не зависло
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } требует внимания
        [few] { $count } требуют внимания
        [many] { $count } требуют внимания
       *[other] { $count } требуют внимания
    }

## Dashboard card: downloaded and left.

dash-left-title = Загружено и осталось
# Under the amount on disk.
dash-left-downloaded = Загружено
# Under the amount still to come.
dash-left-to-go = Осталось
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = Осталось { $time }
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } на паузе
        [few] { $count } на паузе
        [many] { $count } на паузе
       *[other] { $count } на паузе
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Добавлено по дням
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Торренты

## Dashboard card: the hours grid.

dash-busy-title = Когда вы скачиваете
dash-busy-note = Чем ярче час, тем больше данных

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Скорость за последние 10 минут
dash-ridges-empty = Гребни появляются во время загрузки
dash-ridges-note = Чем выше, тем дольше держалась эта скорость

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = Откуда скачано
dash-sources-empty = Здесь появятся сайты
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Пиры торрентов
dash-networks-title = По сетям
dash-networks-empty = Сети не найдены
dash-biggest-title = Самые большие загрузки

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Сегодня
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = За { $time }
tile-week = За 7 дней
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] Активных дней: { $count }
        [few] Активных дней: { $count }
        [many] Активных дней: { $count }
       *[other] Активных дней: { $count }
    }
tile-average = Средняя
tile-average-note = Сегодня, в работе
tile-peak = Максимум
tile-peak-note = За сегодня
tile-time-left = Осталось
# Stands in for the number when there is none.
tile-none = Нет
tile-left-idle = Ничего не идёт
# { $count } downloads are running.
tile-left-running =
    { $count ->
        [one] { $count } в работе
        [few] { $count } в работе
        [many] { $count } в работе
       *[other] { $count } в работе
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } идёт
        [few] { $running } идут
        [many] { $running } идут
       *[other] { $running } идут
    }, { $waiting ->
        [one] { $waiting } ждёт
        [few] { $waiting } ждут
        [many] { $waiting } ждут
       *[other] { $waiting } ждут
    }
# Time saved by downloading each file over several connections at once.
tile-saved = Экономия до
tile-saved-note = Делением файлов
tile-connections = Соединения
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = По { $speed }
tile-connections-none = Нет открытых
tile-peers = Пиры торрентов
tile-peers-none = Торрентов нет
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] В { $count } торренте
        [few] В { $count } торрентах
        [many] В { $count } торрентах
       *[other] В { $count } торрентах
    }
tile-uploaded = Отдано сегодня
tile-uploaded-note = Пирам торрентов
# Uploaded against downloaded, such as "0.25".
tile-ratio = Отдано
tile-ratio-note = На 1 скачанное
# The number is a time of day, such as "14:00".
tile-busiest = Пиковый час
# Under "None" when nothing was downloaded.
tile-busiest-none = За 24 часа
tile-added = Новые сегодня
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] { $count } в списке
        [few] { $count } в списке
        [many] { $count } в списке
       *[other] { $count } в списке
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Сейчас
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = { $time } назад
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Ничего не добавлено
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } загрузка
        [few] { $count } загрузки
        [many] { $count } загрузок
       *[other] { $count } загрузки
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Начало
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $time }: { $speed }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = История скорости
history-hint = Нажмите, чтобы увидеть график
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = До { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = Максимум
# { $time } such as "4 min".
history-ran = Длилась { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Транслировать
details-stream-photos = Транслировать фото
details-stream-tip = Смотреть на телевизоре или телефоне по Wi-Fi
details-close-tip = Закрыть сведения
# Tabs.
details-tab-overview = Общее
details-tab-flow = Поток
details-tab-files = Файлы
details-tab-trackers = Трекеры
# The download's state, beside its name.
details-state-queued = Ждёт своей очереди
details-state-connecting = Подключение
details-state-downloading = Скачивание
details-state-paused = Приостановлено
details-state-finished = Завершено
details-state-failed = Остановлено из-за ошибки
# Key under the strip that shows which parts of the file are done.
details-legend-done = Готово
details-legend-arriving = Поступает
details-legend-missing = Отсутствует
details-legend-not-yet = Ещё нет
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $count } часть по { $size }
        [few] { $count } части по { $size }
        [many] { $count } частей по { $size }
       *[other] { $count } части по { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] Распределено по { $count } соединению
        [few] Распределено по { $count } соединениям
        [many] Распределено по { $count } соединениям
       *[other] Распределено по { $count } соединения
    }
details-map-resumable = Поддерживает докачку
# Said in place of the strip.
details-map-no-size = Сервер не сообщил размер файла, поэтому карты частей нет.
details-map-waiting = Карта частей появится, как только начнут поступать данные.
details-map-idle = Карта частей появится, когда загрузка будет запущена.
# Labels over the numbers under the strip.
details-downloaded = Загружено
details-download-speed = Скорость загрузки
details-upload-speed = Скорость отдачи
details-speed = Скорость
details-time-left = Осталось
details-peers = Пиры
details-seeds = Сиды
details-peers-found = Найдено пиров
details-uploaded = Отдано
details-connections = Соединения
details-networks = Сети
# The web server the file comes from.
details-server = Сервер
details-resume = Докачка
# When the download was added.
details-added = Добавлено
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (ограничение { $limit })
details-checking = Проверка файлов
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } подключён
        [few] { $count } подключены
        [many] { $count } подключено
       *[other] { $count } подключено
    }
# Under "Pause and resume".
details-supported = Поддерживается
details-not-supported = Не поддерживается
# Under "Added".
details-added-now = только что
details-added-minutes =
    { $count ->
        [one] { $count } минуту назад
        [few] { $count } минуты назад
        [many] { $count } минут назад
       *[other] { $count } минуты назад
    }
details-added-hours =
    { $count ->
        [one] { $count } час назад
        [few] { $count } часа назад
        [many] { $count } часов назад
       *[other] { $count } часа назад
    }
details-added-days =
    { $count ->
        [one] { $count } день назад
        [few] { $count } дня назад
        [many] { $count } дней назад
       *[other] { $count } дня назад
    }
details-files-empty = Список файлов придёт вместе с данными торрента от других пиров.
details-trackers-empty = В этом торренте нет трекеров, поэтому Rustium Downloader ищет пиров через сеть DHT.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Сети
flow-caption-connections = Соединения
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] открыто
        [few] открыто
        [many] открыто
       *[other] открыто
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] использовано
        [few] использовано
        [many] использовано
       *[other] использовано
    }
flow-caption-file = Файл
flow-caption-files = Файлы
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = из { $size }
flow-caption-peers = Пиры
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] подключён
        [few] подключены
        [many] подключено
       *[other] подключено
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] прислал данные
        [few] прислали данные
        [many] прислали данные
       *[other] прислали данные
    }
flow-caption-pieces = Части
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = из { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Соединение { $number }
flow-earlier-connections = Прежние соединения
flow-other-connections = Другие соединения
# Peers grouped together after the busiest few.
flow-other-peers = Другие пиры
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] Ещё { $count } файл
        [few] Ещё { $count } файла
        [many] Ещё { $count } файлов
       *[other] Ещё { $count } файла
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Части
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Отдача
flow-sent = Отдано
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } пир
        [few] { $figure } · { $count } пира
        [many] { $figure } · { $count } пиров
       *[other] { $figure } · { $count } пира
    }
flow-nothing-received = От пиров пока ничего не получено
flow-nothing-sent = Другим пирам пока ничего не отдано
# Said in place of the picture.
flow-empty-torrent = Поток появится, как только пиры начнут присылать данные.
flow-empty-web = Поток появится, как только начнут поступать данные.
flow-empty-video = Видео скачивается через одну сеть, поэтому распределения нет.
flow-empty-idle = Поток виден, пока загрузка запущена.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Настройки Rustium Downloader
# The title at the top of the Settings window.
settings-title = Настройки
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Версия { $version }
settings-section-general = Общие
settings-section-downloads = Загрузки
settings-section-networks = Сети
settings-section-browser = Браузер
settings-section-video-sites = Видеосайты
settings-section-torrents = Торренты
settings-section-sharing = Телевизор и телефон
settings-section-shortcuts = Сочетания клавиш
settings-section-help = Справка и тур
settings-section-updates = Обновления
settings-section-about = О приложении
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Поиск сочетаний клавиш
# Row title, shared by the torrent port and the home sharing port.
settings-port = Порт

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Изменить
# Tooltip of the Change button.
settings-folder-change-tip = Выбрать другую папку
# Tooltip of the folder icon button.
settings-folder-open-tip = Открыть эту папку
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Снова использовать основную папку
# Button in the system's folder picker.
settings-folder-pick = Выбрать эту папку

## Settings > General

settings-general-line = Как Rustium Downloader запускается, закрывается и держит вас в курсе
# Card title.
settings-general-starting = Запуск и закрытие
# Switch on a Mac.
settings-general-start-mac = Запускать вместе с Mac
# Switch on Windows.
settings-general-start-computer = Запускать вместе с компьютером
settings-general-start-note = Незаметно запускается в фоне при входе в систему, чтобы загрузки продолжились
settings-general-tray = Сворачивать в трей
settings-general-tray-note = При закрытии окна приложение и загрузки продолжают работать
# Card title.
settings-general-notifications = Уведомления
settings-general-notify = Сообщать о завершении загрузки
settings-general-notify-note = Короткое уведомление в углу окна
settings-general-language = Язык
settings-general-language-note = Язык интерфейса приложения

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [1] Загрузка завершена
        [one] { $count } загрузка завершена
        [few] { $count } загрузки завершены
        [many] { $count } загрузок завершено
       *[other] { $count } загрузки завершено
    }

## Settings > Downloads

settings-downloads-line = Куда сохраняются готовые файлы и как усердно Rustium над ними работает
# Card title.
settings-downloads-where = Куда сохраняются файлы
settings-downloads-main = Основная папка
settings-downloads-main-note = Сюда сохраняется всё, если для типа файлов не задана своя папка
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Та же, что и основная
# Card title.
settings-downloads-speed = Скорость и надёжность
# How many downloads run at the same time.
settings-downloads-at-once = Загрузок одновременно
settings-downloads-at-once-note = Остальные ждут своей очереди
settings-downloads-connections = Соединения в каждой сети
settings-downloads-connections-note = Каждая веб-загрузка открывает столько соединений в каждой включённой сети
settings-downloads-retries = Повторные попытки
settings-downloads-retries-note = Сколько раз оборванное соединение пробует снова, прежде чем сдаться
settings-downloads-apply-note = Изменения применяются сразу. Уже запущенные загрузки подхватят новое число соединений за несколько секунд.

## Settings > Video sites (only in editions with video sites)

settings-video-line = Для ссылок с YouTube, Instagram, Facebook, TikTok и X
# Card title.
settings-video-saving = Сохранение видео
settings-video-folder = Папка
settings-video-folder-own = Сюда сохраняются видео с сайтов
settings-video-folder-same = Та же, что и папка «Видео»
settings-video-quality = Качество
settings-video-quality-note = Если ссылка предлагает несколько вариантов. Для отдельного видео можно выбрать другое
settings-video-rights = Скачивайте только то, что вы вправе хранить. Правила некоторых сайтов запрещают скачивание.

## Settings > Networks

settings-networks-line = Rustium может скачивать один файл через все ваши подключения сразу
# Card title.
settings-networks-all = Все сети сразу
# Switch.
settings-networks-combine = Объединять сети
settings-networks-combine-note = Распределяет каждую веб-загрузку сразу по Wi-Fi, Ethernet и подключённому телефону
# Row title, before a choice of networks.
settings-networks-only = Использовать только
settings-networks-only-note = Загрузки идут только через эту сеть
# Card title.
settings-networks-yours = Ваши сети
settings-networks-none = Сети пока не найдены. Загрузки используют обычное подключение компьютера.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  передано { $size }
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  идёт { $count } загрузка
        [few] { $ip }  ·  идут { $count } загрузки
        [many] { $ip }  ·  идёт { $count } загрузок
       *[other] { $ip }  ·  идёт { $count } загрузки
    }
settings-networks-last-on = Последняя включённая сеть всегда остаётся включённой, чтобы загрузкам было через что идти. Торренты используют обычный маршрут компьютера.

## Settings > Browser

settings-browser-line = Щёлкните любую ссылку правой кнопкой мыши и выберите «Скачать через Rustium Downloader»
# Card title.
settings-browser-card = Расширение в каждом браузере
# A browser's state.
settings-browser-connected = Подключено
settings-browser-not-connected = Не подключено
settings-browser-not-installed = Нет на этом компьютере
# The extension worked in this browser before and something broke since.
settings-browser-broken = Не работает
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = { $browser } больше не связывается с Rustium Downloader.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Скоро
settings-browser-firefox-note = Firefox добавляет только дополнения, проверенные Mozilla. Наше уже в пути.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Подключить
settings-browser-connect-tip = Настроить { $browser } и добавить расширение
settings-browser-reinstall = Переустановить
settings-browser-reinstall-tip = Заново настроить { $browser } и снова добавить расширение
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Другой браузер на основе Chromium
settings-browser-other-note = Добавьте расширение вручную. Это работает в большинстве из них.
settings-browser-get-file = Получить файл расширения
settings-browser-get-file-tip = Сохранить расширение и узнать, как его добавить
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Щелчок правой кнопкой по файлам
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Добавить снова
settings-browser-privacy = Расширение передаёт ссылки напрямую приложению на этом компьютере. Оно не открывает сетевых портов и больше никуда ничего не отправляет.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Добавьте расширение в { $browser }
ext-steps-title-other = Добавьте расширение в браузер
ext-steps-open = В { $browser } откройте { $page }.
ext-steps-open-other = Откройте страницу расширений в браузере. В большинстве браузеров это { $page }.
ext-steps-open-button = Открыть страницу
ext-steps-open-tip = Открыть { $page } в { $browser }
ext-steps-developer = Включите «Режим разработчика».
ext-steps-load = Нажмите «Загрузить распакованное расширение» и выберите эту папку:
ext-steps-show-folder = Показать папку
ext-steps-show-folder-tip = Открыть папку с расширением
ext-steps-done = Затем вернитесь сюда: когда расширение будет добавлено, у { $browser } появится «Подключено».
ext-steps-done-other = Затем нажмите кнопку расширения в браузере: когда оно свяжется с Rustium Downloader, там появится «Подключено».
ext-steps-github = Это же расширение есть в каждом выпуске на GitHub, вместе с контрольной суммой SHA-256.
ext-steps-github-button = Страница выпуска
ext-steps-github-tip = Открыть страницу выпуска на GitHub
# { $error } is the computer's own reason, in English.
ext-save-failed = Не удалось сохранить расширение: { $error }
ext-open-failed = Не удалось открыть { $browser }: { $error }

## Settings > Torrents

settings-torrents-line = Magnet-ссылки и файлы .torrent
# Card title.
settings-torrents-peers = Поиск пиров
# Switch.
settings-torrents-incoming = Разрешить входящие подключения пиров
settings-torrents-incoming-note = Помогает торрентам, у которых мало пиров. Компьютер может запросить разрешение на доступ к сети
# Note under the port.
settings-torrents-later = Применится при следующем запуске Rustium Downloader
settings-torrents-dht = DHT
settings-torrents-dht-note = Находит пиров без трекера. Применится при следующем запуске Rustium Downloader
# Card title.
settings-torrents-seeding = Отдача после завершения
settings-torrents-seeding-note = Rustium покидает рой, как только торрент скачан. Эти ограничения сохраняются уже сейчас и заработают, когда появится отдача после завершения.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Продолжать отдачу, пока не отдаст
settings-torrents-ratio-none = Остановить сразу
settings-torrents-ratio-half = Половину
settings-torrents-ratio-all = Весь объём
settings-torrents-ratio-twice = Вдвое больше
# Row title; the choices below are times.
settings-torrents-time = Или максимум
settings-torrents-time-none = Без ограничений
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } час
        [few] { $count } часа
        [many] { $count } часов
       *[other] { $count } часа
    }

## Settings > TV and phone

settings-sharing-line = Смотрите скачанное в любом браузере в той же сети Wi-Fi
# Card title.
settings-sharing-home = Доступ в домашней сети
settings-sharing-name = Имя на телевизорах и телефонах
settings-sharing-name-note = Оставьте пустым, чтобы использовать имя компьютера
settings-sharing-port-note = Если он занят, Rustium попробует следующие
settings-sharing-apply = Изменения вступят в силу, когда вы снова откроете доступ.
# Card title.
settings-sharing-privacy = Конфиденциальность в Wi-Fi
settings-sharing-privacy-note = Пока доступ открыт, любой в той же сети Wi-Fi может открыть выбранные вами файлы, и только их. Открывайте доступ дома или на работе и закрывайте его в общественных сетях Wi-Fi. Ничего не выходит за пределы вашей сети.

## Settings > Help and tour

settings-help-line = Короткие руководства по каждой части Rustium Downloader
settings-help-tour = Тур по приложению
settings-help-tour-note = По очереди показывает каждую часть главного окна
# Button.
settings-help-tour-button = Пройти тур
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = Минутная прогулка по главному окну  { $key }
# Button above a guide.
settings-help-back = Все руководства
settings-help-back-tip = Назад к списку руководств
# Settings > Help: a card for when something goes wrong.
settings-help-report = Что-то пошло не так?
settings-help-report-note = Скопируйте отчёт о том, что приложение делало в последнее время, и вставьте его в письмо или сообщение. В нём есть сайты и скорости, но никогда нет полных ссылок, имён файлов и папок.
# Button.
settings-help-report-button = Копировать отчёт
# The button's label for a moment after it is pressed.
settings-help-report-copied = Скопировано
# Tooltip of the button.
settings-help-report-tip = Помещает отчёт в буфер обмена. Сам по себе он никуда не отправляется.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = Добавить загрузку
help-add-line = Ссылки, вставка и перетаскивание файлов
help-add-step-1 = Скопируйте ссылку для загрузки где угодно, затем нажмите Ctrl+V в приложении. Загрузка начнётся сразу.
help-add-step-2 = Или нажмите плитку «+» (Ctrl+N), вставьте ссылку и нажмите «Скачать».
help-add-step-3 = Перетащите файлы .torrent в окно или откройте их через Ctrl+O.
help-add-step-4 = Готовые файлы попадают в папку «Загрузки». В разделе Настройки > Загрузки можно задать отдельную папку для каждого типа файлов.
help-pause-title = Пауза, продолжение и повтор
help-pause-line = Загрузки продолжаются с того места, где остановились
help-pause-step-1 = Приостановите загрузку её кнопкой паузы или нажмите Ctrl+P, наведя на неё указатель.
help-pause-step-2 = Кнопки «Приостановить все» (Ctrl+Shift+P) и «Продолжить все» (Ctrl+Shift+R) находятся в строке заголовка.
help-pause-step-3 = У загрузки с ошибкой есть кнопка повтора. Rustium можно закрыть в любой момент: незавершённые загрузки вернутся приостановленными.
help-networks-title = Все сети сразу
help-networks-line = Wi-Fi, Ethernet и телефон для одного файла
help-networks-step-1 = Подключите вторую сеть: Ethernet или телефон в режиме USB-модема.
help-networks-step-2 = Rustium найдёт её за несколько секунд и распределит каждую веб-загрузку по всем сетям.
help-networks-step-3 = Отключите сеть на боковой панели или выключите «Объединять сети» в разделе Настройки > Сети, чтобы использовать одну.
help-networks-step-4 = В строке состояния видны цвет и скорость каждой сети.
help-tv-title = Смотрите на телевизоре или телефоне
help-tv-line = Транслируйте скачанные видео, музыку и фото
help-tv-step-1 = Нажмите плитку с телевизором (Ctrl+T). В списке будет то, что можно транслировать.
help-tv-step-2 = Отметьте видео или песню либо до 20 фото и нажмите «Транслировать».
help-tv-step-3 = Отсканируйте QR-код телефоном или откройте адрес в браузере телевизора. Оба устройства должны быть в одной сети Wi-Fi.
help-tv-step-4 = Чтобы закрыть доступ, снова нажмите плитку с телевизором.
help-torrents-title = Торренты
help-torrents-line = Magnet-ссылки и файлы .torrent
help-torrents-step-1 = Вставьте Magnet-ссылку, как любую другую, или откройте файл .torrent.
help-torrents-step-2 = Щёлкните торрент правой кнопкой мыши, чтобы переподключиться к пирам, заново проверить данные или запустить его вне очереди.
help-torrents-step-3 = На панели сведений видны его пиры, файлы и трекеры.
help-limits-title = Ограничения скорости
help-limits-line = Оставьте запас для всего остального
help-limits-step-1 = Нажмите «Ограничения скорости» в строке состояния (Ctrl+L), чтобы ограничить все загрузки и отдачу.
help-limits-step-2 = Щёлкните загрузку правой кнопкой мыши, чтобы задать ей собственное ограничение или изменить число соединений.
help-dashboard-title = Обзор
help-dashboard-line = Сколько, как быстро и откуда
help-dashboard-step-1 = Откройте его в верхней части боковой панели (Ctrl+0).
help-dashboard-step-2 = Здесь видны общий прогресс, скорость за последние минуты и что вы скачали по дням или по часам.
help-extension-title = Расширение для браузера
help-extension-line = Щёлкните правой кнопкой любую ссылку в браузере
help-extension-step-1 = В разделе Настройки > Браузер нажмите «Подключить» рядом с вашим браузером.
help-extension-step-2 = Щёлкните правой кнопкой ссылку, картинку или видео и выберите «Скачать через Rustium Downloader».
help-extension-step-3 = Если браузер перестал работать, нажмите там «Переустановить».
help-video-title = Видео с сайтов
help-video-line = YouTube, Instagram, Facebook, TikTok и X
help-video-step-1 = Скопируйте ссылку на страницу и вставьте её в Rustium.
help-video-step-2 = Выберите качество или только звук. Вариант по умолчанию задаётся в разделе Настройки > Видеосайты.
help-video-step-3 = Для плейлиста отметьте нужные видео.
help-keys-title = Сочетания клавиш
help-keys-line = Все клавиши и где их найти
help-keys-step-1 = Наведите указатель на любую кнопку, чтобы увидеть её назначение и сочетание клавиш.
help-keys-step-2 = Нажмите Ctrl+/, чтобы открыть полный список, или найдите нужное в разделе Настройки > Сочетания клавиш.

## Settings > Updates

updates-line = Новые версии берутся из выпусков Rustium Downloader на GitHub
# Before the version number, such as "This version 0.1.0".
updates-this-version = Эта версия
updates-not-checked = Ещё не проверялось
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Последняя проверка: сегодня в { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Последняя проверка: { $date }
updates-checked-earlier = Последняя проверка была давно
# While it asks GitHub.
updates-checking = Проверка
updates-latest = У вас последняя версия
# { $version } is the new version, such as "0.2.0".
updates-newer = Вышла версия { $version }
# Button.
updates-get = Скачать
updates-get-tip = Открыть страницу выпуска
# Button.
updates-check-now = Проверить сейчас
updates-check-now-tip = Запросить у GitHub новейшую версию
# Switch.
updates-automatic = Проверять автоматически
updates-automatic-note = Раз в день при запуске Rustium Downloader. О вас ничего не отправляется
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = Вышла новая версия
# { $version } is the new version, such as "0.2.0".
updates-ready = Версия { $version } готова. Подробнее в разделе Настройки > Обновления.
# When a check fails.
updates-error-unreadable = GitHub прислал ответ, который Rustium не смог прочитать
updates-error-no-curl = На этом компьютере нет curl для проверки
updates-error-none-published = Выпусков пока нет
updates-error-unreachable = Rustium не удалось связаться с GitHub. Проверьте подключение и повторите попытку

## Settings > About

about-tagline = Бесплатный менеджер загрузок с открытым кодом для Mac и Windows, написанный на Rust
# Card title.
about-this-build = Эта сборка
about-version = Версия
# The day this copy was built.
about-built = Дата сборки
about-commit = Коммит
# When the build has no commit.
about-not-recorded = Не указан
about-licence = Лицензия
about-licence-note = Можно свободно использовать, изменять и распространять
about-open-source = Компоненты с открытым кодом
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } крейт, у каждого своя лицензия
        [few] { $count } крейта, у каждого своя лицензия
        [many] { $count } крейтов, у каждого своя лицензия
       *[other] { $count } крейта, у каждого своя лицензия
    }
# Buttons that open and close the list of open-source parts.
about-show = Показать
about-hide = Скрыть
about-notices-tip = Сведения о сторонних компонентах
# Card title.
about-find-us = Где нас найти
about-website = Сайт
about-source = Исходный код и отчёты об ошибках
# Label beside "Rustium Browser".
about-coming-soon = Скоро
about-browser-note = Следующее приложение в семействе. Следите за новостями на rustium.app.
about-support-title = Поддержать Rustium
about-support-note = Rustium Downloader бесплатен. Пожертвование помогает сохранить его таким
# Button.
about-support = Поддержать

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = Что дальше
about-coming-01 = Очереди и расписание: запуск ночью, остановка в заданное время, выключение по завершении
about-coming-02 = Сборщик ссылок, который собирает все ссылки на странице
about-coming-03 = Контрольные суммы, подтверждающие целостность готового файла
about-coming-04 = Маленькое окно поверх остальных, пока вы работаете
about-coming-05 = Правила для сайтов: заголовки, файлы cookie и прокси
about-coming-06 = Перенос списка из других менеджеров загрузок
about-coming-07 = Все сети сразу на Mac
about-coming-08 = Больше языков
about-coming-09 = Командная строка и локальный API для скриптов и помощников
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = Лучшее
prefs-quality-audio-only = Только звук

## The speed test page.

speed-title = Тест скорости
speed-subtitle = Насколько быстры ваши сети на самом деле
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Пинг
speed-stage-download = Загрузка
speed-stage-upload = Отдача
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = Самая быстрая: { $name }
speed-choose-then-start = Выберите режим и начните
speed-press-start = Нажмите «Начать», чтобы измерить
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed } для загрузок
speed-caption-uploads = { $speed } для отдачи
speed-caption-idle = Пинг, загрузка и отдача для каждой сети
# Buttons and their tooltips.
speed-stop = Остановить
speed-stop-tip = Остановить тест
speed-start = Начать
speed-test-again = Повторить тест
speed-start-tip = Начать тест скорости
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = Тест через мобильный интернет израсходует до { $mb } МБ трафика.
# The two ways to test, each a title with a line under it.
speed-mode-every = Все сети
speed-mode-every-sub = По очереди, затем все вместе
speed-mode-one = Одна сеть
speed-mode-one-sub = Выберите какую
# Title of the card for all networks at once.
speed-all-together = Все вместе
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = к самой быстрой сети
speed-failed = Не удалось связаться с сервером теста скорости в этой сети
# Labels over each figure in a network's card.
speed-result-download = Загрузка
speed-result-upload = Отдача
speed-result-ping = Пинг
speed-result-for-downloads = Для загрузок
# In place of a figure that is not there yet.
speed-measuring = Измерение
speed-not-measured = Не измерено
speed-waiting = Ожидание
# Button that makes the share picture, and its tooltip.
speed-share = Поделиться результатом
speed-share-tip = Создать картинку для соцсетей: она сохранится и скопируется для вставки
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = Сохранено в папке { $folder } и скопировано
speed-show-in-folder = Показать в папке
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Измеряется на серверах теста скорости Cloudflare. Запущенные сейчас загрузки делят сети с тестом.
speed-footnote = Измеряется на серверах теста скорости Cloudflare. Результат зависит от компьютера, его сетей и времени суток.

## The speed test's share picture: notifications once it is made.

picture-ready = Картинка со скоростью готова
picture-copied = Она также скопирована: вставьте её в пост или чат.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = Не удалось скопировать ({ $error }). Откройте её из папки, чтобы опубликовать.
picture-failed = Не удалось создать картинку

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Буфер обмена занят другой программой
clip-not-cleared = Не удалось очистить буфер обмена
clip-no-memory = Недостаточно памяти для картинки
clip-not-taken = Буфер обмена не принял картинку

## The speed limits dialog.

limits-title = Ограничения скорости
# In place of a file name when the limits are for everything.
limits-all-downloads = Все загрузки вместе
limits-download = Загрузка
limits-upload = Отдача
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = КБ/с
limits-unit-mb = МБ/с
limits-unit-kb-tip = Килобайты в секунду
limits-unit-mb-tip = Мегабайты в секунду
# { $note } is one of the three limits-note messages below.
limits-help = Значение 0 снимает ограничение. Используйте стрелки, клавиши вверх и вниз или колёсико мыши. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = Торренту не нужно выбирать число соединений: он берёт части у всех найденных пиров, до 128 одновременно. Его ограничения не могут быть ниже { $least }.
limits-note-web = Все соединения этой загрузки вместе не превышают это ограничение.
limits-note-all = Веб-загрузки и торренты вместе не превышают одно общее ограничение загрузки. Ограничение отдачи действует для торрентов: во время загрузки они отдают то, что уже получили.
limits-connections = Соединения
# Button: the app picks the number of connections.
limits-connections-auto = Авто
limits-connections-auto-tip = Пусть Rustium выберет сам
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] { $count } соединение для этой загрузки
        [few] { $count } соединения для этой загрузки
        [many] { $count } соединений для этой загрузки
       *[other] { $count } соединения для этой загрузки
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] Сколько частей файла загружается одновременно. В режиме «Авто» по { $count } в каждой сети.
        [few] Сколько частей файла загружается одновременно. В режиме «Авто» по { $count } в каждой сети.
        [many] Сколько частей файла загружается одновременно. В режиме «Авто» по { $count } в каждой сети.
       *[other] Сколько частей файла загружается одновременно. В режиме «Авто» по { $count } в каждой сети.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = Без ограничений
limits-no-limit-tip = Сбрасывает оба ограничения. Затем нажмите «Применить»
# Buttons; each is also its own tooltip.
limits-cancel = Отмена
limits-apply = Применить

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium на телевизоре
tv-open-address = Откройте этот адрес в браузере на телевизоре, телефоне или ноутбуке. Они должны быть в той же сети Wi-Fi, что и этот компьютер.
tv-files-shared =
    { $count ->
        [one] Открыт доступ к { $count } файлу.
        [few] Открыт доступ к { $count } файлам.
        [many] Открыт доступ к { $count } файлам.
       *[other] Открыт доступ к { $count } файла.
    }
tv-stop-sharing = Закрыть доступ
tv-stop-sharing-tip = Закрыть доступ в вашей сети Wi-Fi
tv-choose-files = Выбрать файлы
tv-choose-files-tip = Выбрать, что показать
# Button; also its own tooltip.
tv-done = Готово

## Watch on your TV or phone: the address of one shared file.

home-title = Смотрите на телевизоре или телефоне
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Отсканируйте код телефоном или откройте этот адрес в любом браузере в той же сети Wi-Fi, чтобы посмотреть { $title } в виде слайд-шоу.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = Отсканируйте код телефоном или откройте этот адрес в любом браузере в той же сети Wi-Fi, чтобы воспроизвести «{ $title }».
# { $title } is what plays, such as "4 files".
home-scan-in-order = Отсканируйте код телефоном или откройте этот адрес в любом браузере в той же сети Wi-Fi, чтобы воспроизвести { $title } в выбранном порядке.
home-tvs = Телевизоры в вашей сети
home-play-on-tv = На телевизор
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = Воспроизвести на устройстве { $name }
home-play-started = Воспроизведение на телевизоре скоро начнётся.
home-play-failed = Телевизор не принял файл

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Пока ничего не выбрано
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] Выбран { $count } файл, воспроизведение по порядку
        [few] Выбрано { $count } файла, воспроизведение по порядку
        [many] Выбрано { $count } файлов, воспроизведение по порядку
       *[other] Выбрано { $count } файла, воспроизведение по порядку
    }
stream-selected-video = Выбрано 1 видео
stream-selected-song = Выбрана 1 песня
stream-selected-file = Выбран 1 файл
stream-selected-photos =
    { $count ->
        [one] Выбрано { $count } фото
        [few] Выбрано { $count } фото
        [many] Выбрано { $count } фото
       *[other] Выбрано { $count } фото
    }
# The Stream button, with what it will stream.
stream-start = Транслировать
stream-start-video = Транслировать видео
stream-start-song = Транслировать песню
stream-start-file = Транслировать файл
stream-start-photos =
    { $count ->
        [one] Транслировать { $count } фото
        [few] Транслировать { $count } фото
        [many] Транслировать { $count } фото
       *[other] Транслировать { $count } фото
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] Транслировать { $count } файл
        [few] Транслировать { $count } файла
        [many] Транслировать { $count } файлов
       *[other] Транслировать { $count } файла
    }
stream-start-tip = Начать трансляцию
stream-cancel = Отмена
stream-cancel-tip = Выйти из режима трансляции
# Notification titles.
stream-share-failed = Не удалось открыть доступ
# { $name } is a file name.
stream-share-file-failed = Не удалось открыть доступ к «{ $name }»
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } фото
        [few] { $count } фото
        [many] { $count } фото
       *[other] { $count } фото
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } файл
        [few] { $count } файла
        [many] { $count } файлов
       *[other] { $count } файла
    }

## The Add dialog's video part.

video-look-for = Найти видео на этой странице
video-look-for-tip = Спросить yt-dlp, есть ли на странице видео, которое можно скачать
video-looking = Поиск видео
video-try-again = Повторить
video-try-again-tip = Снова проверить ссылку
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } видео
        [few] { $count } видео
        [many] { $count } видео
       *[other] { $count } видео
    }
video-live = Прямые эфиры пока нельзя скачать.
video-needs-sign-in = Для этого видео { $site } требует вход. Выберите ниже, в разделе Вход, браузер, в котором вы им пользуетесь, и повторите.
video-setup-needed = Для загрузки видео нужны несколько бесплатных вспомогательных программ (yt-dlp и его инструменты), загружаются один раз: { $size }. Каждый файл проверяется перед использованием.
video-setup-get = Получить видеоинструменты
video-setup-tip = Скачать сейчас и сверить каждый файл с опубликованной контрольной суммой
video-setup-running = Получение видеоинструментов
video-setup-progress = { $done } из { $total }
video-setup-starting = Запуск
video-setup-failed = Не удалось установить видеоинструменты: { $reason }
video-setup-first = Сначала получите видеоинструменты, затем добавьте видео.
video-setup-first-title = Сначала один шаг
# Labels in front of each row of choices.
video-quality = Качество
video-sound-only = Только звук
video-subtitles = Субтитры
video-sign-in = Вход
# The first quality button; the others are "1080p" and the like.
video-quality-best = Лучшее
video-quality-best-tip = Лучшие изображение и звук из доступных
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] До { $count } строки по вертикали
        [few] До { $count } строк по вертикали
        [many] До { $count } строк по вертикали
       *[other] До { $count } строки по вертикали
    }
video-quality-unreachable-tip = У этого видео нет такого качества
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = Нужен ffmpeg, но его нет; звук останется в формате сайта
video-mp3-tip = Только звук, файл mp3
video-m4a-tip = Только звук, файл m4a (без потери качества)
# Subtitle choice: none.
video-subtitles-off = Выкл.
video-subtitles-off-tip = Без субтитров
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Созданы распознаванием речи на сайте
video-subtitles-file-tip = Встроить в видеофайл
# The subtitle choice for a playlist.
video-subtitles-english = Английские, если есть
# Sign-in choice: no browser.
video-sign-in-off = Выкл.
video-sign-in-tip = Для видео, которые требуют входа. Используется вход из выбранного браузера, данные читаются только на этом компьютере. Выключено, пока вы не выберете браузер.
# The playlist checklist.
video-select-all = Выбрать все
video-select-all-tip = Отметить все видео в списке или снять отметки
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] Выбрано { $count } из { $total }
        [few] Выбрано { $count } из { $total }
        [many] Выбрано { $count } из { $total }
       *[other] Выбрано { $count } из { $total }
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (нельзя скачать)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = Одна сеть
video-one-network-tip = Видеосайты подписывают каждую ссылку для одного интернет-адреса, поэтому видео скачивается через одну сеть, а не через все.
video-no-ffmpeg = Нет ffmpeg: только однофайловые форматы
video-ytdlp-checking = Проверка новой версии yt-dlp
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp обновлён до { $version }
video-ytdlp-up-to-date = yt-dlp { $version }, последняя версия
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = Не удалось обновить: { $error }
video-check-update = Проверить обновление
video-update-tip = Проверить новую версию yt-dlp сейчас. Сайты часто меняются, поэтому проверка идёт и раз в день.
# Notifications: each title, then its text.
video-still-looking-title = Поиск продолжается
video-still-looking = Подождите немного, идёт поиск видео.
video-cannot-download-title = Это видео нельзя скачать
video-nothing-chosen-title = Ничего не выбрано
video-nothing-chosen = Отметьте хотя бы одно видео.
video-add-failed-title = Не удалось добавить видео
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } ссылка на видео пропущена
        [few] { $count } ссылки на видео пропущены
        [many] { $count } ссылок на видео пропущено
       *[other] { $count } ссылки на видео пропущено
    }
video-links-left-out = Ссылки на видео открываются по одной, чтобы для каждой можно было выбрать качество.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Браузеры
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = Расширение для браузера передаёт загрузки и видео в Rustium Downloader. Если у браузера написано «Нужно исправить», нажмите «Исправить».
integrations-no-browser = Поддерживаемый браузер не найден. Rustium работает с Chrome, Edge, Brave, Opera, Vivaldi и Firefox.
integrations-get-extension = Установить расширение
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = Открыть страницу расширения для { $browser }
integrations-repair = Исправить
integrations-repair-tip = Заново настроить { $browser } и проверить подключение
integrations-repaired-title = Исправлено
integrations-repaired = { $browser } может связаться с Rustium Downloader.
integrations-not-connected = { $browser } по-прежнему не подключён
# The error when the app can't find its own setup.
integrations-cant-find-itself = Rustium Downloader не может найти свои файлы
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Быстрое действие Finder
integrations-shell-explorer = Пункт в контекстном меню Проводника
integrations-shell-finder-repair-tip = Снова добавить быстрое действие Finder
integrations-shell-explorer-repair-tip = Снова добавить пункт в контекстное меню Проводника
integrations-shell-ready = Готово
integrations-shell-not-added = Не добавлено
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Щёлкните видео или песню правой кнопкой мыши и выберите «{ $label }».
integrations-shell-added-title = Добавлено
integrations-shell-added = Щёлкните видео или песню правой кнопкой мыши, чтобы начать трансляцию.
# { $error } is the reason, from the system.
integrations-shell-failed = Не удалось добавить пункты меню ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Нечего транслировать
integrations-file-gone = Этого файла больше нет.
integrations-share-failed = Не удалось открыть доступ
# { $name } is a file name.
integrations-share-file-failed = Не удалось открыть доступ к «{ $name }»

## Updates: the button in the status bar.

update-restart = Перезапустить для обновления
# { $version } is a version such as "0.5.0".
update-ready-tip = Версия { $version } готова: перезапустите, чтобы установить
update-available = Вышла версия { $version }
update-available-tip = Открыть страницу выпуска

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Поделитесь скоростью
# The two shapes of the picture, as on social apps.
picture-story = История
picture-square = Квадрат
# Shown in place of the picture while it is drawn.
picture-making = Создание картинки
picture-note = Сохраняется в папке «Изображения» и копируется, чтобы вставить в пост.
# Button.
picture-save = Сохранить и скопировать
# Button.
picture-cancel = Отмена
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Телефон (мобильный интернет)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Тест скорости
# Above the big figure when every network was measured together.
card-all-networks = Все сети вместе
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = Ethernet
card-net-phone = Мобильный интернет
card-net-other = Сеть
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = Все вместе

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
ask-placeholder = Введите команду на английском, например { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = Нажмите, чтобы говорить  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Слушаю
# Shown beside the orb while spoken words are turned into text.
ask-thinking = Распознавание

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Приостановить все
ask-cmd-resume-all = Продолжить все
ask-cmd-pause = Приостановить { $name }
ask-cmd-resume = Продолжить { $name }
ask-cmd-cancel = Отменить { $name }
ask-cmd-finish-one = Когда завершится { $name }
ask-cmd-finish-all = Когда всё завершится
ask-cmd-left = Что осталось
ask-cmd-download-copied = Скачать скопированное
ask-cmd-stream = Транслировать { $name } на телевизор
ask-cmd-pick-stream = Выбрать, что смотреть на телевизоре или телефоне
ask-cmd-show-in-folder = Показать { $name } в папке
ask-cmd-open-folder = Открыть папку загрузок
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Ограничить скорость до { $speed }
ask-cmd-no-limit = Снять ограничение скорости
ask-cmd-only-wifi = Использовать только Wi-Fi
ask-cmd-every-network = Использовать все сети
ask-cmd-help = Что можно сказать
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = эта загрузка
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = Нет подходящей команды
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = Нет подходящей команды. Попробуйте «{ $first }» или «{ $second }»

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = В списке нет загрузки «{ $words }»
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Назовите и скорость, например «{ $example }»
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Назовите, что отменить, например «{ $example }»
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = Непонятно, что сделать. Попробуйте «{ $first }» или «{ $second }»

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = Этой загрузки больше нет в списке
ask-nothing-downloading = Ничего не скачивается
ask-paused-count =
    { $count ->
        [one] Приостановлена { $count } загрузка
        [few] Приостановлены { $count } загрузки
        [many] Приостановлено { $count } загрузок
       *[other] Приостановлено { $count } загрузки
    }
ask-nothing-paused = Нет приостановленных загрузок
ask-resumed-count =
    { $count ->
        [one] Продолжена { $count } загрузка
        [few] Продолжены { $count } загрузки
        [many] Продолжено { $count } загрузок
       *[other] Продолжено { $count } загрузки
    }
ask-already-done = Уже завершено: { $name }
ask-already-paused = Уже приостановлено: { $name }
ask-already-downloading = Уже скачивается: { $name }
ask-paused-one = Приостановлено: { $name }
ask-resumed-one = Продолжено: { $name }
# Cancel was asked for a download that has finished.
ask-cancel-done = Уже завершено: { $name }. Убрать загрузку можно через её меню
ask-cancelled = Отменено: { $name }
ask-finish-done = Завершено: { $name }
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name }: завершится примерно через { $time }
# { $size } is a size such as "600 MB".
ask-finish-paused-left = На паузе: { $name }, осталось { $size }
ask-finish-paused = На паузе: { $name }
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = Остановлено: { $name } ({ $reason })
ask-finish-queued = В очереди: { $name }
ask-finish-starting = Запускается: { $name }, время пока неизвестно
# { $time } is a time from "About a time" below.
ask-all-finish-in = Всё завершится примерно через { $time }
ask-all-no-time =
    { $count ->
        [one] Идёт { $count } загрузка, время пока неизвестно
        [few] Идут { $count } загрузки, время пока неизвестно
        [many] Идёт { $count } загрузок, время пока неизвестно
       *[other] Идёт { $count } загрузки, время пока неизвестно
    }
ask-nothing-left = Ничего не осталось. Всё готово
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] Осталась { $count } загрузка
        [few] Осталось { $count } загрузки
        [many] Осталось { $count } загрузок
       *[other] Осталось { $count } загрузки
    }
ask-left-size =
    { $count ->
        [one] Осталась { $count } загрузка, ещё { $size }
        [few] Осталось { $count } загрузки, ещё { $size }
        [many] Осталось { $count } загрузок, ещё { $size }
       *[other] Осталось { $count } загрузки, ещё { $size }
    }
ask-left-time =
    { $count ->
        [one] Осталась { $count } загрузка, ещё примерно { $time }
        [few] Осталось { $count } загрузки, ещё примерно { $time }
        [many] Осталось { $count } загрузок, ещё примерно { $time }
       *[other] Осталось { $count } загрузки, ещё примерно { $time }
    }
ask-left-size-time =
    { $count ->
        [one] Осталась { $count } загрузка, ещё { $size }, примерно на { $time }
        [few] Осталось { $count } загрузки, ещё { $size }, примерно на { $time }
        [many] Осталось { $count } загрузок, ещё { $size }, примерно на { $time }
       *[other] Осталось { $count } загрузки, ещё { $size }, примерно на { $time }
    }
ask-no-link = В буфере обмена нет ссылки для загрузки
ask-bad-link = Эту ссылку нельзя скачать
ask-started-count =
    { $count ->
        [one] Запущена { $count } загрузка
        [few] Запущены { $count } загрузки
        [many] Запущено { $count } загрузок
       *[other] Запущено { $count } загрузки
    }
ask-still-downloading = Ещё скачивается: { $name }
ask-cant-play = Нельзя воспроизвести на телевизоре: { $name }
ask-streaming = Трансляция: { $name }
ask-nothing-to-watch = Пока нет готовых файлов для просмотра
ask-pick-watch = Выберите, что смотреть
# The download's file was shown in its folder.
ask-showing = Показано в папке: { $name }
ask-opened-folder = Папка загрузок открыта
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Ограничение скорости: { $speed }
ask-limit-off = Ограничение скорости снято
ask-no-wifi = На этом компьютере нет сети Wi-Fi
ask-only-wifi-done = Используется только Wi-Fi
# Every network was turned on, and the computer has only one.
ask-one-network = Используется ваша единственная сеть
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
        [one] Используются все { $count } сеть
        [few] Используются все { $count } сети
        [many] Используются все { $count } сетей
       *[other] Используются все { $count } сети
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = Попробуйте «{ $first }», «{ $second }» или «{ $third }»

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = минуту
ask-about-minutes =
    { $count ->
        [one] { $count } минуту
        [few] { $count } минуты
        [many] { $count } минут
       *[other] { $count } минуты
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = Не удалось расслышать. Нажмите на шар и говорите
# Words were heard but no command in them.
ask-heard-no-command = Команда не распознана
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = Нажмите { $key }, чтобы отменить { $name }
ask-mic-off = Доступ Rustium к микрофону выключен в настройках системы
ask-no-mic = Микрофон не найден
# { $error } is the reason, from the system, in English.
ask-hear-failed = Не удалось распознать речь: { $error }
ask-voice-busy = Голосовая модель занята
ask-voice-load-failed = Не удалось загрузить голосовую модель

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Говорите с Rustium
ask-offer-text = Голос обрабатывается на этом компьютере. Rustium один раз скачает небольшую английскую модель речи ({ $size }, Moonshine Tiny, лицензия MIT) из проекта sherpa-onnx на GitHub, проверит её и сохранит в своей папке. Сказанное вами никогда не сохраняется и никуда не отправляется.
# Button. Two spaces before the size.
ask-offer-turn-on = Включить голос  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Повторить  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Скачать голосовую модель один раз
# Button that closes the card.
ask-offer-not-now = Не сейчас
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Вводите команды и дальше  { $key } закрывает панель
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Включить голос  { $size }, работает на этом компьютере
# Tooltip on that link.
ask-voice-on-tip = Произносите команды без интернета
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Нажмите на шар или { $keys }, чтобы говорить
ask-voice-stop = Когда закончите, нажмите на шар ещё раз
# Link at the foot of the bar.
ask-voice-off = Выключить голос
# Tooltip on that link.
ask-voice-off-tip = Удалить голосовую модель
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Загрузка голосовой модели  { $percent }%
ask-voice-checking = Проверка голосовой модели
# Beside the orb once the voice model is in place.
ask-voice-ready = Голос готов. Нажмите на шар и говорите
# After Turn voice off.
ask-voice-removed = Голос выключен. Модель удалена

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } выбрать
# { $key } is the Enter key's name.
ask-keys-run = { $key } выполнить
# { $key } is the Esc key's name.
ask-keys-close = { $key } закрыть
ask-keys-cancel = { $key } отменить

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = Нет папки данных
ask-model-folder-failed = Не удалось создать папку для голоса: { $error }
ask-model-start-failed = Не удалось начать загрузку: { $error }
ask-model-unreachable = Не удалось связаться с GitHub: { $error }
ask-model-save-failed = Не удалось сохранить голосовую модель: { $error }
ask-model-stopped = Загрузка остановилась: { $error }
ask-model-too-big = Файл оказался больше, чем должна быть голосовая модель
ask-model-bad-fingerprint = Файл не совпал с отпечатком голосовой модели и был удалён
ask-model-unpack-failed = Не удалось распаковать голосовую модель: { $error }
ask-model-open-failed = Не удалось открыть голосовую модель: { $error }
ask-model-read-failed = Не удалось прочитать голосовую модель: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = Неверный размер файла { $file } в голосовой модели
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = Файл { $file } в голосовой модели не совпал с отпечатком
ask-model-missing-file = В голосовой модели не хватает файла
ask-model-place-failed = Не удалось установить голосовую модель: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = Подключено
handoff-state-add = Установите расширение
handoff-state-repair = Нужно исправить
handoff-detail-cant-reach = { $browser } не может связаться с Rustium Downloader: { $why }.
handoff-detail-version = Расширение { $version }, последняя связь: { $ago }.
handoff-detail-heard = Последняя связь: { $ago }.
handoff-detail-still-added = Последняя связь: { $ago }. Расширение всё ещё установлено в { $browser }?
handoff-detail-ready = Rustium Downloader готов к работе с { $browser }. Чтобы закончить, установите расширение.
handoff-ago-now = только что
handoff-ago-minutes =
    { $count ->
        [one] { $count } минуту назад
        [few] { $count } минуты назад
        [many] { $count } минут назад
       *[other] { $count } минуты назад
    }
handoff-ago-hours =
    { $count ->
        [one] { $count } час назад
        [few] { $count } часа назад
        [many] { $count } часов назад
       *[other] { $count } часа назад
    }
handoff-ago-days =
    { $count ->
        [one] { $count } день назад
        [few] { $count } дня назад
        [many] { $count } дней назад
       *[other] { $count } дня назад
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Ваш телефон
phone-menu-line = Отправляйте ссылки с телефона на этот компьютер и следите за их загрузкой.
phone-none = Пока ни один телефон не подключён.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Подключить телефон
phone-pair-another = Подключить ещё один телефон
phone-pair-tip = Показать код для сканирования телефоном
phone-remove = Убрать
phone-remove-tip = Убрать этот телефон. Чтобы снова отправлять ссылки, подключите его заново.
phone-where = На телефоне: Rustium Downloader, Настройки, Ваш компьютер.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Последнее использование: только что
phone-used-minutes =
    { $count ->
        [one] Последнее использование: { $count } минуту назад
        [few] Последнее использование: { $count } минуты назад
        [many] Последнее использование: { $count } минут назад
       *[other] Последнее использование: { $count } минуты назад
    }
phone-used-hours =
    { $count ->
        [one] Последнее использование: { $count } час назад
        [few] Последнее использование: { $count } часа назад
        [many] Последнее использование: { $count } часов назад
       *[other] Последнее использование: { $count } часа назад
    }
phone-used-days =
    { $count ->
        [one] Последнее использование: { $count } день назад
        [few] Последнее использование: { $count } дня назад
        [many] Последнее использование: { $count } дней назад
       *[other] Последнее использование: { $count } дня назад
    }
# The pairing screen.
phone-pair-title = Подключите телефон
phone-pair-scan = Откройте Rustium Downloader на телефоне, затем «Настройки» и «Ваш компьютер», и отсканируйте этот код. Камера телефона тоже подойдёт.
phone-pair-once = Код можно использовать один раз в течение 10 минут. Телефон и этот компьютер должны быть в одной сети Wi-Fi.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Запомнить этот телефон
phone-remember-line = Иначе этот компьютер забудет телефон, когда Rustium Downloader закроется.
# Under a phone paired without that tick.
phone-session = Забудется, когда Rustium Downloader закроется
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = Для домашней сети, которой вы доверяете: соединение в вашей сети Wi-Fi не шифруется.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = Телефон { $phone } подключён
phone-paired-line = Ссылки, отправленные с него, начнут скачиваться здесь.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = С телефона { $phone }
phone-no-network = Этот компьютер не подключён к домашней сети. Подключите его к той же сети Wi-Fi, что и телефон.
# { $error } is the computer's own reason, in English.
phone-link-failed = Не удалось запустить подключение для телефонов: { $error }
phone-no-data-folder = Rustium Downloader не может найти свою папку с данными.
