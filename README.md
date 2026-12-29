<p align="center"><img width="112" alt="" src="packaging/Kroivo.png"></p>
<h1 align="center">Kroivo</h1>
<p align="center">Разделение и сборка больших файлов на macOS и Windows<br>Split and rejoin large files locally on your Mac or PC</p>
<p align="center">
  <a href="https://github.com/DimonFalkon/Kroivo/releases/latest/download/Kroivo-macOS.zip"><b>Скачать для macOS</b></a> ·
  <a href="https://github.com/DimonFalkon/Kroivo/releases/latest/download/Kroivo-Windows-x64.zip"><b>Скачать для Windows x64</b></a> ·
  <a href="#english">English</a>
</p>

<p align="center">
  <img src="packaging/preview.png" width="49%" alt="Светлая тема Kroivo">
  <img src="packaging/preview-dark.png" width="49%" alt="Тёмная тема Kroivo">
</p>

Видеофайл на 120 ГБ можно передать через облако с лимитом 50 ГБ на файл. Kroivo разделит его на три части по 49, 49 и 22 ГБ. Получателю достаточно скачать папку и запустить скрипт для своей системы.

Перетащите файл в окно, чтобы увидеть количество частей и размер остатка. Если частей от 2 до 24, Kroivo покажет их пропорции на полосе под именем файла. Наведите указатель на отрезок, чтобы увидеть его размер.

Приложение работает локально. Кнопка с солнцем или луной меняет тему. Нажмите RU или EN, чтобы сменить язык. Kroivo запомнит обе настройки.

## Установка

- **macOS 12+**. Распакуйте `Kroivo-macOS.zip` и откройте `Kroivo.app`. Один пакет подходит для Apple Silicon и Intel. Сборка подписана локально без нотарификации Apple.
- **Windows x64**. Распакуйте `Kroivo-Windows-x64.zip` и откройте `Kroivo.exe`. Оставьте `WebView2Loader.dll` рядом с программой. Для интерфейса нужен Microsoft Edge WebView2 Runtime.

## Обновления

Начиная с версии 1.3.0 Kroivo при запуске проверяет последний стабильный релиз на GitHub. Если доступна новая версия, нажмите **Скачать и установить**. Kroivo скачает архив для вашей системы, сверит размер и SHA-256 с данными GitHub, заменит приложение и перезапустится. Пока вы работаете с файлом, предложение обновиться скрыто. Крестик закрывает его до следующего запуска.

Для автоматической установки оставьте исходные имена файлов и поместите приложение в папку, где можно записывать файлы. На Windows для замены файлов после выхода используется Windows PowerShell. Если подготовить замену не удалось, Kroivo попробует сохранить архив в «Загрузки» для ручной установки. Проверка обновлений не передаёт ваши файлы и их имена. Разделять и собирать файлы можно без интернета.

## Передача файла

1. На вкладке **Разделить** выберите файл. Для лимита в 50 ГБ оставьте 49 ГБ на часть. Можно задать размер вручную от 1 МБ до 50 ГБ. Программа использует десятичные единицы.
2. Выберите диск с достаточным местом для копии и нажмите **Разделить файл**. Если места на основном диске мало, выбирайте внешний накопитель. Для FAT32 выбирайте части меньше 4 ГБ, а для восстановления большого файла используйте другой формат диска.
3. После завершения нажмите **Открыть папку** и загрузите папку целиком на Яндекс Диск. Если файл меньше выбранного размера, получится одна часть.
4. Получателю нужно скачать всю папку и распаковать её, если она в ZIP. Затем в Kroivo выберите **Собрать** и укажите эту папку. По умолчанию для сборки без приложения в папке есть `Join-Windows.cmd`, `Join-macOS.command` и инструкция `README.txt` на русском и английском. Запускайте только доверенные скрипты.

Имя, длина, количество частей, их максимальный размер и SHA-256 исходных данных хранятся в `kroivo.json`. Файлы `part-000001.bin`, `part-000002.bin` и следующие содержат байты исходного файла в порядке нумерации. Не переименовывайте их. При восстановлении программа проверяет SHA-256 перед сохранением. По умолчанию оригинал и части сохраняются. Недопустимые в Windows символы в имени заменяются, слишком длинные имена сокращаются. Права доступа и расширенные атрибуты не переносятся.

## Настройки

Нажмите кнопку с ползунками рядом с переключателем темы. Kroivo запомнит выбранные параметры.

- **Запас места на диске** можно задать в 1, 5, 10 или 20 ГБ. По умолчанию запас равен нулю. После выбора файла или папки Kroivo покажет, сколько места нужно с учётом запаса и сколько свободно. Кнопка со стрелкой обновляет расчёт. Перед записью Kroivo повторит проверку и остановится, если места мало. Если диск не сообщает объём свободного места, продолжить можно только с нулевым запасом. Расчёт приблизительный, другие программы могут занять место во время записи.
- **Открывать папку с результатом** после разделения или сборки. По умолчанию папка открывается по кнопке.
- **Проверять записанные части**. Kroivo повторно прочитает их и сравнит SHA-256 с исходными данными. Это дополнительный проход по всему файлу, по умолчанию он выключен. При сборке проверка обязательна.
- **Добавлять скрипты сборки** для Windows и macOS вместе с инструкцией. Если отключить эту настройку, в папке останутся только части и `kroivo.json`. Для сборки понадобится Kroivo.

**Оригинал в корзину после проверки** включается отдельно для каждого файла рядом с кнопкой **Разделить файл**. Перед стартом Kroivo запросит подтверждение. Программа сначала запишет и проверит все части, поэтому для них всё равно потребуется место под полную копию. При отмене или ошибке проверки оригинал останется на месте. Если корзина недоступна, Kroivo покажет предупреждение и сохранит готовые части. Перенос в корзину сам по себе может не освободить место на диске.

## Сборка из исходников

Нужны Rust 1.91 или новее и инструменты сборки для целевой системы. Интерфейс встроен в бинарный файл через Wry и Tao, отдельный сервер и Node.js не требуются.

- Для запуска из исходников выполните `cargo run --release --locked`.
- На Mac с Xcode Command Line Tools выполните `bash packaging/mac.sh`. Для универсального пакета на Apple Silicon добавьте цель `x86_64-apple-darwin` и выполните `bash packaging/mac.sh universal`.
- На Windows с MSVC и Windows SDK выполните `cargo build --release --locked`. Вариант для настроенной цепочки MinGW x64 с Bash и zip собирается командой `bash packaging/windows.sh`.
- Тесты запускаются командой `cargo test --release --locked`. На Mac после сборки ZIP и при доступном `pwsh` выполните `cargo test --release --locked -- --include-ignored`, чтобы проверить также установку, откат и Windows-скрипт сборки файлов.

Для выпуска укажите одинаковую версию в `Cargo.toml` и `packaging/Info.plist`, обновите `Cargo.lock` и увеличьте `CFBundleVersion`. В стабильный GitHub Release с тегом вида `v1.3.0` вложите `Kroivo-macOS.zip` и `Kroivo-Windows-x64.zip` из скриптов упаковки. Обновление предлагается только для архива с SHA-256 в метаданных GitHub.

## English

Download the [universal macOS app](https://github.com/DimonFalkon/Kroivo/releases/latest/download/Kroivo-macOS.zip) or the [Windows x64 bundle](https://github.com/DimonFalkon/Kroivo/releases/latest/download/Kroivo-Windows-x64.zip). Extract the archive first. On Windows, keep WebView2Loader.dll next to the executable. Click **RU** to switch to English. The sun or moon button changes the theme.

Starting with 1.3.0, Kroivo checks GitHub Releases at startup. Click **Download and install** to verify the archive against GitHub’s SHA-256 digest, update and restart. Keep the original file names in a writable folder. If Kroivo cannot prepare the update, it tries to save the ZIP in Downloads for manual installation. You can still split and join files offline.

Choose **Split**, drop a file, select a maximum part size and a destination, then click **Split file**. Upload the entire output folder to your cloud storage. The default is 49 decimal GB per part. For 2–24 parts, hover over a segment of the preview bar to see its size. To restore, download the whole folder and use **Join** or the Windows or macOS script in the folder. The output is verified against the original SHA-256 digest. The app works locally and never uploads your files.

### Settings

Click the sliders next to the theme button. Kroivo remembers the free space reserve (none, 1, 5, 10 or 20 GB), whether to open the output folder automatically, verify parts after splitting, and include join scripts and instructions. Only the scripts and instructions are enabled by default. Without them, the recipient needs Kroivo.

The destination shows estimated space required including the reserve, available space and any shortfall. Refresh the estimate with the arrow button. Kroivo checks again before writing. If the drive cannot report free space, only a zero reserve allows starting.

**Move original to Trash after verification** is off by default and applies to one split only. Kroivo asks for confirmation and reads all written parts back to verify SHA-256 first. Allow space for a full copy. Cancelling or failing verification leaves the original in place. If the Trash is unavailable, Kroivo warns you and keeps the verified parts. Moving a file to Trash may not free space immediately.
