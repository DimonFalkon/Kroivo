Kroivo  /  Как собрать файл

Скачайте всю папку на локальный диск. Распакуйте ZIP, если он есть.
Оставьте все part-*.bin и kroivo.json вместе. Понадобится свободное место
под полный файл. Для файлов больше 4 ГБ используйте диск без ограничения FAT32.

В Kroivo выберите «Собрать» и укажите эту папку.
Без приложения запустите скрипт из доверенного источника.
  Windows 10/11 — дважды нажмите Join-Windows.cmd.
  macOS 12+ — дважды нажмите Join-macOS.command.
  Если после загрузки на Mac потерялось право запуска, откройте Терминал,
  введите /bin/bash и пробел, перетащите туда Join-macOS.command и нажмите Enter.

Скрипт сохранит результат в этой же папке. Дождитесь сообщения SHA-256 OK.
При ошибке проверьте, все ли части скачаны. Существующий файл не заменяется.

Kroivo  /  How to join

Download the whole folder to a local drive. Extract the ZIP first if needed.
Keep all part-*.bin files and kroivo.json together. Make sure the full file
will fit on the drive. Avoid FAT32 for files over 4 GB.

Open the Join tab in Kroivo and select this folder.
Or run a script from a trusted source without installing the app.
  Windows 10/11 — double-click Join-Windows.cmd.
  macOS 12+ — double-click Join-macOS.command.
  If execute permission was lost in transit, open Terminal, type /bin/bash
  followed by a space, drag Join-macOS.command into Terminal and press Return.

The script saves the file here. Wait for SHA-256 OK. If it fails, check
that every part has finished downloading. Existing files are never replaced.
