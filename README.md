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

Kroivo 2.0 обрабатывает файлы и целые папки, поддерживает очередь, пароль и восстановление одной утраченной части. Вкладка «Собрать» читает папки старых версий Kroivo и Splitly. Приложение не загружает файлы в облако.

Нажмите логотип Kroivo, чтобы открыть страницу разработчика, профиль GitHub и лицензию. Кнопка с часами открывает историю. Язык и тему можно менять на верхней панели.

## Установка

- **macOS 12+**. Распакуйте `Kroivo-macOS.zip` и откройте `Kroivo.app`. Один пакет подходит для Apple Silicon и Intel. Сборка подписана локально без нотарификации Apple.
- **Windows x64**. Распакуйте `Kroivo-Windows-x64.zip` и откройте `Kroivo.exe`. Оставьте `WebView2Loader.dll` рядом с программой. Для интерфейса нужен Microsoft Edge WebView2 Runtime.

## Обновления

Начиная с версии 1.3.0 Kroivo при запуске проверяет последний стабильный релиз на GitHub. Если доступна новая версия, нажмите **Скачать и установить**. Kroivo скачает архив для вашей системы, сверит размер и SHA-256 с данными GitHub, заменит приложение и перезапустится. Пока вы работаете с файлом, предложение обновиться скрыто. Крестик закрывает его до следующего запуска.

Для автоматической установки оставьте исходные имена файлов и поместите приложение в папку, где можно записывать файлы. На Windows для замены файлов после выхода используется Windows PowerShell. Если подготовить замену не удалось, Kroivo попробует сохранить архив в «Загрузки» для ручной установки. Проверка обновлений не передаёт ваши файлы и их имена. Разделять и собирать файлы можно без интернета.

## Передача файла

1. На вкладке **Разделить** выберите файлы или папку. Несколько файлов попадут в очередь. У каждого будет своя папка с частями. Если нужно сохранить структуру каталогов, выберите их общую папку. Пустые каталоги и файлы внутри неё сохранятся.
2. Выберите максимальный размер (от 1 МБ до 50 ГБ, десятичные единицы) или пункт **По количеству**. Для 120 ГБ и трёх частей получится по 40 ГБ. Разница между частями составит не больше одного байта до шифрования. Ограничение по количеству и лимит размера работают отдельно. Kroivo запомнит последний использованный режим.
3. При необходимости откройте **Пароль и восстановление**. Для результата выберите диск с местом под копию. Сохраняйте части вне исходной папки. Для FAT32 выбирайте части меньше 4 ГБ, а для восстановления большого файла используйте другой формат диска.
4. Запустите обработку. После завершения нажмите **Открыть папку**. Передайте все файлы готового комплекта, включая `kroivo.json`. Кнопка **Скопировать инструкцию** подготовит текст для получателя без пароля.
5. Для сборки перетащите в окно папку, одну из её частей, файл `kroivo.json` или ZIP с одним комплектом. Соседние части должны быть скачаны. ZIP с обычным хранением или Deflate читается напрямую. По умолчанию результат сохраняется рядом с архивом или внутри папки с частями.

### Проверка и восстановление

Полоса показывает до 24 частей. При выборе комплекта Kroivo сверяет наличие и размеры файлов. Красным отмечены проблемы. После повторной загрузки нужного файла нажмите **Обновить**. Для новых комплектов при сборке проверяется SHA-256 каждой части. Для старых комплектов без отдельных контрольных сумм проверяется общий SHA-256.

**Резервная часть** создаёт `recovery.bin` размером с самую большую часть. Если потеряна или испорчена ровно одна часть, Kroivo восстановит её во временном файле, проверит и использует при сборке. Приложение не изменяет скачанный комплект. При расчёте места предусмотрена временная копия одной части. При потере двух частей или самого манифеста резерв не поможет.

**Шифрование** защищает содержимое файлов. Имя исходного файла или корневой папки и размеры остаются видны. Пароль нужно передать отдельно. При его утрате восстановить зашифрованные данные через Kroivo нельзя. Используются AES-256-GCM с отдельными случайными nonce для блоков до 4 МиБ и PBKDF2-HMAC-SHA256 с 600 000 итераций и случайной солью. Размер части в режиме ограничения по объёму учитывает служебные данные шифрования.

Для целых папок, зашифрованных комплектов и восстановления утраченной части получателю нужен **Kroivo 2**. Для обычных файлов можно использовать прилагаемые скрипты после распаковки ZIP. Запускайте только доверенные скрипты. Не переименовывайте части. Недопустимые в Windows символы в имени отдельного файла заменяются, длинные имена сокращаются с сохранением обычных расширений. При упаковке папок ссылки и несовместимые пути отклоняются. Права доступа и расширенные атрибуты не переносятся.

### Пауза и история

Пауза останавливает запись на границе блока. Если закрыть окно во время разделения и подтвердить сохранение, текущее задание и оставшиеся элементы очереди можно продолжить через историю после перезапуска. Оставьте исходники и записанные части на месте. Понадобится снова ввести пароль. Kroivo сверит готовые блоки с оригиналом и продолжит запись. При сборке пауза работает до закрытия приложения.

Имена, пути и время последних 20 успешных операций сохраняются локально. **Очистить историю** удаляет записи. **Убрать запись** скрывает незавершённое задание и оставляет записанные данные на диске. Пароли в историю и файлы заданий не попадают.

## Настройки

Нажмите кнопку с ползунками рядом с переключателем темы. Kroivo запомнит выбранные параметры.

- **Оформление** может следовать системной теме. Доступны светлая и тёмная темы, русский и английский языки.
- **Уведомления и запрет сна** включены по умолчанию. Отображение уведомлений зависит от настроек системы. Прогресс и оставшееся время относятся к текущему этапу обработки файла.

- **Запас места на диске** можно задать в 1, 5, 10 или 20 ГБ. По умолчанию запас равен нулю. После выбора файла или папки Kroivo покажет, сколько места нужно с учётом запаса и сколько свободно. Кнопка со стрелкой обновляет расчёт. Перед записью Kroivo повторит проверку и остановится, если места мало. Если диск не сообщает объём свободного места, продолжить можно только с нулевым запасом. Расчёт приблизительный, другие программы могут занять место во время записи.
- **Открывать папку с результатом** после разделения или сборки. По умолчанию папка открывается по кнопке.
- **Проверять записанные части**. Kroivo повторно прочитает их и сравнит SHA-256 с исходными данными. Это дополнительный проход по всему файлу, по умолчанию он выключен. При сборке проверка обязательна.
- **Добавлять скрипты сборки** для Windows и macOS вместе с инструкцией. Если отключить эту настройку, скрипты и инструкция не записываются. Для сборки понадобится Kroivo.

**Оригинал в корзину после проверки** доступен при новом разделении одного файла. Для папок, очереди и возобновлённых заданий эта опция отключена. Перед стартом Kroivo запросит подтверждение. Программа сначала запишет и проверит все части, поэтому для них всё равно потребуется место под полную копию. При отмене или ошибке проверки оригинал останется на месте. Если корзина недоступна, Kroivo покажет предупреждение и сохранит готовые части. Перенос в корзину сам по себе может не освободить место на диске.

## Сборка из исходников

Нужны Rust 1.91 или новее и инструменты сборки для целевой системы. Интерфейс встроен в бинарный файл через Wry и Tao, отдельный сервер и Node.js не требуются.

- Для запуска из исходников выполните `cargo run --release --locked`.
- На Mac с Xcode Command Line Tools выполните `bash packaging/mac.sh`. Для универсального пакета на Apple Silicon добавьте цель `x86_64-apple-darwin` и выполните `bash packaging/mac.sh universal`.
- На Windows с MSVC и Windows SDK выполните `cargo build --release --locked`. Вариант для настроенной цепочки MinGW x64 с Bash и zip собирается командой `bash packaging/windows.sh`.
- Тесты запускаются командой `cargo test --release --locked`. На Mac после сборки ZIP и при доступном `pwsh` выполните `cargo test --release --locked -- --include-ignored`, чтобы проверить также установку, откат и Windows-скрипт сборки файлов.

Для проверки интерфейса установите Playwright с WebKit и Chromium и выполните `node tests/ui.cjs`. Скрипты упаковки поддерживают переменную `DIST_DIR`, по умолчанию это `dist`.

Для выпуска укажите одинаковую версию в `Cargo.toml` и `packaging/Info.plist`, обновите `Cargo.lock` и увеличьте `CFBundleVersion`. В стабильный GitHub Release с тегом вида `v2.0.0` вложите `Kroivo-macOS.zip` и `Kroivo-Windows-x64.zip` из скриптов упаковки. Рядом с бинарными архивами разместите соответствующий им исходный код, включая изменения и скрипты сборки, и укажите ссылку на него в описании релиза. Обновление предлагается только для архива с SHA-256 в метаданных GitHub.

## Автор и лицензия

Автор Kroivo — [DimonFalkon](https://github.com/DimonFalkon). Проект распространяется по [GNU GPL версии 3](LICENSE) (только версия 3, `GPL-3.0-only`). Дополнительное условие [NOTICE](NOTICE) по разделу 7(b) требует при распространении сохранять указание авторства в соответствующем материале или в юридических уведомлениях программы.

> Kroivo by DimonFalkon (https://github.com/DimonFalkon)

При распространении изменённой версии отметьте изменения и их даты и передайте получателям лицензию и уведомления. При распространении сборок предоставьте получателям доступ к соответствующему исходному коду согласно разделу 6 GPLv3. Простая обработка файлов в Kroivo не меняет их лицензию.

## English

Download the [universal macOS app](https://github.com/DimonFalkon/Kroivo/releases/latest/download/Kroivo-macOS.zip) or the [Windows x64 bundle](https://github.com/DimonFalkon/Kroivo/releases/latest/download/Kroivo-Windows-x64.zip). Extract the archive first. On Windows, keep WebView2Loader.dll next to the executable. Click **RU** to switch to English. The sun or moon button changes the theme.

Starting with 1.3.0, Kroivo checks GitHub Releases at startup. Click **Download and install** to verify the archive against GitHub’s SHA-256 digest, update and restart. Keep the original file names in a writable folder. If Kroivo cannot prepare the update, it tries to save the ZIP in Downloads for manual installation. You can still split and join files offline.

Choose **Split** and drop a file, folder or batch. Set a maximum size or an exact count of balanced parts. The default is 49 decimal GB. The last used setting is remembered. Choose a destination outside the source folder. After processing, copy the instructions and share each complete output folder.

**Pause** works during transfers. Close the window while splitting and confirm to save the current job and remaining queue. Resume from the clock menu with the original files and parts in place. Existing blocks are checked again. The last 20 successful operations are stored locally. Clearing history leaves your files in place.

Drop a folder, part, manifest or ZIP containing one set into Kroivo to join. Stored and Deflate ZIPs can be read directly. Missing and incomplete files are identified before writing. New sets include SHA-256 for each part. Older sets still use the overall digest.

**Password and recovery** can encrypt contents or add one recovery file as large as the biggest part. Keep the manifest. Kroivo 2 can recover a single missing or damaged part during assembly. Encrypted sets expose the outer name and sizes. Send the password separately. It is never saved in job history and cannot be reset. Folder sets, encrypted files and recovery require Kroivo 2. For ordinary files, included scripts can join an extracted set without installation. Run scripts only from trusted sources.

Click the Kroivo logo for the developer page and license. Settings include system appearance, notifications and keeping the computer awake during transfers.

### Settings

Click the sliders next to the theme button. Kroivo remembers the free space reserve (none, 1, 5, 10 or 20 GB), whether to open the output folder automatically, verify parts after splitting, and include join scripts and instructions. Scripts, notifications and keeping the computer awake are enabled by default. Without them, the recipient needs Kroivo.

The destination shows estimated space required including the reserve, available space and any shortfall. Refresh the estimate with the arrow button. Kroivo checks again before writing. If the drive cannot report free space, only a zero reserve allows starting.

**Move original to Trash after verification** is off by default and available only for new single-file splits. Kroivo asks for confirmation and reads all written parts back to verify SHA-256 first. Allow space for a full copy. Cancelling or failing verification leaves the original in place. If the Trash is unavailable, Kroivo warns you and keeps the verified parts. Moving a file to Trash may not free space immediately.

### Author and license

Copyright © 2026 [DimonFalkon](https://github.com/DimonFalkon). Kroivo is licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`). The additional term in [NOTICE](NOTICE) under section 7(b) requires preservation of the author attribution in the covered material or in the appropriate legal notices of a work containing it.

When conveying modified versions, mark changes and dates and include the license and notices. Make corresponding source available to recipients of binary distributions under section 6 of GPLv3. Using Kroivo to process a file does not by itself change the file’s license.
