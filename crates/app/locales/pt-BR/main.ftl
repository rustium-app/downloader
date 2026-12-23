# Rustium Downloader: every word the PC app shows, in Brazilian Portuguese (pt-BR). Each language has its own copy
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
time-seconds = { $s } s
time-minutes = { $m } min
time-minutes-seconds = { $m } min { $s } s
time-hours = { $h } h
time-hours-minutes = { $h } h { $m } min
# "12.4 MB of 340 MB"
format-progress = { $done } de { $total }
# A share out of 100: { $value } is the number. Write "62 %" if that is the custom.
format-percent = { $value }%

## Days and months, short, for charts and dates.

weekday-sun = Dom
weekday-mon = Seg
weekday-tue = Ter
weekday-wed = Qua
weekday-thu = Qui
weekday-fri = Sex
weekday-sat = Sáb
month-1 = jan
month-2 = fev
month-3 = mar
month-4 = abr
month-5 = mai
month-6 = jun
month-7 = jul
month-8 = ago
month-9 = set
month-10 = out
month-11 = nov
month-12 = dez
# A short date: "18 Dec".
date-day-month = { $day } de { $month }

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
key-left = Esquerda
key-right = Direita
key-space = Espaço

## The language picker (Settings > General).

# { $name } is the computer's language in its own name, such as "Deutsch".
settings-language-system = Idioma do computador ({ $name })

## The bar along the bottom of the main window.

# Button that opens the speed limits.
status-speed-limits = Limites de velocidade
status-speed-limits-tip = Limitar a velocidade de todos os downloads e uploads
# The same button while a limit is set. { $down } and { $up } are speeds such as "2 MB/s".
status-limit-down = Limite ↓ { $down }
status-limit-up = Limite ↑ { $up }
status-limit-both = Limite ↓ { $down }  ↑ { $up }
status-no-network = Nenhuma conexão com a internet

## Keyboard shortcuts: what each one does, as the shortcuts sheet, Settings > Shortcuts and
## button tooltips name it. The key itself is added by the app.

shortcut-add-link = Adicionar link
shortcut-paste-link = Colar link
shortcut-open-torrent = Abrir arquivo .torrent
shortcut-pause-all = Pausar tudo
shortcut-resume-all = Retomar tudo
shortcut-speed-limits = Limites de velocidade
shortcut-stream-mode = Assistir na TV ou no celular
# Opens the command bar where you type or say what you want.
shortcut-ask = É só perguntar
# Pauses or resumes the download under the pointer or the one picked.
shortcut-toggle = Pausar ou retomar
shortcut-open = Abrir
shortcut-reveal = Mostrar na pasta
shortcut-remove = Remover da lista
shortcut-stream = Transmitir para TV ou celular
# Tabs of the details panel.
shortcut-tab-overview = Detalhes: Visão geral
shortcut-tab-flow = Detalhes: Fluxo
shortcut-tab-files = Detalhes: Arquivos
shortcut-tab-trackers = Detalhes: Trackers
shortcut-dashboard = Painel
shortcut-speed-test = Teste de velocidade
shortcut-all = Todos os downloads
shortcut-active = Baixando
shortcut-completed = Concluídos
shortcut-videos = Vídeos
shortcut-music = Música
shortcut-documents = Documentos
shortcut-archives = Compactados
shortcut-programs = Programas
shortcut-images = Imagens
shortcut-search = Pesquisar
# The time range of the dashboard's charts.
shortcut-range-24h = Painel: últimas 24 horas
shortcut-range-7d = Painel: últimos 7 dias
# Switch the first, second... network in the sidebar on or off.
shortcut-network-1 = Ativar ou desativar a rede 1
shortcut-network-2 = Ativar ou desativar a rede 2
shortcut-network-3 = Ativar ou desativar a rede 3
shortcut-network-4 = Ativar ou desativar a rede 4
shortcut-network-5 = Ativar ou desativar a rede 5
# The Esc key.
shortcut-back = Fechar detalhes, sair do modo de transmissão ou do tour
# Switches between the light and the dark look.
shortcut-theme = Claro ou escuro
shortcut-settings = Configurações
shortcut-shortcuts = Atalhos de teclado
shortcut-tour = Fazer o tour
shortcut-close-settings = Fechar Configurações
shortcut-mac-hide = Ocultar o Rustium Downloader (Mac)
shortcut-mac-quit = Encerrar o Rustium Downloader (Mac)
shortcut-win-minimise = Minimizar a janela
shortcut-win-maximise = Maximizar a janela
shortcut-win-close = Fechar a janela
shortcut-confirm = Confirmar uma caixa de diálogo
shortcut-cancel = Cancelar uma caixa de diálogo
shortcut-tour-next = Tour: próximo
shortcut-tour-back = Tour: voltar
shortcut-start-stream = Modo de transmissão: começar a transmitir

## Headings of the groups in the shortcuts sheet.

shortcut-group-downloads = Downloads
# Shortcuts that act on one download.
shortcut-group-selected = O download sob o ponteiro ou o que você escolheu
shortcut-group-view = Navegação
shortcut-group-window = Janela e app
shortcut-group-dialogs = Caixas de diálogo, tour e modo de transmissão

## The shortcuts sheet (Ctrl+/) and Settings > Shortcuts.

# Title of the sheet.
sheet-title = Atalhos de teclado
# Placeholder in the sheet's search field.
sheet-search-placeholder = Pesquisar atalhos
# Shown when the search finds nothing.
sheet-no-match = Nenhum atalho encontrado
# Line under the Settings > Shortcuts heading on Windows and Linux.
sheet-page-note = Todas as teclas em um só lugar. Passe o mouse sobre um botão para ver a dele
# The same line on a Mac.
sheet-page-note-mac = Todas as teclas em um só lugar. ⌘ é a tecla Command
# Button that opens the sheet over the main window.
sheet-page-open = Abrir a lista
# Tooltip of that button. { $key } is its shortcut, such as "Ctrl+/".
sheet-page-open-tip = Mostra esta lista sobre a janela principal  { $key }

## The app menu on a Mac, next to the Apple menu.

menu-check-updates = Verificar Atualizações…
menu-hide-app = Ocultar Rustium Downloader
menu-hide-others = Ocultar Outros
menu-show-all = Mostrar Tudo
menu-quit = Encerrar Rustium Downloader

## The main window: fields and notifications.

# Placeholder in the search field of the title bar.
app-search-placeholder = Pesquisar downloads
# Placeholder in the link field of the Add dialog.
app-link-placeholder = Cole um link da web ou link Magnet
# Notification title; the reason comes below it.
app-link-failed-title = Não é possível baixar esse link
# Notification when the last network that is on is switched off.
app-only-network-title = Esta é sua única rede
app-only-network = O Rustium Downloader precisa de pelo menos uma rede para baixar.
# Notification when Paste finds no link. Write the Ctrl key's name as in key-ctrl;
# a Mac shows ⌘ in its place.
app-no-link-title = Nenhum link na área de transferência
app-no-link = Copie um link de download e pressione Ctrl+V aqui.
# Notification when the stream shortcut is used on a download that cannot be streamed.
app-cannot-stream-title = Nada para transmitir aqui
app-cannot-stream = Só vídeos, músicas e fotos já baixados podem ser transmitidos.

## Sidebar rows and the list's title for each view.

filter-all = Todos os downloads
filter-active = Baixando
filter-completed = Concluídos

## Kinds of file, in the sidebar, charts and Settings > Downloads.

kind-videos = Vídeos
kind-music = Música
kind-documents = Documentos
kind-archives = Compactados
kind-programs = Programas
kind-images = Imagens
kind-other = Outros

## Title bar tooltips.

# Tooltip of the button that switches to the light look (shown in the dark look).
toolbar-light-appearance = Aparência clara
# Tooltip of the same button in the light look.
toolbar-dark-appearance = Aparência escura
# Tooltips of the TV button: while choosing, while sharing, and otherwise.
toolbar-tv-stop-choosing = Parar de escolher o que transmitir
toolbar-tv-sharing = Transmitindo no seu Wi-Fi. Clique para ver o endereço
toolbar-tv-choose = Escolher o que assistir na TV ou no celular
toolbar-stream = Transmitir

## Sidebar.

# Group headings.
sidebar-library = Biblioteca
sidebar-kinds = Tipos
sidebar-networks = Redes
sidebar-dashboard = Painel
sidebar-speed-test = Teste de velocidade
# Tooltip of a network's row. { $name } is the network, such as "Wi-Fi" or "Ethernet 2".
sidebar-network-tip = Usar { $name } para downloads

## The download list.

# Title of the list in stream mode.
list-stream-title = Escolha o que transmitir
# Line under the title in stream mode.
list-stream-order-hint = Clique no que reproduzir na TV ou no celular, na ordem em que quer assistir. Clique de novo para tirar.
# Line under the title before anything was added.
list-ready = Pronto quando você quiser
# Line under the title when nothing is downloading. { $count } is how many downloads the list shows.
list-items =
    { $count ->
        [one] { $count } item
       *[other] { $count } itens
    }
# Line under the title while downloading. { $count } is how many, { $speed } their speed
# together, such as "4.2 MB/s".
list-downloading =
    { $count ->
        [one] { $count } baixando a { $speed }
       *[other] { $count } baixando a { $speed }
    }
# Empty list, before any download. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘
# in its place.
list-empty-title = Nenhum download ainda
list-empty = Copie um link em qualquer lugar e pressione Ctrl+V, ou adicione um manualmente.
# Empty list in a view or search that matches nothing.
list-empty-filtered-title = Nada aqui
list-empty-filtered = Os downloads desta visualização aparecem aqui.
# Empty list in stream mode.
list-empty-stream-title = Nada para transmitir aqui
list-empty-stream = Vídeos, músicas e fotos já baixados podem ser transmitidos. Eles aparecem aqui.
# Buttons under the empty list (each button's tooltip says the same).
list-paste-link = Colar link
list-add-link = Adicionar link
list-open-torrent = Abrir .torrent
# Tooltip of the Open .torrent button.
list-open-torrent-tip = Abrir arquivo .torrent

## One download in the list.

# Badges next to the name.
row-paused = Pausado
row-queued = Na fila
row-failed = Falhou
# After a finished file's size. { $count } is how many networks carried it (more than one).
row-over-networks =
    { $count ->
        [one] por { $count } rede
       *[other] por { $count } redes
    }
row-torrent-details = Obtendo os detalhes do torrent
row-video-details = Obtendo os detalhes do vídeo
row-video-needs-sign-in = Precisa de login: escolha seu navegador em Login, em Adicionar download, e tente de novo
row-connecting = Conectando
row-checking = Verificando os arquivos no disco
row-finding-peers = Procurando pares
# { $count } is how many peers a torrent is connected to.
row-peers =
    { $count ->
        [one] { $count } par
       *[other] { $count } pares
    }
# { $time } is the time still needed, such as "3 min 20 s".
row-time-left = { $time } para terminar
# { $limit } is the download's own speed limit, such as "2 MB/s".
row-limit = limite { $limit }
# Button for a finished file (its tooltip says the same).
row-open = Abrir
# Tooltips of the row's small buttons.
row-reveal-tip = Mostrar na pasta
row-resume-tip = Retomar
row-retry-tip = Tentar de novo
row-pause-tip = Pausar
row-remove-tip = Remover da lista (mantém o arquivo)

## A download's right-click menu.

rowmenu-open = Abrir
rowmenu-pause = Pausar
rowmenu-resume = Retomar
# Resume for a download that failed.
rowmenu-retry = Tentar de novo
# Starts a queued or paused download now, ahead of the queue.
rowmenu-force-start = Forçar início
rowmenu-reconnect = Reconectar aos pares
# Checks a torrent's files on disk again.
rowmenu-recheck = Forçar nova verificação
# Submenus for this download's own speed limits.
rowmenu-download-limit = Limite de download
rowmenu-upload-limit = Limite de upload
# The same while a limit is set. { $limit } is a speed such as "2 MB/s".
rowmenu-download-limit-set = Limite de download: { $limit }
rowmenu-upload-limit-set = Limite de upload: { $limit }
rowmenu-no-limit = Sem limite
# Opens the speed limits dialog for this download.
rowmenu-set-number = Definir um número...
# Submenu: how many parts a web download is fetched in at once.
rowmenu-connections = Conexões
# The same while a number is chosen. { $number } is that number, such as 8.
rowmenu-connections-set = Conexões: { $number }
# First choice in that submenu. { $count } is the usual number of connections, such as 8.
rowmenu-connections-auto =
    { $count ->
        [one] Automático ({ $count } por rede)
       *[other] Automático ({ $count } por rede)
    }
rowmenu-reveal = Mostrar na pasta
rowmenu-copy-link = Copiar link
rowmenu-copy-magnet = Copiar link Magnet
# Opens the details panel.
rowmenu-details = Detalhes
rowmenu-remove-from-list = Remover da lista
rowmenu-remove-delete = Remover e excluir o arquivo
# Takes an unfinished download off the list.
rowmenu-remove = Remover
# Notification after Copy link.
rowmenu-link-copied = Link copiado para a área de transferência.

## The dialog that asks before a finished file is deleted.

remove-title = Excluir este arquivo?
# { $name } is the file's name, such as "holiday.mp4".
remove-body = "{ $name }" será excluído deste computador e removido da lista. Isso não pode ser desfeito.
# Button that closes the dialog (its tooltip says the same).
remove-keep = Manter arquivo
# Button that deletes the file.
remove-delete = Excluir
remove-delete-tip = Excluir o arquivo

## The Add link dialog.

add-title = Adicionar download
# Note under the link field.
add-help = Os links da web são divididos entre todas as redes a que você está conectado. Links Magnet e arquivos .torrent são baixados como torrents. Você também pode arrastar arquivos .torrent para a janela.
# The same note in editions that download from video sites.
add-help-video = Os links da web são divididos entre todas as redes a que você está conectado. Links do YouTube, Instagram, TikTok e outros sites de vídeo mostram as opções aqui. Links Magnet e arquivos .torrent são baixados como torrents.
# Button.
add-open-torrent = Abrir arquivo .torrent
add-open-torrent-tip = Escolher arquivos .torrent neste computador
# Buttons (each tooltip says the same).
add-cancel = Cancelar
add-download = Baixar

## Opening .torrent files.

# The confirm button of the system's file picker.
torrent-picker-open = Abrir
# Notification title; the reason comes below it. { $name } is the file, such as "debian.torrent".
torrent-failed-title = Não é possível baixar { $name }
# Notification title when other files were dropped or picked. { $count } is how many.
torrent-not-torrent-title =
    { $count ->
        [one] Esse não é um arquivo .torrent
       *[other] Alguns arquivos não são .torrent
    }
torrent-not-torrent = Só arquivos .torrent podem ser abertos aqui. Para um link da web ou Magnet, use Adicionar link.

## Tooltips of the window's minimise, maximise, restore and close buttons on Windows.

window-minimise = Minimizar
window-maximise = Maximizar
window-restore = Restaurar
window-close = Fechar

## The guided tour. Write the Ctrl key's name as in key-ctrl; a Mac shows ⌘ in its place.

# Over each card. { $step } is this card's number, { $total } how many there are: "2 of 9".
tour-step-count = { $step } de { $total }
tour-welcome-title = Boas-vindas ao Rustium Downloader
# "the ? button" is the title bar's help button, which shows a question mark.
tour-welcome = Aqui vai um tour rápido. Leva cerca de um minuto, e você pode vê-lo de novo quando quiser pelo botão ?.
tour-add-title = Adicione um download
tour-add = Cole aqui um link da web ou um link Magnet, ou abra um arquivo .torrent. Os atalhos são Ctrl+N e Ctrl+O, e você pode arrastar arquivos .torrent para a janela.
tour-pause-title = Pause ou retome tudo
# Amber and Green are the colours of the Pause all and Resume all buttons.
tour-pause = O botão âmbar pausa todos os downloads. O verde retoma todos de onde pararam.
tour-tv-title = Assista na TV ou no celular
tour-tv = Clique em TV, marque um vídeo ou até 20 fotos na lista e depois escaneie o código QR com o celular ou abra o endereço no navegador da TV.
tour-search-title = Encontre um download
tour-search = Digite parte de um nome para filtrar a lista. Ctrl+F leva você até aqui.
tour-sidebar-title = Navegue pelos downloads
tour-sidebar = Veja o que está baixando ou concluído, ou só seus vídeos, músicas, fotos e mais. Embaixo ficam suas redes: o Rustium Downloader pode dividir um download da web entre todas elas, e você pode desativar qualquer uma.
tour-details-title = Detalhes do download
tour-details = Clique em um download para ver o mapa de partes, a velocidade, os pares e os arquivos.
tour-replay-title = Reveja este tour
tour-replay = Pressione ? a qualquer momento para ver este tour de novo. Aproveite o Rustium Downloader!
# Buttons on the cards (each tooltip says the same).
tour-start = Fazer o tour
tour-finish = Concluir
tour-next = Próximo
tour-not-now = Agora não
tour-skip = Pular tour
tour-back = Voltar

## The dashboard: its title line.

# Title at the top of the dashboard.
dash-page-title = Painel
# Under the title while nothing downloads.
dash-summary-idle = Nada sendo baixado agora
# Under the title while downloads run. { $count } is how many, { $speed } their combined
# speed, such as "4.2 MB/s".
dash-summary-active =
    { $count ->
        [one] { $count } baixando a { $speed }
       *[other] { $count } baixando a { $speed }
    }
# Button that opens the speed test.
dash-speed-test = Teste de velocidade

## Dashboard card: overall progress (the glass ball that fills up).

dash-progress-title = Progresso geral
# Under the amount done. { $time } is how long is left, such as "2 min 5 s".
dash-progress-time-left = { $time } para terminar
dash-progress-working-out-size = Calculando o tamanho
# Also under the "Downloaded and left" card while no speed is known yet.
dash-waiting-for-data = Aguardando dados
dash-progress-all-finished = Tudo concluído
# Also at the foot of the "Downloaded and left" card.
dash-nothing-left = Nada mais para baixar
dash-progress-nothing-running = Nada em andamento
# "it" is the glass ball.
dash-progress-start-hint = Inicie um download

## Dashboard card: live speed.

dash-speed-title = Velocidade
# Under the title: what the chart covers.
dash-speed-span = Últimos 3 minutos
# Above the live download and upload speeds.
dash-speed-download = Download
dash-speed-upload = Upload

## Dashboard card: downloaded over time.

dash-history-title = Histórico de downloads
# Buttons that pick what the chart covers.
dash-range-24h = 24 horas
dash-range-7d = 7 dias
# Tooltips on those buttons.
dash-range-24h-tip = Últimas 24 horas
dash-range-7d-tip = Últimos 7 dias
# Under the title. { $size } is how much was downloaded, such as "1.2 GB".
dash-history-total-24h = { $size } nas últimas 24 horas
dash-history-total-7d = { $size } nos últimos 7 dias

## Dashboard card: results (finished against failed or stuck).

dash-results-title = Resultados
# Under the number of finished downloads.
dash-results-finished = Concluídos
# Under the number of downloads that failed or stopped getting data.
dash-results-failed = Com falha
dash-results-none-finished = Nada concluído ainda
dash-results-none-stuck = Nada travado
# { $count } downloads failed or are stuck.
dash-results-need-look =
    { $count ->
        [one] { $count } precisa de atenção
       *[other] { $count } precisam de atenção
    }

## Dashboard card: downloaded and left.

dash-left-title = Baixado e restante
# Under the amount on disk.
dash-left-downloaded = Baixado
# Under the amount still to come.
dash-left-to-go = Falta baixar
# { $time } is how long is left, such as "4 min 10 s".
dash-left-time = { $time } para terminar
# { $count } downloads are paused.
dash-left-paused =
    { $count ->
        [one] { $count } pausado
       *[other] { $count } pausados
    }

## Dashboard card: downloads added each day, by kind of file.

dash-kinds-title = Adicionados por dia
# Key beside the bars, next to the kinds of file (Videos, Music and so on).
dash-kinds-torrents = Torrents

## Dashboard card: the hours grid.

dash-busy-title = Quando você baixa
dash-busy-note = Quanto mais clara a hora, mais dados

## Dashboard card: the 3D speed ridges.

dash-ridges-title = Velocidade nos últimos 10 minutos
dash-ridges-empty = As cristas aparecem enquanto algo é baixado
dash-ridges-note = Mais alto, mais tempo nessa velocidade

## Dashboard cards: sites, networks and the biggest downloads.

dash-sources-title = De onde veio
dash-sources-empty = Os sites aparecem aqui
# Stands in for a site name: torrents come from other people, not a site.
dash-sources-torrent-peers = Pares de torrent
dash-networks-title = Por rede
dash-networks-empty = Nenhuma rede encontrada
dash-biggest-title = Maiores downloads

## The small number tiles at the top of the dashboard. Each has a label, a number and a note
## under the number.

tile-today = Hoje
# { $time } is how long data was moving today, such as "12 min 4 s".
tile-today-note = Em { $time }
tile-week = Últimos 7 dias
# { $count } is on how many of those days anything was downloaded.
tile-week-note =
    { $count ->
        [one] Em { $count } dia
       *[other] Em { $count } dias
    }
tile-average = Média
tile-average-note = Hoje, baixando
tile-peak = Pico
tile-peak-note = Recorde de hoje
tile-time-left = Restante
# Stands in for the number when there is none.
tile-none = Nenhum
tile-left-idle = Nada ativo
# { $count } downloads are running.
tile-left-running =
    { $count ->
        [one] { $count } em andamento
       *[other] { $count } em andamento
    }
# { $running } downloads are running and { $waiting } wait their turn.
tile-left-running-waiting =
    { $running ->
        [one] { $running } ativo
       *[other] { $running } ativos
    }, { $waiting ->
        [one] { $waiting } na fila
       *[other] { $waiting } na fila
    }
# Time saved by downloading each file over several connections at once.
tile-saved = Ganho máximo
tile-saved-note = Em partes
tile-connections = Conexões
# { $speed } is the average speed of one connection, such as "1.2 MB/s".
tile-connections-each = { $speed } cada
tile-connections-none = Nenhuma aberta
tile-peers = Pares
tile-peers-none = Sem torrents
# { $count } torrents the peers are in.
tile-peers-note =
    { $count ->
        [one] Em { $count } torrent
       *[other] Em { $count } torrents
    }
tile-uploaded = Upload de hoje
tile-uploaded-note = Para os pares
# Uploaded against downloaded, such as "0.25".
tile-ratio = Devolvido
tile-ratio-note = Por 1 baixado
# The number is a time of day, such as "14:00".
tile-busiest = Hora de pico
# Under "None" when nothing was downloaded.
tile-busiest-none = Em 24 horas
tile-added = Novos hoje
# { $count } downloads in the whole list.
tile-added-note =
    { $count ->
        [one] { $count } na lista
       *[other] { $count } na lista
    }

## Words drawn on the dashboard's charts and the readouts that show under the mouse.

# Time label: the present moment.
chart-now = Agora
# Time label for a moment in the past. { $time } such as "3 min" or "1 min 20 s".
chart-time-ago = Há { $time }
# Readout over the speed chart: download and upload speed then, such as "2 MB/s".
chart-speed-readout = ↓ { $down }   ↑ { $up }
# Readout over a day's bars when nothing was added that day.
chart-bars-none = Nada adicionado
# Readout over a day's bars: { $count } downloads were added that day.
chart-bars-count =
    { $count ->
        [one] { $count } download
       *[other] { $count } downloads
    }
# Readout over the hours grid. { $day } is a short weekday such as "Mon", { $hour } a time
# such as "14:00", { $size } such as "120 MB".
chart-heat-readout = { $day } { $hour }   { $size }

## Speed over time charts: the speed test, a finished download's details and the speed
## history card.

# Time label at the left end of the chart.
trace-start = Início
# Readout under the mouse. { $speed } such as "4 MB/s", { $time } such as "1 min".
trace-readout = { $speed }  em { $time }

## Speed history card on the dashboard, and the key under a finished download's graph.

history-title = Histórico de velocidade
history-hint = Clique em um para ver o gráfico
# One finished download. { $speed } is its best speed, such as "8 MB/s"; { $time } how long
# it ran, such as "4 min".
history-row = Até { $speed }  ·  { $time }
# Key entry for the brightest line, beside its best speed.
history-fastest = Máxima
# { $time } such as "4 min".
history-ran = Durou { $time }

## The details panel under the download list.

# Button. A photo opens a slideshow that more photos can join.
details-stream = Transmitir
details-stream-photos = Transmitir fotos
details-stream-tip = Assistir na TV ou no celular pelo Wi-Fi
details-close-tip = Fechar detalhes
# Tabs.
details-tab-overview = Visão geral
details-tab-flow = Fluxo
details-tab-files = Arquivos
details-tab-trackers = Trackers
# The download's state, beside its name.
details-state-queued = Na fila
details-state-connecting = Conectando
details-state-downloading = Baixando
details-state-paused = Pausado
details-state-finished = Concluído
details-state-failed = Interrompido por um erro
# Key under the strip that shows which parts of the file are done.
details-legend-done = Baixado
details-legend-arriving = Chegando agora
details-legend-missing = Faltando
details-legend-not-yet = Ainda não
# Beside the key. { $count } pieces, each { $size }, such as "4 MB".
details-map-pieces =
    { $count ->
        [one] { $count } pedaço de { $size }
       *[other] { $count } pedaços de { $size }
    }
# { $count } connections share the download.
details-map-split =
    { $count ->
        [one] Em { $count } conexão
       *[other] Dividido entre { $count } conexões
    }
details-map-resumable = Permite pausar e retomar
# Said in place of the strip.
details-map-no-size = O servidor não informou o tamanho do arquivo, então não há mapa de partes.
details-map-waiting = O mapa de partes aparece assim que os dados começarem a chegar.
details-map-idle = O mapa de partes aparece quando este download estiver em andamento.
# Labels over the numbers under the strip.
details-downloaded = Baixado
details-download-speed = Velocidade de download
details-upload-speed = Velocidade de upload
details-speed = Velocidade
details-time-left = Tempo restante
details-peers = Pares
details-seeds = Semeadores
details-peers-found = Pares encontrados
details-uploaded = Upload
details-connections = Conexões
details-networks = Redes
# The web server the file comes from.
details-server = Servidor
details-resume = Pausar e retomar
# When the download was added.
details-added = Adicionado
# The speed now and this download's own limit, both such as "2 MB/s".
details-speed-limited = { $speed } (limite { $limit })
details-checking = Verificando arquivos
# { $count } peers are connected.
details-peers-connected =
    { $count ->
        [one] { $count } conectado
       *[other] { $count } conectados
    }
# Under "Pause and resume".
details-supported = Disponível
details-not-supported = Indisponível
# Under "Added".
details-added-now = agora mesmo
details-added-minutes =
    { $count ->
        [one] há { $count } minuto
       *[other] há { $count } minutos
    }
details-added-hours =
    { $count ->
        [one] há { $count } hora
       *[other] há { $count } horas
    }
details-added-days =
    { $count ->
        [one] há { $count } dia
       *[other] há { $count } dias
    }
details-files-empty = A lista de arquivos chega com os detalhes do torrent, vindos de outros pares.
details-trackers-empty = Este torrent não lista trackers, então o Rustium Downloader encontra pares pela rede DHT.

## The Flow tab in a download's details: where its data comes from, as a picture.

# Captions over the three columns: a name, a number, then a few words.
flow-caption-networks = Redes
flow-caption-connections = Conexões
# After the number of connections open now, such as "4 open".
flow-caption-open =
    { $count ->
        [one] aberta
       *[other] abertas
    }
# After the number of connections the last run used, such as "6 used".
flow-caption-used =
    { $count ->
        [one] usada
       *[other] usadas
    }
flow-caption-file = Arquivo
flow-caption-files = Arquivos
# After how much of the file is done, such as "62%" then "of 1.50 GB". { $size } is its size.
flow-caption-of-size = de { $size }
flow-caption-peers = Pares
# After the number of peers connected now.
flow-caption-connected =
    { $count ->
        [one] conectado
       *[other] conectados
    }
# After the number of peers that sent this download data.
flow-caption-sent-data =
    { $count ->
        [one] enviou dados
       *[other] enviaram dados
    }
flow-caption-pieces = Pedaços
# After how many pieces have arrived, such as "120" then "of 840". { $total } is a number.
flow-caption-of-pieces = de { $total }
# Labels beside the lines of the picture. { $number } counts the connections: 1, 2, 3.
flow-connection = Conexão { $number }
flow-earlier-connections = Conexões anteriores
flow-other-connections = Outras conexões
# Peers grouped together after the busiest few.
flow-other-peers = Outros pares
# The rest of a torrent's files, after the busiest three.
flow-other-files =
    { $count ->
        [one] { $count } outro arquivo
       *[other] { $count } outros arquivos
    }
# Where a torrent's data gathers before it goes into the files.
flow-pieces = Pedaços
# What goes back out to other peers: while it moves, and once it stopped.
flow-sending = Enviando
flow-sent = Enviado
# Peers running the same program. { $figure } is their speed or amount, such as "2 MB/s";
# { $count } is how many peers.
flow-peer-group =
    { $count ->
        [one] { $figure } · { $count } par
       *[other] { $figure } · { $count } pares
    }
flow-nothing-received = Nada recebido dos pares ainda
flow-nothing-sent = Nada enviado a outros pares ainda
# Said in place of the picture.
flow-empty-torrent = O fluxo aparece assim que os pares começarem a enviar dados.
flow-empty-web = O fluxo aparece assim que os dados começarem a chegar.
flow-empty-video = Downloads de vídeo usam uma só rede, então não há divisão para mostrar.
flow-empty-idle = O fluxo aparece enquanto este download estiver em andamento.

## The Settings window: its title, the list of sections on the left and the version under it.

# The window's title, as the system shows it in the taskbar.
settings-window-title = Configurações do Rustium Downloader
# The title at the top of the Settings window.
settings-title = Configurações
# Under the list of sections. { $version } is the app's version, such as "0.1.0".
settings-version = Versão { $version }
settings-section-general = Geral
settings-section-downloads = Downloads
settings-section-networks = Redes
settings-section-browser = Navegador
settings-section-video-sites = Sites de vídeo
settings-section-torrents = Torrents
settings-section-sharing = TV e celular
settings-section-shortcuts = Atalhos
settings-section-help = Ajuda e tour
settings-section-updates = Atualizações
settings-section-about = Sobre
# Placeholder in the search field of Settings > Shortcuts.
settings-shortcuts-search = Pesquisar atalhos
# Row title, shared by the torrent port and the home sharing port.
settings-port = Porta

## Folder buttons, at the end of every folder row.

# Button: choose another folder.
settings-folder-change = Alterar
# Tooltip of the Change button.
settings-folder-change-tip = Escolher outra pasta
# Tooltip of the folder icon button.
settings-folder-open-tip = Abrir esta pasta
# Tooltip of the x button on a kind's own folder.
settings-folder-reset-tip = Usar a pasta principal de novo
# Button in the system's folder picker.
settings-folder-pick = Usar esta pasta

## Settings > General

settings-general-line = Como o Rustium Downloader inicia, fecha e mantém você informado
# Card title.
settings-general-starting = Iniciar e fechar
# Switch on a Mac.
settings-general-start-mac = Iniciar com o Mac
# Switch on Windows.
settings-general-start-computer = Iniciar com o computador
settings-general-start-note = Abre em segundo plano quando você entra na sua conta, para os downloads continuarem
settings-general-tray = Fechar para a bandeja
settings-general-tray-note = Fechar a janela mantém o app e os downloads em execução
# Card title.
settings-general-notifications = Notificações
settings-general-notify = Avisar quando um download terminar
settings-general-notify-note = Um aviso curto no canto da janela
settings-general-language = Idioma
settings-general-language-note = O idioma dos textos do app

## The note in the corner of the main window when downloads finish (the file names go under it).

# [one] is shown for a single download, with its file name under it.
settings-notify-finished =
    { $count ->
        [one] Download concluído
       *[other] { $count } downloads concluídos
    }

## Settings > Downloads

settings-downloads-line = Onde os arquivos concluídos são salvos e quanto o Rustium se esforça para baixá-los
# Card title.
settings-downloads-where = Para onde vão os arquivos
settings-downloads-main = Pasta principal
settings-downloads-main-note = Tudo vai para cá, a menos que o tipo tenha uma pasta própria
# Note under a kind (Videos, Music...) that has no folder of its own.
settings-downloads-same-as-main = Igual à pasta principal
# Card title.
settings-downloads-speed = Velocidade e persistência
# How many downloads run at the same time.
settings-downloads-at-once = Downloads ao mesmo tempo
settings-downloads-at-once-note = Os outros esperam a vez na fila
settings-downloads-connections = Conexões por rede
settings-downloads-connections-note = Cada download da web abre esse número em cada rede ativada
settings-downloads-retries = Novas tentativas
settings-downloads-retries-note = Quantas vezes uma conexão interrompida tenta de novo antes de desistir
settings-downloads-apply-note = As mudanças valem na hora. Os downloads em andamento adotam o novo número de conexões em poucos segundos.

## Settings > Video sites (only in editions with video sites)

settings-video-line = Para links do YouTube, Instagram, Facebook, TikTok e X
# Card title.
settings-video-saving = Salvar vídeos
settings-video-folder = Pasta
settings-video-folder-own = Os vídeos de sites vão para cá
settings-video-folder-same = Igual à sua pasta Vídeos
settings-video-quality = Qualidade
settings-video-quality-note = Usada quando um link oferece várias. Você ainda pode escolher outra para um vídeo
settings-video-rights = Baixe só o que você tem o direito de guardar. Alguns sites não permitem downloads nos termos de uso.

## Settings > Networks

settings-networks-line = O Rustium pode baixar um arquivo por todas as suas conexões ao mesmo tempo
# Card title.
settings-networks-all = Todas as redes ao mesmo tempo
# Switch.
settings-networks-combine = Combinar redes
settings-networks-combine-note = Divide cada download da web entre Wi-Fi, Ethernet e um celular conectado ao mesmo tempo
# Row title, before a choice of networks.
settings-networks-only = Usar só
settings-networks-only-note = Os downloads passam só por esta rede
# Card title.
settings-networks-yours = Suas redes
settings-networks-none = Nenhuma rede encontrada ainda. Os downloads usam a conexão padrão deste computador.
# Under a network's name. { $ip } is its address, such as "192.168.1.20"; { $size } how much
# it carried, such as "1.2 GB".
settings-networks-moved = { $ip }  ·  { $size } transferidos
# Under a network's name while it carries downloads. { $ip } is its address.
settings-networks-carrying =
    { $count ->
        [one] { $ip }  ·  { $count } download em andamento
       *[other] { $ip }  ·  { $count } downloads em andamento
    }
settings-networks-last-on = A última rede ativada fica sempre ativada, para os downloads terem uma saída. Os torrents usam a rota padrão do computador.

## Settings > Browser

settings-browser-line = Clique com o botão direito em qualquer link e escolha Baixar com o Rustium Downloader
# Card title.
settings-browser-card = Extensão em cada navegador
# A browser's state.
settings-browser-connected = Conectado
settings-browser-not-connected = Não conectado
settings-browser-not-installed = Não está neste computador
# The extension worked in this browser before and something broke since.
settings-browser-broken = Não está funcionando
# Under "Not working". { $browser } is a browser's name.
settings-browser-broken-note = O { $browser } não consegue mais falar com o Rustium Downloader.
# Firefox, until Mozilla has signed the add-on.
settings-browser-soon = Em breve
settings-browser-firefox-note = O Firefox só adiciona complementos que a Mozilla verificou. O nosso está a caminho.
# Buttons. { $browser } is a browser's name, such as "Google Chrome".
settings-browser-connect = Conectar
settings-browser-connect-tip = Configurar o { $browser } e adicionar a extensão
settings-browser-reinstall = Reinstalar
settings-browser-reinstall-tip = Configurar o { $browser } de novo e adicionar a extensão de novo
# The row for browsers that are not listed, such as Arc or Yandex.
settings-browser-other = Outro navegador baseado no Chromium
settings-browser-other-note = Adicione a extensão manualmente. Funciona na maioria deles.
settings-browser-get-file = Obter o arquivo da extensão
settings-browser-get-file-tip = Salvar a extensão e ver como adicioná-la
# Card title for the right-click entry on video and audio files.
settings-browser-files-card = Botão direito em arquivos
# Button beside the right-click entry when it is missing.
settings-browser-add-again = Adicionar de novo
settings-browser-privacy = A extensão passa os links direto para o app neste computador. Ela não abre nenhuma porta de rede e não envia nada para nenhum outro lugar.

## Adding the extension by hand (Connect before the stores list it, and Get the extension file).
## "Developer mode" and "Load unpacked" are the words the browsers themselves show: use the
## browser's own words in your language if it has them. { $page } is an address such as
## chrome://extensions and stays as it is.

# { $browser } is a browser's name, such as "Microsoft Edge".
ext-steps-title = Adicionar a extensão ao { $browser }
ext-steps-title-other = Adicionar a extensão ao seu navegador
ext-steps-open = No { $browser }, abra { $page }.
ext-steps-open-other = Abra a página de extensões do seu navegador. Na maioria dos navegadores, é { $page }.
ext-steps-open-button = Abrir a página
ext-steps-open-tip = Abrir { $page } no { $browser }
ext-steps-developer = Ative o Modo do desenvolvedor.
ext-steps-load = Escolha Carregar sem compactação e depois selecione esta pasta:
ext-steps-show-folder = Mostrar a pasta
ext-steps-show-folder-tip = Abrir a pasta com a extensão
ext-steps-done = Depois volte aqui: o { $browser } mostra Conectado assim que a extensão estiver instalada.
ext-steps-done-other = Depois clique no botão da extensão no seu navegador: ele mostra Conectado assim que alcançar o Rustium Downloader.
ext-steps-github = A mesma extensão vem com cada versão no GitHub, com a soma SHA-256 dela.
ext-steps-github-button = Página da versão
ext-steps-github-tip = Abrir a página da versão no GitHub
# { $error } is the computer's own reason, in English.
ext-save-failed = Não foi possível salvar a extensão: { $error }
ext-open-failed = Não foi possível abrir o { $browser }: { $error }

## Settings > Torrents

settings-torrents-line = Links Magnet e arquivos .torrent
# Card title.
settings-torrents-peers = Encontrar pares
# Switch.
settings-torrents-incoming = Permitir que pares se conectem a você
settings-torrents-incoming-note = Ajuda torrents com poucos pares. O computador pode pedir para permitir o acesso à rede
# Note under the port.
settings-torrents-later = Vale na próxima vez que o Rustium Downloader iniciar
settings-torrents-dht = DHT
settings-torrents-dht-note = Encontra pares sem tracker. Vale na próxima vez que o Rustium Downloader iniciar
# Card title.
settings-torrents-seeding = Upload após concluir
settings-torrents-seeding-note = O Rustium sai do enxame assim que um torrent termina. Estes limites são salvos agora e passam a valer quando o upload após a conclusão estiver disponível.
# Row title; the choices below finish the sentence ("...until it has sent back half of it").
settings-torrents-ratio = Continuar o upload até devolver
settings-torrents-ratio-none = Parar na hora
settings-torrents-ratio-half = Metade
settings-torrents-ratio-all = Tudo
settings-torrents-ratio-twice = O dobro
# Row title; the choices below are times.
settings-torrents-time = Ou por no máximo
settings-torrents-time-none = Sem limite
# A choice of time. { $count } is a number of hours, such as 6.
settings-torrents-time-hours =
    { $count ->
        [one] { $count } hora
       *[other] { $count } horas
    }

## Settings > TV and phone

settings-sharing-line = Assista ao que você baixou em qualquer navegador no mesmo Wi-Fi
# Card title.
settings-sharing-home = Transmissão em casa
settings-sharing-name = Nome nas TVs e celulares
settings-sharing-name-note = Deixe vazio para usar o nome deste computador
settings-sharing-port-note = Se estiver em uso, o Rustium tenta as próximas
settings-sharing-apply = As mudanças valem na próxima vez que você iniciar a transmissão.
# Card title.
settings-sharing-privacy = Privacidade no Wi-Fi
settings-sharing-privacy-note = Enquanto a transmissão estiver ativa, qualquer pessoa no mesmo Wi-Fi pode abrir os arquivos que você escolheu, e só esses. Use em casa ou no trabalho, e pare a transmissão em Wi-Fi público. Nada sai da sua rede.

## Settings > Help and tour

settings-help-line = Guias rápidos de cada parte do Rustium Downloader
settings-help-tour = O tour guiado
settings-help-tour-note = Mostra cada parte da janela principal, uma de cada vez
# Button.
settings-help-tour-button = Fazer o tour
# Tooltip of the button. { $key } is its shortcut, such as "Ctrl+Shift+T".
settings-help-tour-tip = Um passeio de um minuto pela janela principal  { $key }
# Button above a guide.
settings-help-back = Todos os guias
settings-help-back-tip = Voltar à lista de guias
# Settings > Help: a card for when something goes wrong.
settings-help-report = Algo deu errado?
settings-help-report-note = Copie um relatório do que o app fez nos últimos tempos e cole num e-mail ou numa mensagem. Ele traz sites e velocidades, nunca links completos, nomes de arquivos ou pastas.
# Button.
settings-help-report-button = Copiar relatório
# The button's label for a moment after it is pressed.
settings-help-report-copied = Copiado
# Tooltip of the button.
settings-help-report-tip = Coloca o relatório na área de transferência. Nada é enviado sozinho.

## The guides in Settings > Help and tour: a title, one line under it, then numbered steps.
## Write keys the English way (Ctrl+V, Ctrl+Shift+P): the app turns them into your language's
## key names, and into symbols on a Mac.

help-add-title = Adicionar download
help-add-line = Links, links colados e arquivos arrastados
help-add-step-1 = Copie um link de download em qualquer lugar e pressione Ctrl+V no app. O download começa na hora.
help-add-step-2 = Ou clique no botão + (Ctrl+N), cole o link e clique em Baixar.
help-add-step-3 = Arraste arquivos .torrent para a janela, ou abra-os com Ctrl+O.
help-add-step-4 = Os arquivos concluídos vão para a sua pasta Downloads. Em Configurações > Downloads, cada tipo pode ter uma pasta própria.
help-pause-title = Pausar, retomar e tentar de novo
help-pause-line = Os downloads continuam de onde pararam
help-pause-step-1 = Pause um download com o botão de pausa dele, ou pressione Ctrl+P com o ponteiro sobre ele.
help-pause-step-2 = Pausar tudo (Ctrl+Shift+P) e Retomar tudo (Ctrl+Shift+R) ficam na barra de título.
help-pause-step-3 = Um download que falhou mostra um botão para tentar de novo. Feche o Rustium quando quiser: os downloads não concluídos voltam pausados.
help-networks-title = Todas as redes ao mesmo tempo
help-networks-line = Wi-Fi, Ethernet e um celular no mesmo arquivo
help-networks-step-1 = Conecte uma segunda rede: Ethernet, ou o seu celular por ancoragem USB.
help-networks-step-2 = O Rustium encontra a nova rede em poucos segundos e divide cada download da web entre todas elas.
help-networks-step-3 = Desative uma rede na barra lateral, ou desative Combinar redes em Configurações > Redes para usar só uma.
help-networks-step-4 = A barra de status mostra a cor e a velocidade de cada rede.
help-tv-title = Assista na TV ou no celular
help-tv-line = Transmita vídeos, músicas e fotos já baixados
help-tv-step-1 = Clique no botão TV (Ctrl+T). A lista mostra o que pode ser transmitido.
help-tv-step-2 = Marque um vídeo ou uma música, ou até 20 fotos, e clique em Transmitir.
help-tv-step-3 = Escaneie o código QR com o celular, ou abra o endereço no navegador da TV. Os dois precisam estar no mesmo Wi-Fi.
help-tv-step-4 = Clique no botão TV de novo para parar a transmissão.
help-torrents-title = Torrents
help-torrents-line = Links Magnet e arquivos .torrent
help-torrents-step-1 = Cole um link Magnet como qualquer outro link, ou abra um arquivo .torrent.
help-torrents-step-2 = Clique com o botão direito em um torrent para reconectar aos pares, verificar os dados de novo ou forçar o início.
help-torrents-step-3 = Os detalhes do download mostram os pares, os arquivos e os trackers.
help-limits-title = Limites de velocidade
help-limits-line = Deixe espaço para todo o resto
help-limits-step-1 = Clique em Limites de velocidade na barra de status (Ctrl+L) para limitar todos os downloads e uploads.
help-limits-step-2 = Clique com o botão direito em um download para dar a ele um limite próprio, ou mudar quantas conexões ele usa.
help-dashboard-title = O painel
help-dashboard-line = Quanto, com que velocidade e de onde
help-dashboard-step-1 = Abra pelo topo da barra lateral (Ctrl+0).
help-dashboard-step-2 = Veja o progresso geral, a velocidade nos últimos minutos e o que você baixou por dia ou por hora.
help-extension-title = A extensão do navegador
help-extension-line = Clique com o botão direito em qualquer link no navegador
help-extension-step-1 = Em Configurações > Navegador, clique em Conectar ao lado do seu navegador.
help-extension-step-2 = Clique com o botão direito em um link, imagem ou vídeo e escolha Baixar com o Rustium Downloader.
help-extension-step-3 = Se um navegador parar de funcionar, clique em Reinstalar ali.
help-video-title = Vídeos de sites
help-video-line = YouTube, Instagram, Facebook, TikTok e X
help-video-step-1 = Copie o link da página e cole no Rustium.
help-video-step-2 = Escolha uma qualidade, ou só áudio. Configurações > Sites de vídeo define a opção padrão.
help-video-step-3 = Para uma playlist, marque os vídeos que você quer.
help-keys-title = Atalhos de teclado
help-keys-line = Todas as teclas e onde encontrá-las
help-keys-step-1 = Passe o mouse sobre um botão para ver o que ele faz e a tecla dele.
help-keys-step-2 = Pressione Ctrl+/ para ver a lista completa, ou abra Configurações > Atalhos e pesquise.

## Settings > Updates

updates-line = As novas versões vêm da página do Rustium Downloader no GitHub
# Before the version number, such as "This version 0.1.0".
updates-this-version = Esta versão
updates-not-checked = Ainda não verificado
# { $time } is the hour and minute, such as "14:05".
updates-checked-today = Última verificação hoje às { $time }
# { $date } is a short date, such as "18 Dec".
updates-checked-on = Última verificação em { $date }
updates-checked-earlier = Última verificação há algum tempo
# While it asks GitHub.
updates-checking = Verificando
updates-latest = Você tem a versão mais recente
# { $version } is the new version, such as "0.2.0".
updates-newer = Versão { $version } disponível
# Button.
updates-get = Baixar
updates-get-tip = Abre a página da versão
# Button.
updates-check-now = Verificar agora
updates-check-now-tip = Consultar o GitHub pela versão mais recente
# Switch.
updates-automatic = Verificar automaticamente
updates-automatic-note = Uma vez por dia, quando o Rustium Downloader inicia. Nada sobre você é enviado
# The note in the corner of the main window when a check at start finds a new version.
updates-ready-title = Nova versão disponível
# { $version } is the new version, such as "0.2.0".
updates-ready = A versão { $version } está pronta. Veja em Configurações, Atualizações.
# When a check fails.
updates-error-unreadable = O GitHub enviou uma resposta que o Rustium não conseguiu ler
updates-error-no-curl = Este computador não tem o curl para fazer a verificação
updates-error-none-published = Nenhuma versão publicada ainda
updates-error-unreachable = O Rustium não conseguiu acessar o GitHub. Verifique a conexão e tente de novo

## Settings > About

about-tagline = Um gerenciador de downloads gratuito e de código aberto para Mac e Windows, feito em Rust
# Card title.
about-this-build = Esta compilação
about-version = Versão
# The day this copy was built.
about-built = Compilado em
about-commit = Commit
# When the build has no commit.
about-not-recorded = Não registrado
about-licence = Licença
about-licence-note = Livre para usar, modificar e distribuir
about-open-source = Componentes de código aberto
# { $count } is how many open-source parts, such as 240.
about-open-source-note =
    { $count ->
        [one] { $count } crate, cada um com a própria licença
       *[other] { $count } crates, cada um com a própria licença
    }
# Buttons that open and close the list of open-source parts.
about-show = Mostrar
about-hide = Ocultar
about-notices-tip = Avisos de terceiros
# Card title.
about-find-us = Onde nos encontrar
about-website = Site
about-source = Código-fonte e relato de problemas
# Label beside "Rustium Browser".
about-coming-soon = Em breve
about-browser-note = O próximo app da família. Acompanhe em rustium.app.
about-support-title = Apoie o Rustium
about-support-note = O Rustium Downloader é gratuito. Uma doação ajuda a manter assim
# Button.
about-support = Apoiar

## Settings > About, What's coming: one short line each, shown in this order.

# Card title.
about-whats-coming = O que vem por aí
about-coming-01 = Filas e agendamento: começar à noite, parar em um horário, desligar ao terminar
about-coming-02 = Um coletor de links que reúne todos os links de uma página
about-coming-03 = Somas de verificação para provar que um arquivo concluído está íntegro
about-coming-04 = Uma janela pequena que fica por cima enquanto você trabalha
about-coming-05 = Regras por site: cabeçalhos, cookies e proxy
about-coming-06 = Traga sua lista de outros gerenciadores de download
about-coming-07 = Todas as redes ao mesmo tempo no Mac
about-coming-08 = Mais idiomas
about-coming-09 = Uma linha de comando e uma API local para scripts e assistentes
about-coming-10 = Linux

## Choices in settings.

# Video quality choices: the best the site offers, or only the sound.
prefs-quality-best = Melhor
prefs-quality-audio-only = Só áudio

## The speed test page.

speed-title = Teste de velocidade
speed-subtitle = A velocidade real das suas redes
# The line above the big figure while a test runs: the stage, then the network's name.
# { $stage } is one of the three words below, { $name } a network such as "Wi-Fi".
speed-doing = { $stage }  ·  { $name }
speed-stage-ping = Ping
speed-stage-download = Download
speed-stage-upload = Upload
# After a test. { $name } is the fastest network, such as "Wi-Fi".
speed-fastest = Mais rápida: { $name }
speed-choose-then-start = Escolha como testar e comece
speed-press-start = Clique em Iniciar para medir
# Under the big figure. { $speed } is a speed such as "12.4 MB/s".
speed-caption-downloads = { $speed } para downloads
speed-caption-uploads = { $speed } para uploads
speed-caption-idle = Ping, download e upload, rede por rede
# Buttons and their tooltips.
speed-stop = Parar
speed-stop-tip = Parar o teste
speed-start = Iniciar
speed-test-again = Testar de novo
speed-start-tip = Iniciar o teste de velocidade
# { $mb } is a number of megabytes, such as 250.
speed-mobile-data-warning = O teste com dados móveis usa até { $mb } MB do seu plano.
# The two ways to test, each a title with a line under it.
speed-mode-every = Todas as redes
speed-mode-every-sub = Cada uma sozinha, depois todas juntas
speed-mode-one = Uma rede
speed-mode-one-sub = Escolha qual
# Title of the card for all networks at once.
speed-all-together = Todas juntas
# How much faster all networks together were: a big figure, then the note beside it.
# { $percent } is a whole number, such as 12 for "+12%".
speed-gain = +{ $percent }%
speed-gain-note = sobre a melhor rede sozinha
speed-failed = Não foi possível acessar o servidor do teste de velocidade nesta rede
# Labels over each figure in a network's card.
speed-result-download = Download
speed-result-upload = Upload
speed-result-ping = Ping
speed-result-for-downloads = Para downloads
# In place of a figure that is not there yet.
speed-measuring = Medindo
speed-not-measured = Não medido
speed-waiting = Aguardando
# Button that makes the share picture, and its tooltip.
speed-share = Compartilhar resultado
speed-share-tip = Criar uma imagem para redes sociais: salva e copiada para colar
# { $folder } is where the picture was saved, such as "C:\Users\Ana\Pictures".
speed-saved = Salva em { $folder } e copiada
speed-show-in-folder = Mostrar na pasta
# The note at the bottom of the page; the first while downloads are running.
speed-footnote-busy = Medido nos servidores de teste de velocidade da Cloudflare. Os downloads em andamento dividem as redes com o teste.
speed-footnote = Medido nos servidores de teste de velocidade da Cloudflare. Os resultados dependem do computador, das redes dele e da hora do dia.

## The speed test's share picture: notifications once it is made.

picture-ready = Sua imagem de velocidade está pronta
picture-copied = Também foi copiada: cole em um post ou um chat.
# { $error } is why, such as "Another program is using the clipboard".
picture-not-copied = Não foi possível copiá-la ({ $error }). Abra pela pasta para publicar.
picture-failed = Não foi possível criar a imagem

## Why a picture could not be copied (shown inside picture-not-copied).

clip-busy = Outro programa está usando a área de transferência
clip-not-cleared = Não foi possível limpar a área de transferência
clip-no-memory = Memória insuficiente para a imagem
clip-not-taken = A área de transferência não aceitou a imagem

## The speed limits dialog.

limits-title = Limites de velocidade
# In place of a file name when the limits are for everything.
limits-all-downloads = Todos os downloads juntos
limits-download = Download
limits-upload = Upload
# The unit buttons beside each number, and their tooltips.
limits-unit-kb = KB/s
limits-unit-mb = MB/s
limits-unit-kb-tip = Kilobytes por segundo
limits-unit-mb-tip = Megabytes por segundo
# { $note } is one of the three limits-note messages below.
limits-help = 0 significa sem limite. Use os botões de seta, as setas do teclado ou a roda do mouse. { $note }
# { $least } is the lowest limit, a speed such as "16 KB/s".
limits-note-torrent = Um torrent não tem divisões para escolher: ele pega pedaços de todos os pares que encontra, até 128 ao mesmo tempo. Os limites dele não podem ficar abaixo de { $least }.
limits-note-web = Todas as conexões deste download ficam juntas abaixo deste limite.
limits-note-all = Downloads da web e torrents ficam juntos abaixo de um só limite de download. O limite de upload é para torrents, que fazem upload do que já têm enquanto baixam.
limits-connections = Conexões
# Button: the app picks the number of connections.
limits-connections-auto = Auto
limits-connections-auto-tip = Deixar o Rustium escolher
# Tooltip of the 2, 4, 6 and 8 buttons. { $count } is that number.
limits-connections-tip =
    { $count ->
        [one] { $count } conexão para este download
       *[other] { $count } conexões para este download
    }
# { $count } is how many connections Auto uses, such as 8.
limits-connections-note =
    { $count ->
        [one] Em quantas partes o arquivo é baixado ao mesmo tempo. Auto usa { $count } em cada rede.
       *[other] Em quantas partes o arquivo é baixado ao mesmo tempo. Auto usa { $count } em cada rede.
    }
# Button that sets both numbers to 0, and its tooltip.
limits-no-limit = Sem limite
limits-no-limit-tip = Zerar os dois limites e depois clicar em Aplicar
# Buttons; each is also its own tooltip.
limits-cancel = Cancelar
limits-apply = Aplicar

## The TV dialog while files are shared.

# Title. Keep the word Rustium: the app draws its logo in its place.
tv-title = Rustium na sua TV
tv-open-address = Abra este endereço no navegador da TV, do celular ou do notebook. Eles precisam estar no mesmo Wi-Fi que este computador.
tv-files-shared =
    { $count ->
        [one] { $count } arquivo disponível na rede.
       *[other] { $count } arquivos disponíveis na rede.
    }
tv-stop-sharing = Parar transmissão
tv-stop-sharing-tip = Parar a transmissão no seu Wi-Fi
tv-choose-files = Escolher arquivos
tv-choose-files-tip = Escolher o que transmitir
# Button; also its own tooltip.
tv-done = Concluído

## Watch on your TV or phone: the address of one shared file.

home-title = Assista na TV ou no celular
# { $title } is what plays, such as "6 photos".
home-scan-slideshow = Escaneie com o celular, ou abra este endereço em qualquer navegador no mesmo Wi-Fi, para ver { $title } em uma apresentação de slides.
# { $title } is a file name, such as "Holiday.mp4".
home-scan-play = Escaneie com o celular, ou abra este endereço em qualquer navegador no mesmo Wi-Fi, para reproduzir “{ $title }”.
# { $title } is what plays, such as "4 files".
home-scan-in-order = Escaneie com o celular, ou abra este endereço em qualquer navegador no mesmo Wi-Fi, para reproduzir { $title } na ordem escolhida.
home-tvs = TVs na sua rede
home-play-on-tv = Reproduzir na TV
# { $name } is a TV's name, such as "Living room TV".
home-play-on-tip = Reproduzir em { $name }
home-play-started = Deve começar na TV em instantes.
home-play-failed = A TV não aceitou

## Stream mode: the bar under the list while files are picked.

# Shown while nothing is picked.
stream-pick-none = Nada escolhido ainda
# Several files picked; they play in the order they were picked.
stream-picked =
    { $count ->
        [one] { $count } arquivo escolhido, reproduzido nesta ordem
       *[other] { $count } arquivos escolhidos, reproduzidos nesta ordem
    }
stream-selected-video = 1 vídeo selecionado
stream-selected-song = 1 música selecionada
stream-selected-file = 1 arquivo selecionado
stream-selected-photos =
    { $count ->
        [one] { $count } foto selecionada
       *[other] { $count } fotos selecionadas
    }
# The Stream button, with what it will stream.
stream-start = Transmitir
stream-start-video = Transmitir vídeo
stream-start-song = Transmitir música
stream-start-file = Transmitir arquivo
stream-start-photos =
    { $count ->
        [one] Transmitir { $count } foto
       *[other] Transmitir { $count } fotos
    }
# The Stream button for several files of different kinds.
stream-start-all =
    { $count ->
        [one] Transmitir { $count } arquivo
       *[other] Transmitir { $count } arquivos
    }
stream-start-tip = Começar a transmitir
stream-cancel = Cancelar
stream-cancel-tip = Sair do modo de transmissão
# Notification titles.
stream-share-failed = Não foi possível iniciar a transmissão
# { $name } is a file name.
stream-share-file-failed = Não foi possível transmitir { $name }
# What a slideshow is called in home-scan-slideshow.
stream-photos-title =
    { $count ->
        [one] { $count } foto
       *[other] { $count } fotos
    }
# What several files of different kinds are called in home-scan-in-order.
stream-files-title =
    { $count ->
        [one] { $count } arquivo
       *[other] { $count } arquivos
    }

## The Add dialog's video part.

video-look-for = Procurar um vídeo nesta página
video-look-for-tip = Perguntar ao yt-dlp se esta página tem um vídeo que ele consegue baixar
video-looking = Procurando o vídeo
video-try-again = Tentar de novo
video-try-again-tip = Procurar o link de novo
# After the uploader in the line under a playlist's title.
video-count =
    { $count ->
        [one] { $count } vídeo
       *[other] { $count } vídeos
    }
video-live = Ainda não é possível baixar transmissões ao vivo.
video-needs-sign-in = { $site } pede que você faça login para este vídeo. Escolha abaixo, em Login, o navegador em que você o usa e tente de novo.
video-setup-needed = Os downloads de vídeo precisam de alguns programas auxiliares gratuitos (yt-dlp e suas ferramentas), baixados uma única vez: { $size }. Cada arquivo é conferido antes do uso.
video-setup-get = Obter ferramentas de vídeo
video-setup-tip = Baixar agora e conferir cada arquivo com seu checksum publicado
video-setup-running = Obtendo as ferramentas de vídeo
video-setup-progress = { $done } de { $total }
video-setup-starting = Iniciando
video-setup-failed = Não foi possível preparar as ferramentas de vídeo: { $reason }
video-setup-first = Obtenha primeiro as ferramentas de vídeo e depois adicione o vídeo.
video-setup-first-title = Um passo antes
# Labels in front of each row of choices.
video-quality = Qualidade
video-sound-only = Só áudio
video-subtitles = Legendas
video-sign-in = Login
# The first quality button; the others are "1080p" and the like.
video-quality-best = Melhor
video-quality-best-tip = A melhor imagem e o melhor som disponíveis
# Tooltip of a quality button. { $count } is a number of lines, such as 1080.
video-quality-lines-tip =
    { $count ->
        [one] Resolução de até { $count } linha
       *[other] Resolução de até { $count } linhas
    }
video-quality-unreachable-tip = Este vídeo não tem essa resolução
# Tooltips of the sound-only buttons.
video-mp3-no-ffmpeg-tip = Precisa do ffmpeg, que não foi encontrado; o áudio fica como o site fornece
video-mp3-tip = Só áudio, em arquivo mp3
video-m4a-tip = Só áudio, em arquivo m4a (sem perda de qualidade)
# Subtitle choice: none.
video-subtitles-off = Desativadas
video-subtitles-off-tip = Sem legendas
# Tooltips of a subtitle choice.
video-subtitles-auto-tip = Criadas pelo reconhecimento de fala do site
video-subtitles-file-tip = Incluídas no arquivo de vídeo
# The subtitle choice for a playlist.
video-subtitles-english = Inglês, quando houver
# Sign-in choice: no browser.
video-sign-in-off = Desativado
video-sign-in-tip = Para vídeos que exigem login. Usa o login desse navegador, lido só neste computador. Desativado, a menos que você escolha um navegador.
# The playlist checklist.
video-select-all = Selecionar tudo
video-select-all-tip = Marcar ou desmarcar todos os vídeos da lista
# { $count } videos ticked of { $total } that can be downloaded: "3 of 10 chosen".
video-chosen =
    { $count ->
        [one] { $count } de { $total } escolhido
       *[other] { $count } de { $total } escolhidos
    }
# { $title } is a video's title.
video-item-unavailable = { $title } (não pode ser baixado)
# The line at the bottom: a note, then yt-dlp's state and its button.
video-one-network = Uma rede
video-one-network-tip = Os sites de vídeo vinculam cada link a um único endereço de internet, então um vídeo é baixado por uma rede, não por todas.
video-no-ffmpeg = ffmpeg não encontrado: só formatos de arquivo único
video-ytdlp-checking = Procurando um yt-dlp mais novo
# { $version } is a version such as "2026.12.01".
video-ytdlp-updated = yt-dlp atualizado para { $version }
video-ytdlp-up-to-date = yt-dlp { $version }, atualizado
# { $error } is the reason, in English from yt-dlp.
video-ytdlp-update-failed = Falha na atualização: { $error }
video-check-update = Procurar atualização
video-update-tip = Procurar um yt-dlp mais novo agora. Os sites mudam com frequência, então ele também verifica uma vez por dia.
# Notifications: each title, then its text.
video-still-looking-title = Ainda procurando
video-still-looking = Aguarde um momento enquanto o vídeo é procurado.
video-cannot-download-title = Não é possível baixar esse vídeo
video-nothing-chosen-title = Nada escolhido
video-nothing-chosen = Marque pelo menos um vídeo.
video-add-failed-title = Não foi possível adicionar um vídeo
# When several video links are pasted at once; only the first opens.
video-links-left-out-title =
    { $count ->
        [one] { $count } link de vídeo ficou de fora
       *[other] { $count } links de vídeo ficaram de fora
    }
video-links-left-out = Os links de vídeo abrem um de cada vez, para você escolher a qualidade de cada um.

## Browsers and the Explorer or Finder entry (Settings, and the Browsers dialog).

integrations-browsers-title = Navegadores
# "Needs repair" is how a browser's state reads; Repair is the button.
integrations-browsers-intro = A extensão do navegador passa downloads e vídeos para o Rustium Downloader. Se um navegador mostrar Precisa de reparo, clique em Reparar.
integrations-no-browser = Nenhum navegador compatível encontrado. O Rustium funciona com Chrome, Edge, Brave, Opera, Vivaldi e Firefox.
integrations-get-extension = Obter a extensão
# { $browser } is a browser's name, such as "Firefox".
integrations-get-extension-tip = Abrir a página da extensão para o { $browser }
integrations-repair = Reparar
integrations-repair-tip = Configurar o { $browser } de novo e testar a conexão
integrations-repaired-title = Reparado
integrations-repaired = O { $browser } consegue se comunicar com o Rustium Downloader.
integrations-not-connected = O { $browser } ainda não está conectado
# The error when the app can't find its own setup.
integrations-cant-find-itself = O Rustium Downloader não encontrou a própria instalação
# The entry in the right-click menu of files: its name on a Mac, then on Windows.
integrations-shell-finder = Ação Rápida do Finder
integrations-shell-explorer = Item no menu do Explorador de Arquivos
integrations-shell-finder-repair-tip = Adicionar a Ação Rápida do Finder de novo
integrations-shell-explorer-repair-tip = Adicionar o item no menu do Explorador de Arquivos de novo
integrations-shell-ready = Pronto
integrations-shell-not-added = Não adicionado
# { $label } is the entry's text in that menu, "Stream with Rustium Downloader".
integrations-shell-how = Clique com o botão direito em um vídeo ou uma música e escolha “{ $label }”.
integrations-shell-added-title = Adicionado
integrations-shell-added = Clique com o botão direito em um vídeo ou uma música para transmitir.
# { $error } is the reason, from the system.
integrations-shell-failed = Não foi possível adicionar os itens ({ $error })
# Notification titles when a file from Explorer or Finder can't be streamed.
integrations-file-gone-title = Nada para transmitir
integrations-file-gone = Esse arquivo não está mais lá.
integrations-share-failed = Não foi possível iniciar a transmissão
# { $name } is a file name.
integrations-share-file-failed = Não foi possível transmitir { $name }

## Updates: the button in the status bar.

update-restart = Reiniciar para atualizar
# { $version } is a version such as "0.5.0".
update-ready-tip = A versão { $version } está pronta: reinicie para instalar
update-available = Versão { $version } disponível
update-available-tip = Abrir a página da versão

## The share dialog: the picture in either shape, then save and copy.

# Dialog title.
picture-title = Compartilhe sua velocidade
# The two shapes of the picture, as on social apps.
picture-story = Story
picture-square = Quadrado
# Shown in place of the picture while it is drawn.
picture-making = Criando a imagem
picture-note = Salva na sua pasta Imagens e copiada, pronta para colar em um post.
# Button.
picture-save = Salvar e copiar
# Button.
picture-cancel = Cancelar
# A phone sharing its mobile data with the computer (by USB, Bluetooth or a hotspot), whatever
# the computer calls the connection.
speed-net-phone = Celular (dados móveis)

## The speed test picture people post (Story and Square). Keep each line short: it sits in a
## narrow centred column.

# The chip near the top of the picture.
card-speed-test = Teste de velocidade
# Above the big figure when every network was measured together.
card-all-networks = Todas as redes juntas
# Network names on the picture.
card-net-wifi = Wi-Fi
card-net-ethernet = Ethernet
card-net-phone = Dados móveis
card-net-other = Rede
# A second network of the same kind: { $name } is one of the names above, { $number } is 2, 3...
card-net-numbered = { $name } { $number }
# The row for every network at once.
card-together = Todas juntas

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
ask-placeholder = Digite um comando em inglês, como { $example }
# Tooltip on the orb. { $keys } is the shortcut, such as "Ctrl+K" (or "⌘K" on a Mac).
ask-orb-tip = Clique para falar  { $keys }
# Shown beside the orb while the microphone is on.
ask-listening = Ouvindo
# Shown beside the orb while spoken words are turned into text.
ask-thinking = Processando

## The suggestions under the field. Each row is a command that runs when clicked or
## when Enter is pressed. { $name } is a download's name, shortened, such as
## "ubuntu-24.04.1-desktop-amd64".

ask-cmd-pause-all = Pausar tudo
ask-cmd-resume-all = Retomar tudo
ask-cmd-pause = Pausar { $name }
ask-cmd-resume = Retomar { $name }
ask-cmd-cancel = Cancelar { $name }
ask-cmd-finish-one = Quando { $name } vai terminar
ask-cmd-finish-all = Quando tudo vai terminar
ask-cmd-left = O que falta
ask-cmd-download-copied = Baixar o que eu copiei
ask-cmd-stream = Transmitir { $name } para a TV
ask-cmd-pick-stream = Escolher o que assistir na TV ou no celular
ask-cmd-show-in-folder = Mostrar { $name } na pasta
ask-cmd-open-folder = Abrir a pasta de downloads
# { $speed } is a speed such as "2 MB/s".
ask-cmd-limit = Limitar a velocidade a { $speed }
ask-cmd-no-limit = Remover o limite de velocidade
ask-cmd-only-wifi = Usar só o Wi-Fi
ask-cmd-every-network = Usar todas as redes
ask-cmd-help = O que eu posso dizer
# Stands in for a download's name when that download is no longer on the list.
ask-that-download = esse download
# When nothing fits what was typed, and a reply above already gives a hint.
ask-no-fit = Nenhum comando corresponde
# When nothing fits what was typed. { $first } and { $second } are commands the user
# types: "pause all" and "what is left".
ask-no-fit-try = Nenhum comando corresponde. Tente "{ $first }" ou "{ $second }"

## Replies when the words did not make a command.

# { $words } are the words that named a download, such as "spaceship movie".
ask-no-such-download = Nenhum download chamado "{ $words }" na lista
# { $example } is a command the user types: "limit to 2 MB/s".
ask-say-a-speed = Diga também uma velocidade, como "{ $example }"
# { $example } is a command the user types: "cancel the movie".
ask-say-which = Diga qual cancelar, como "{ $example }"
# { $first } and { $second } are commands the user types: "pause all" and "what is left".
ask-not-sure = Não entendi o que fazer. Tente "{ $first }" ou "{ $second }"

## Replies after a command ran. { $name } is a download's name, shortened, such as
## "Big_Buck_Bunny_1080p".

ask-gone = Esse download não está mais na lista
ask-nothing-downloading = Nada sendo baixado
ask-paused-count =
    { $count ->
        [one] { $count } download pausado
       *[other] { $count } downloads pausados
    }
ask-nothing-paused = Nada pausado
ask-resumed-count =
    { $count ->
        [one] { $count } download retomado
       *[other] { $count } downloads retomados
    }
ask-already-done = { $name } já foi concluído
ask-already-paused = { $name } já está pausado
ask-already-downloading = { $name } já está baixando
ask-paused-one = { $name } pausado
ask-resumed-one = { $name } retomado
# Cancel was asked for a download that has finished.
ask-cancel-done = { $name } já foi concluído. Você pode removê-lo pelo menu dele
ask-cancelled = { $name } cancelado
ask-finish-done = { $name } foi concluído
# { $time } is a time from "About a time" below, such as "5 minutes" or "2 h 2 min".
ask-finish-in = { $name } termina em cerca de { $time }
# { $size } is a size such as "600 MB".
ask-finish-paused-left = { $name } está pausado, faltando { $size }
ask-finish-paused = { $name } está pausado
# { $reason } is why the download stopped, from the download itself, such as "timed out".
ask-finish-failed = { $name } parou: { $reason }
ask-finish-queued = { $name } está esperando a vez
ask-finish-starting = { $name } está começando, ainda sem previsão
# { $time } is a time from "About a time" below.
ask-all-finish-in = Tudo termina em cerca de { $time }
ask-all-no-time =
    { $count ->
        [one] { $count } download em andamento, ainda sem previsão
       *[other] { $count } downloads em andamento, ainda sem previsão
    }
ask-nothing-left = Nada faltando. Tudo concluído
# What is left. { $size } is a size such as "1.2 GB"; { $time } a time from "About a time" below.
ask-left =
    { $count ->
        [one] Falta { $count } download
       *[other] Faltam { $count } downloads
    }
ask-left-size =
    { $count ->
        [one] Falta { $count } download, { $size } para baixar
       *[other] Faltam { $count } downloads, { $size } para baixar
    }
ask-left-time =
    { $count ->
        [one] Falta { $count } download, cerca de { $time }
       *[other] Faltam { $count } downloads, cerca de { $time }
    }
ask-left-size-time =
    { $count ->
        [one] Falta { $count } download, { $size } para baixar, cerca de { $time }
       *[other] Faltam { $count } downloads, { $size } para baixar, cerca de { $time }
    }
ask-no-link = Nenhum link de download na área de transferência
ask-bad-link = Não é possível baixar esse link
ask-started-count =
    { $count ->
        [one] { $count } download iniciado
       *[other] { $count } downloads iniciados
    }
ask-still-downloading = { $name } ainda está baixando
ask-cant-play = { $name } não pode ser reproduzido na TV
ask-streaming = Transmitindo { $name }
ask-nothing-to-watch = Nada concluído para assistir ainda
ask-pick-watch = Escolha o que assistir
# The download's file was shown in its folder.
ask-showing = Mostrando { $name }
ask-opened-folder = Pasta de downloads aberta
# { $speed } is a speed such as "2 MB/s".
ask-limit-set = Limite de velocidade: { $speed }
ask-limit-off = Sem limite de velocidade
ask-no-wifi = Nenhuma rede Wi-Fi neste computador
ask-only-wifi-done = Usando só o Wi-Fi
# Every network was turned on, and the computer has only one.
ask-one-network = Usando sua única rede
# Every network was turned on. { $count } is 2 or more.
ask-all-networks =
    { $count ->
       *[other] Usando todas as { $count } redes
    }
# Reply to "what can I say". { $first }, { $second } and { $third } are commands the user
# types: "pause all", "what is left" and "stream the movie to the TV".
ask-help = Tente "{ $first }", "{ $second }" ou "{ $third }"

## About a time: how long until something finishes, rounded the way people say it.
## Used inside "finishes in about { $time }" and "about { $time }".

# Less than a minute.
ask-about-a-minute = um minuto
ask-about-minutes =
    { $count ->
        [one] { $count } minuto
       *[other] { $count } minutos
    }

## Voice: what was heard, and the microphone.

# Nothing was heard.
ask-heard-nothing = Não entendi. Clique na esfera e fale
# Words were heard but no command in them.
ask-heard-no-command = Não entendi nenhum comando
# A spoken cancel waits for Enter, in case a name was misheard. { $key } is the Enter
# key's name; { $name } is the download's name, in lower case, such as "big_buck_bunny_1080p".
ask-confirm-cancel = Pressione { $key } para cancelar { $name }
ask-mic-off = O acesso ao microfone está desativado para o Rustium nas configurações do sistema
ask-no-mic = Nenhum microfone encontrado
# { $error } is the reason, from the system, in English.
ask-hear-failed = Não foi possível ouvir: { $error }
ask-voice-busy = O modelo de voz está ocupado
ask-voice-load-failed = Não foi possível carregar o modelo de voz

## Voice: the card that offers it, and the line at the foot of the bar.
## { $size } is the voice model's size, such as "29 MB". Moonshine Tiny, MIT and
## sherpa-onnx are names; keep them.

# Title of the card that offers voice.
ask-offer-title = Fale com o Rustium
ask-offer-text = A voz funciona neste computador. O Rustium baixa uma única vez um pequeno modelo de fala em inglês ({ $size }, Moonshine Tiny, licença MIT) do projeto sherpa-onnx no GitHub, verifica o modelo e o guarda na própria pasta. O que você diz nunca é salvo nem enviado para lugar nenhum.
# Button. Two spaces before the size.
ask-offer-turn-on = Ativar voz  { $size }
# The same button after fetching failed. Two spaces before the size.
ask-offer-retry = Tentar de novo  { $size }
# Tooltip on that button.
ask-offer-turn-on-tip = Baixar o modelo de voz uma única vez
# Button that closes the card.
ask-offer-not-now = Agora não
# Tooltip on Not now. { $key } is the Esc key's name. Two spaces before it.
ask-offer-not-now-tip = Continuar digitando comandos  { $key } fecha a barra
# Link at the foot of the bar. Two spaces before the size.
ask-voice-on = Ativar voz  { $size }, fica neste computador
# Tooltip on that link.
ask-voice-on-tip = Fale seus comandos, sem internet
# Foot of the bar when voice is on. { $keys } is the shortcut, such as "Ctrl+K".
ask-voice-how = Clique na esfera ou pressione { $keys } para falar
ask-voice-stop = Clique na esfera de novo quando terminar
# Link at the foot of the bar.
ask-voice-off = Desativar voz
# Tooltip on that link.
ask-voice-off-tip = Excluir o modelo de voz
# While the voice model downloads. { $percent } is a whole number from 0 to 100.
# Two spaces before it.
ask-voice-getting = Baixando o modelo de voz  { $percent }%
ask-voice-checking = Verificando o modelo de voz
# Beside the orb once the voice model is in place.
ask-voice-ready = A voz está pronta. Clique na esfera e fale
# After Turn voice off.
ask-voice-removed = Voz desativada. O modelo foi excluído

## Key hints at the foot of the bar.

# { $keys } is the up and down arrows.
ask-keys-choose = { $keys } escolher
# { $key } is the Enter key's name.
ask-keys-run = { $key } executar
# { $key } is the Esc key's name.
ask-keys-close = { $key } fechar
ask-keys-cancel = { $key } cancelar

## Fetching the voice model went wrong. Shown beside the orb.
## { $error } is the reason, from the system or the network, in English.

ask-model-no-folder = Nenhuma pasta de dados
ask-model-folder-failed = Não foi possível criar a pasta de voz: { $error }
ask-model-start-failed = Não foi possível iniciar o download: { $error }
ask-model-unreachable = Não foi possível acessar o GitHub: { $error }
ask-model-save-failed = Não foi possível salvar o modelo de voz: { $error }
ask-model-stopped = O download parou: { $error }
ask-model-too-big = O arquivo era maior do que o modelo de voz deveria ser
ask-model-bad-fingerprint = O arquivo não correspondeu à impressão digital do modelo de voz, então foi descartado
ask-model-unpack-failed = Não foi possível descompactar o modelo de voz: { $error }
ask-model-open-failed = Não foi possível abrir o modelo de voz: { $error }
ask-model-read-failed = Não foi possível ler o modelo de voz: { $error }
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-wrong-size = { $file } no modelo de voz tem o tamanho errado
# { $file } is a file name inside the voice model, such as "tokens.txt".
ask-model-file-fingerprint = { $file } no modelo de voz não correspondeu à impressão digital
ask-model-missing-file = Faltava um arquivo no modelo de voz
ask-model-place-failed = Não foi possível colocar o modelo de voz no lugar: { $error }

## A browser's link to the app (Settings > Browser). { $browser } is a browser's name, such as
## Chrome.

handoff-state-connected = Conectado
handoff-state-add = Adicione a extensão
handoff-state-repair = Precisa de reparo
handoff-detail-cant-reach = O { $browser } não consegue acessar o Rustium Downloader: { $why }.
handoff-detail-version = Extensão { $version }, último contato { $ago }.
handoff-detail-heard = Último contato { $ago }.
handoff-detail-still-added = Último contato { $ago }. A extensão ainda está no { $browser }?
handoff-detail-ready = O Rustium Downloader está pronto para o { $browser }. Adicione a extensão para terminar.
handoff-ago-now = agora mesmo
handoff-ago-minutes =
    { $count ->
        [one] há { $count } minuto
       *[other] há { $count } minutos
    }
handoff-ago-hours =
    { $count ->
        [one] há { $count } hora
       *[other] há { $count } horas
    }
handoff-ago-days =
    { $count ->
        [one] há { $count } dia
       *[other] há { $count } dias
    }

## Your phone: the title bar's Phone menu and the screen that pairs a phone. The phone app's
## own words are Settings and Your computer: use the phone app's words in your language.

phone-menu-title = Seu celular
phone-menu-line = Envie links do seu celular para este computador e acompanhe os downloads.
phone-none = Nenhum celular pareado ainda.
# Buttons. "Pair another phone" shows once a phone is paired.
phone-pair = Parear um celular
phone-pair-another = Parear outro celular
phone-pair-tip = Mostrar um código para escanear com o celular
phone-remove = Remover
phone-remove-tip = Remover este celular. Para enviar links de novo, é preciso pareá-lo outra vez.
phone-where = No celular: Rustium Downloader, Configurações, Seu computador.
# Under a paired phone's name: when it last sent or asked for anything.
phone-used-now = Último uso: agora mesmo
phone-used-minutes =
    { $count ->
        [one] Último uso: há { $count } minuto
       *[other] Último uso: há { $count } minutos
    }
phone-used-hours =
    { $count ->
        [one] Último uso: há { $count } hora
       *[other] Último uso: há { $count } horas
    }
phone-used-days =
    { $count ->
        [one] Último uso: ontem
       *[other] Último uso: há { $count } dias
    }
# The pairing screen.
phone-pair-title = Pareie seu celular
phone-pair-scan = Abra o Rustium Downloader no celular, depois Configurações, Seu computador, e escaneie este código. A câmera do celular também funciona.
phone-pair-once = O código vale uma vez, por 10 minutos. O celular e este computador precisam estar no mesmo Wi-Fi.
# A tick box on the pairing screen, unticked for each new code.
phone-remember = Lembrar este celular
phone-remember-line = Caso contrário, este computador esquece o celular quando o Rustium Downloader é fechado.
# Under a phone paired without that tick.
phone-session = Esquecido quando o Rustium Downloader é fechado
# Under the pairing screen: the link is plain, so it is for a network you trust.
phone-trust = Para uma rede doméstica de confiança: a conexão no seu próprio Wi-Fi não é criptografada.
# { $phone } is the phone's name, such as "Pixel 9".
phone-paired = Pareado com { $phone }
phone-paired-line = Os links que você enviar dele começam a baixar aqui.
# A note when a link arrives from a phone. { $phone } is the phone's name.
phone-from = De { $phone }
phone-no-network = Este computador não está em uma rede doméstica. Conecte-o ao mesmo Wi-Fi do seu celular.
# { $error } is the computer's own reason, in English.
phone-link-failed = Não foi possível iniciar a conexão para celulares: { $error }
phone-no-data-folder = O Rustium Downloader não consegue encontrar a pasta de dados.
