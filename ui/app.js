// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
"use strict";
const $ = (id) => document.getElementById(id);
const send = (cmd, args = {}) => window.ipc.postMessage(JSON.stringify({ cmd, ...args }));
const strings = {
  about: ["О разработчике", "About the developer"],
  licenseHint: [
    "Kroivo распространяется без гарантий. Вы можете изменять и распространять программу по условиям GPLv3 с сохранением авторства. Полный текст ниже.",
    "Kroivo comes without warranty. You may modify and redistribute it under GPLv3 with attribution. See the full terms below.",
  ],
  aboutText: [
    "Kroivo разделяет и собирает большие файлы на вашем компьютере. Проект доступен на GitHub.",
    "Kroivo splits and joins large files locally on your computer. The project is available on GitHub.",
  ],
  repo: ["Проект на GitHub ↗", "Project on GitHub ↗"],
  appearance: ["Оформление", "Appearance"],
  system: ["Как в системе", "System"],
  notify: ["Уведомлять о завершении и ошибках", "Notify on completion or failure"],
  awake: ["Не давать компьютеру уснуть во время работы", "Keep computer awake during transfers"],
  recent: ["История и продолжение", "History and resume"],
  resumeHint: ["Продолжить прерванное разделение", "Resume interrupted split"],
  erase: ["Очистить историю", "Clear history"],
  forget: ["Убрать запись", "Dismiss"],
  savedData: ["Уже записано", "Written"],
  noHistory: ["Здесь появятся последние операции", "Recent operations will appear here"],
  pickTree: ["Выбрать папку", "Choose folder"],
  pickZip: ["ZIP или часть", "ZIP or part"],
  byCount: ["По количеству", "By count"],
  pieceCount: ["Количество частей", "Number of parts"],
  badCount: [
    "Укажите целое число от 2 до 999 999. Каждая часть должна содержать данные.",
    "Use 2–999,999 whole parts. Each must contain data.",
  ],
  each: ["На часть до", "Up to"],
  protect: ["Пароль и восстановление", "Password and recovery"],
  secret: ["Пароль", "Password"],
  repeat: ["Повторите пароль", "Repeat password"],
  lock: ["Зашифровать содержимое", "Encrypt contents"],
  lockHint: [
    "Для сборки нужны Kroivo и пароль. Имя и размер останутся видны. Пароль восстановить нельзя.",
    "Joining requires Kroivo and your password. Name and size remain visible. Lost passwords cannot be recovered.",
  ],
  weak: ["Минимум 8 символов", "At least 8 characters"],
  different: ["Пароли не совпадают", "Passwords do not match"],
  recovery: ["Добавить резервную часть", "Add recovery part"],
  recoveryHint: [
    "Позволяет восстановить одну потерянную или повреждённую часть в Kroivo.",
    "Kroivo can recover one missing or damaged part.",
  ],
  protected: ["С паролем", "Encrypted"],
  withRecovery: ["С резервом", "Recovery included"],
  ok: ["Готово", "Done"],
  queue: ["Очередь", "Queue"],
  item: ["Файл", "File"],
  queueHint: ["По очереди", "Sequential"],
  total: ["Всего", "Total"],
  pause: ["Пауза", "Pause"],
  paused: ["На паузе", "Paused"],
  resume: ["Продолжить", "Resume"],
  remaining: ["Осталось", "Remaining"],
  checkRecovery: ["Проверяем данные восстановления", "Verifying recovery data"],
  checkingParts: ["Проверяем части", "Checking parts"],
  repairing: ["Восстанавливаем часть", "Recovering part"],
  parity: ["Создаём резервную часть", "Creating recovery part"],
  rescan: ["Обновить", "Refresh"],
  found: ["На месте", "Present"],
  need: ["Проверьте", "Check"],
  repairable: ["Восстановим", "Can recover"],
  repaired: ["Восстановлена часть", "Recovered part"],
  clipboard: ["Скопировать инструкцию", "Copy instructions"],
  copied: ["Скопировано", "Copied"],
  noCopy: ["Не удалось скопировать", "Copy failed"],
  zipDest: ["Рядом с архивом", "Next to the ZIP"],
  scanning: ["Проверяем выбранные файлы…", "Inspecting your selection…"],
  password: [
    "Проверьте пароль и целостность зашифрованных частей.",
    "Check the password and integrity of the encrypted parts.",
  ],
  crypto: ["Не удалось зашифровать данные.", "Could not encrypt data."],
  nested: [
    "Выберите место сохранения вне исходной папки.",
    "Choose a destination outside the source folder.",
  ],
  tree: [
    "В папке есть ссылка, несовместимое имя или слишком много файлов.",
    "Folder contains a link, incompatible name or too many files.",
  ],
  manyZip: [
    "В архиве несколько наборов. Распакуйте и выберите один.",
    "Multiple sets in this ZIP. Extract and select one.",
  ],
  inUse: ["Операция уже выполняется в другом окне.", "This task is running in another window."],
  suspended: ["Сохранено для продолжения", "Saved for later"],
  partError: ["Скачайте заново только эту часть", "Download only this part again"],
  joinedTree: ["Папка собрана", "Folder restored"],
  splitTree: ["Разделить папку", "Split folder"],
  joinTree: ["Собрать папку", "Restore folder"],
  allDone: ["Очередь завершена", "Queue complete"],
  startBatch: ["Запустить очередь", "Start queue"],
  continuation: ["Продолжение с проверкой записанных данных", "Resuming with validation of existing data"],
  scriptsReady: ["Со скриптами сборки", "Includes join scripts"],
  needsApp: ["Для сборки нужен Kroivo 2", "Requires Kroivo 2 to join"],

  light: ["Светлая тема", "Light theme"],
  dark: ["Тёмная тема", "Dark theme"],
  split: ["Разделить", "Split"],
  join: ["Собрать", "Join"],
  splitAction: ["Разделить файл", "Split file"],
  joinAction: ["Собрать файл", "Join file"],
  dropFile: ["Перетащите файлы или папку", "Drop files or a folder"],
  dropFolder: ["Перетащите папку, часть или ZIP", "Drop a folder, part or ZIP"],
  pickFile: ["Выбрать файлы", "Choose files"],
  pickFolder: ["Выбрать папку", "Choose folder"],
  replace: ["Выбрать другой файл", "Choose another file"],
  replaceFolder: ["Выбрать другую папку", "Choose another folder"],
  size: ["Размер части", "Part size"],
  yandex: ["Для Яндекс Диска", "For Yandex Disk"],
  custom: ["Свой размер", "Custom size"],
  gb: ["ГБ", "GB"],
  mb: ["МБ", "MB"],
  kb: ["КБ", "KB"],
  b: ["Б", "B"],
  tb: ["ТБ", "TB"],
  output: ["Куда сохранить", "Save to"],
  beside: ["В новую папку рядом с файлом", "New folder next to the file"],
  inside: ["В папку с частями", "In the parts folder"],
  change: ["Изменить", "Change"],
  verify: ["Проверка целостности", "Integrity check"],
  options: ["Настройки", "Settings"],
  reserve: ["Запас места на диске", "Free space reserve"],
  reserveNote: ["С запасом", "Includes reserve of"],
  reserveHint: ["Сколько оставить свободным после записи", "How much to leave free after writing"],
  noReserve: ["Нет", "None"],
  autoOpen: ["Открывать папку с результатом", "Open the output folder"],
  autoOpenHint: ["После успешного разделения или сборки", "After a successful split or join"],
  whenSplit: ["При разделении", "When splitting"],
  verifyParts: ["Проверять записанные части", "Verify written parts"],
  verifyHint: [
    "Повторное чтение и сверка SHA-256 займут время",
    "Reading the parts back to check SHA-256 takes extra time",
  ],
  forcedHint: ["Обязательно перед переносом в корзину", "Required before moving the original to the Trash"],
  scripts: ["Добавлять скрипты сборки", "Include join scripts"],
  scriptsHint: ["Для Windows и macOS, с инструкцией", "For Windows and macOS, with instructions"],
  noScripts: ["Для сборки получателю понадобится Kroivo", "The recipient will need Kroivo to join the parts"],
  trash: ["Оригинал в корзину после проверки", "Move original to Trash after verification"],
  trashed: ["Оригинал перемещён в корзину", "Original moved to Trash"],
  kept: ["Оригинал не перемещён в корзину.", "Original was not moved to Trash."],
  trashFailed: [
    "Не удалось переместить оригинал в корзину. Проверьте права доступа и размер корзины.",
    "Couldn’t move the original to Trash. Check permissions and Trash capacity.",
  ],
  verifying: ["Проверяем части по SHA-256", "Verifying parts with SHA-256"],
  verifyFailed: [
    "Записанные части не прошли проверку. Оригинал сохранён.",
    "Written parts failed verification. The original was kept.",
  ],
  checking: ["Проверяем место…", "Checking space…"],
  refresh: ["Проверить место заново", "Check space again"],
  required: ["Нужно", "Required"],
  free: ["Свободно", "Free"],
  missing: ["Не хватает", "Short by"],
  spaceUnknown: ["Не удалось проверить место на диске.", "Couldn’t check free space."],
  reserveUnknown: [
    "Запас не проверить. Выберите другой диск или уберите запас.",
    "Can’t verify the reserve. Choose another drive or remove the reserve.",
  ],
  footJoin: ["Понадобятся все части и файл kroivo.json", "Keep all parts and kroivo.json together"],
  local: ["Обработка на этом компьютере", "Processing locally"],
  safe: ["Исходные части сохранены", "Original parts kept"],
  originalKept: ["Оригинал сохранён", "Original file kept"],
  help: ["Как это работает", "How it works"],
  helpSplit: [
    "Перетащите файлы или папку. Выберите размер или количество частей. После разделения отправьте папку целиком. Если закрыть окно во время разделения, продолжить можно через историю.",
    "Drop files or a folder. Select a size or number of parts. Share the entire output folder. Resume interrupted splits from History.",
  ],
  helpJoin: [
    "Откройте папку с частями, отдельную часть или ZIP. При наличии резерва Kroivo восстановит одну повреждённую часть. Для зашифрованных файлов понадобится пароль.",
    "Open the parts folder, any part or a ZIP. A recovery part restores one missing or damaged part. Encrypted files require a password.",
  ],
  helpScripts: [
    "Если в папке есть скрипты, для сборки без приложения запустите Join-Windows.cmd или Join-macOS.command. Используйте только доверенные скрипты.",
    "If scripts are included, you can run Join-Windows.cmd or Join-macOS.command without the app. Only run trusted scripts.",
  ],
  close: ["Закрыть", "Close"],
  available: ["Доступна версия {version}", "Kroivo {version} is available"],
  install: ["Скачать и установить", "Download and install"],
  restart: ["После установки Kroivo перезапустится", "Kroivo will restart after installation"],
  downloading: ["Скачиваем обновление…", "Downloading update…"],
  installing: ["Устанавливаем и перезапускаем Kroivo…", "Installing and restarting Kroivo…"],
  failed: ["Не удалось обновить Kroivo", "Couldn’t update Kroivo"],
  manual: ["Распакуйте ZIP из «Загрузок» вручную", "Extract the ZIP in Downloads manually"],
  retry: ["Повторить", "Retry"],
  clear: ["Убрать из выбора", "Clear selection"],
  presets: ["Вернуться к списку размеров", "Use a preset size"],
  io: ["Ошибка чтения или записи.", "Read or write error."],
  empty: ["Выбран пустой файл.", "The file is empty."],
  chooseFile: ["Выберите обычный файл.", "Choose a regular file."],
  invalid: [
    "В папке нет корректного файла kroivo.json. Выберите папку, созданную Kroivo.",
    "Missing or invalid kroivo.json. Choose a folder created by Kroivo.",
  ],
  single: [
    "Для сборки выберите один комплект. Для разделения можно выбрать несколько файлов.",
    "Join one set at a time. Multiple files can be split together.",
  ],
  directory: ["Папка сохранения недоступна.", "The destination folder is unavailable."],
  space: ["Недостаточно места. Выберите другой диск.", "Not enough free space. Choose another drive."],
  exists: ["Файл уже существует. Выберите другую папку.", "File already exists. Choose another destination."],
  damaged: ["Проверьте наличие и размер части", "Check this part for missing data or incorrect size"],
  checksum: ["SHA-256 не совпадает. Скачайте части заново.", "SHA-256 mismatch. Download the parts again."],
  changed: ["Исходный файл изменился. Выберите его заново.", "The source file changed. Select it again."],
  tooMany: ["Слишком много частей. Увеличьте размер.", "Too many parts. Increase the part size."],
  badSize: ["Укажите размер от 1 МБ до 50 ГБ.", "Enter a size from 1 MB to 50 GB."],
  one: ["Файл поместится в одну часть", "The file fits in one part"],
  cancel: ["Отменить", "Cancel"],
  cancelling: ["Отмена…", "Cancelling…"],
  cancelled: ["Операция отменена", "Operation cancelled"],
  joining: ["Собираем файл", "Joining file"],
  splitting: ["Разделяем файл", "Splitting file"],
  saved: ["Части готовы", "Parts ready"],
  joined: ["Файл собран", "File joined"],
  checked: ["SHA-256 совпадает", "SHA-256 verified"],
  open: ["Открыть папку", "Open folder"],
  again: ["Начать заново", "Start over"],
  part: ["Часть", "Part"],
  perSec: ["/с", "/s"],
  renamed: ["Имя при сборке", "Restored name"],
};
let en = document.documentElement.lang === "en",
  join = false,
  src = null,
  folder = null,
  phase = "idle",
  progress = null,
  error = null,
  path = "";
let preset = "49",
  custom = false;
let update = null,
  byCount = false,
  paused = false,
  scanning = false;
let current = 0,
  repaired = null,
  savedMode = null;
let systemTheme = document.documentElement.dataset.system === "true";
let library = { history: [], pending: [] };

const files = () => src?.files || (src ? [src] : []);
const batch = () => files().length > 1;
const encrypted = () => (join ? !!src?.encrypted : src?.resume ? src.resume.encrypted : $("encrypt").checked);
const recovery = () => !join && (src?.resume ? src.resume.recovery : $("recovery").checked);
const activeFile = () => files()[current] || src;
const hasScripts = () =>
  !encrypted() && !files().some((f) => f.tree) && !(src?.resume?.omit ?? prefs.omitScripts);
const prefs = Object.assign(
  { reserveGb: 0, notify: true, awake: true, autoOpen: false, verify: false, omitScripts: false },
  __PREFS__,
);
let disk = null,
  spaceId = 0,
  spaceTimer,
  trashed = false;
const t = (key) => strings[key][+en];
const number = (n) => n.toLocaleString(en ? "en-US" : "ru-RU", { maximumFractionDigits: 2 });
function size(n) {
  const i = n ? Math.min(4, Math.floor(Math.log10(n) / 3)) : 0;
  return number(n / 1000 ** i) + " " + t(["b", "kb", "mb", "gb", "tb"][i]);
}
function limit() {
  return custom
    ? Math.round(Number($("amount").value.replace(",", ".")) * Number($("unit").value))
    : Number(preset) * 1e9;
}
function payload(n) {
  return Math.floor(n / 4194332) * 4194304 + Math.max(0, (n % 4194332) - 28);
}
function chunk(file = src) {
  if (join) return 0;
  if (src?.resume) return file?.chunk || src.resume.chunk;
  if (byCount) return Math.ceil((file?.size || 0) / Number($("pieces").value));
  return encrypted() ? payload(limit()) : limit();
}
function count(file = src) {
  if (join) return src.count;
  if (src?.resume?.count) return src.resume.count;
  return byCount && !src?.resume ? Number($("pieces").value) : Math.ceil(file.size / chunk(file));
}
function ready() {
  if (join)
    return (
      (!encrypted() || $("joinPassword").value) && (src?.missing?.length || 0) <= (src?.canRepair ? 1 : 0)
    );
  if (!encrypted()) return true;
  if (src?.resume) return !!$("joinPassword").value;
  return !passwordIssue();
}
function passwordIssue() {
  return $("secret").value.length < 8
    ? t("weak")
    : $("secret").value !== $("confirmSecret").value
      ? t("different")
      : "";
}
function params() {
  const values = { chunk: join || byCount ? 0 : limit() };
  if (byCount && !join) values.count = Number($("pieces").value);
  if (encrypted()) values.encrypted = true;
  if (recovery()) values.recovery = true;
  return values;
}
function parts(n) {
  if (en) return number(n) + (n === 1 ? " part" : " parts");
  const mod = n % 10;
  return (
    number(n) +
    " " +
    (n % 100 >= 11 && n % 100 <= 14
      ? "частей"
      : mod === 1
        ? "часть"
        : mod >= 2 && mod <= 4
          ? "части"
          : "частей")
  );
}
function set(id, text) {
  $(id).textContent = text;
}
function show(id, on) {
  $(id).toggleAttribute("hidden", !on);
}
function pressed(id, on) {
  $(id).setAttribute("aria-pressed", on);
}
function validate() {
  if (join || src?.resume) return "";
  if (byCount) {
    const n = Number($("pieces").value);
    return !/^\d+$/.test($("pieces").value) || n < 2 || n > 999999 || files().some((f) => f.size < n)
      ? "badCount"
      : "";
  }
  const n = limit();
  if (!(n >= 1e6 && n <= 50e9)) return "badSize";
  if (files().some((f) => count(f) > 999999)) return "tooMany";
  return "";
}
function blocked() {
  return (
    scanning ||
    !ready() ||
    !!validate() ||
    !disk ||
    disk.short ||
    (disk.available == null && prefs.reserveGb > 0)
  );
}
function renderDisk() {
  set("reserveNote", prefs.reserveGb ? " · " + t("reserveNote") + " " + size(prefs.reserveGb * 1e9) : "");
  const visible = src && phase === "idle" && !validate();
  show("disk", visible);
  $("action").disabled = phase === "cancel" || (phase === "idle" && blocked());
  if (!visible) return;
  let text = t("checking");
  if (disk) {
    if (disk.available == null) text = t(prefs.reserveGb ? "reserveUnknown" : "spaceUnknown");
    else {
      text = t("required") + " " + size(disk.required) + " · " + t("free") + " " + size(disk.available);
      if (disk.short) text += " · " + t("missing") + " " + size(disk.required - disk.available);
    }
  }
  set("diskText", text);
  $("diskText").classList.toggle("short", !!disk && (disk.short || disk.available == null));
  $("refreshSpace").disabled = !disk;
}
function checkSpace(delay = 0) {
  const id = ++spaceId;
  clearTimeout(spaceTimer);
  disk = null;
  if (!src || phase !== "idle" || validate()) return renderDisk();
  renderDisk();
  spaceTimer = setTimeout(() => send("space", { id, ...params() }), delay);
}
function renderSize() {
  const locked = !!src?.resume;
  set("sizeTitle", t(byCount && !locked ? "pieceCount" : "size"));
  show("amount", custom && !byCount && !locked);
  show("pieces", byCount && !locked);
  show("preset", !custom && !byCount && !locked);
  show("unit", custom && !byCount && !locked);
  show("restore", (custom || byCount) && !locked);
  const issue = validate();
  let hint = byCount ? t("byCount") : limit() === 49e9 ? t("yandex") : "";
  const bar = $("parts");
  bar.hidden = true;
  show("extras", !!src && !join && !locked && phase === "idle");
  show("passwordRow", !!src && encrypted() && (join || locked));
  show("secretFields", $("encrypt").checked);
  const pwIssue = $("encrypt").checked ? passwordIssue() : "";
  set("pwIssue", pwIssue);
  $("pwIssue").classList.toggle("short", !!pwIssue);
  const modes = [
    encrypted() && t("protected"),
    recovery() && t("withRecovery"),
    hasScripts() ? t("scriptsReady") : t("needsApp"),
  ];
  set("modeHint", pwIssue || modes.filter(Boolean).join(" · "));
  $("modeHint").classList.toggle("short", !!pwIssue);
  let extra = 0;
  if (src && !issue && phase === "idle") {
    const n = count(),
      missing = src.missing || [];
    if (!join) {
      const last = byCount ? Math.floor(src.size / n) : src.size - (n - 1) * chunk();
      hint = n === 1 ? t("one") : parts(n);
      if (byCount || locked) hint += " · " + t("each") + " " + size(chunk());
      else if (n > 1 && last !== chunk())
        hint += en ? " · Last part " + size(last) : " · Последняя — " + size(last);
      if (batch()) hint = t("total") + " · " + parts(files().reduce((sum, f) => sum + count(f), 0));
      extra = files().reduce((sum, f) => {
        const bytes = Math.min(chunk(f), f.size);
        return sum + bytes + (encrypted() ? 28 * Math.ceil(bytes / 4194304) : 0);
      }, 0);
    } else {
      const broken = missing.length > 0;
      const can = missing.length === 1 && src.canRepair;
      const names = missing
        .slice(0, 3)
        .map((i) => "part-" + String(i).padStart(6, "0") + ".bin")
        .join(", ");
      set(
        "integrity",
        broken
          ? t(can ? "repairable" : "need") + " · " + names + (missing.length > 3 ? " …" : "")
          : t("found") + " " + n + " / " + n + " · SHA-256",
      );
      $("integrity").classList.toggle("short", broken && !can);
    }
    if (n > 1 && n <= 24 && !batch()) {
      bar.replaceChildren();
      for (let i = 0; i < n; i++) {
        const part = document.createElement("span");
        const length = join
          ? 1
          : (src.resume ? src.resume.count : byCount)
            ? Math.floor(src.size / n) + Number(i < src.size % n)
            : Math.min(chunk(), src.size - i * chunk());
        part.style.flex = String(join ? 1 : length / src.size);
        part.style.minWidth = "2px";
        const bad = missing.includes(i + 1);
        part.className = bad ? "problem" : "present";
        part.title = t("part") + " " + (i + 1) + " · " + (join ? t(bad ? "need" : "found") : size(length));
        bar.append(part);
      }
      bar.hidden = false;
    }
  }
  set("recoveryHint", t("recoveryHint") + (extra ? " (+" + size(extra) + ")" : ""));
  set("hint", issue ? t(issue) : hint);
  $("hint").style.color = issue ? "var(--danger)" : "";
  renderDisk();
}

function label(id, text) {
  $(id).title = text;
  $(id).setAttribute("aria-label", text);
}

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  const dark = theme === "dark";
  $("theme")
    .querySelector("use")
    .setAttribute("href", dark ? "#sun" : "#moon");
  label("theme", t(dark ? "light" : "dark"));
}

function localize() {
  document.documentElement.lang = en ? "en" : "ru";
  applyTheme(document.documentElement.dataset.theme);
  set("language", en ? "EN" : "RU");
  label("language", en ? "Переключить на русский" : "Switch to English");
  document.querySelectorAll("[data-t]").forEach((el) => (el.textContent = t(el.dataset.t)));
  for (const [id, key] of Object.entries({
    aboutButton: "about",
    historyButton: "recent",
    themeChoice: "appearance",
    pieces: "byCount",
    helpButton: "help",
    dismiss: "close",
    clear: "clear",
    restore: "presets",
    hideUpdate: "close",
    amount: "size",
    preset: "size",
    unit: "size",
    optionsButton: "options",
    closeOptions: "close",
    refreshSpace: "refresh",
    reserve: "reserve",
  }))
    label(id, t(key));
  $("preset").replaceChildren(
    ...[49, 25, 10, 5, 2, 1].map((n) => new Option(n + " " + t("gb"), n)),
    new Option(t("custom"), "custom"),
    new Option(t("byCount"), "count"),
  );
  $("preset").value = preset;
  $("unit").options[0].text = t("gb");
  $("unit").options[1].text = t("mb");
  $("reserve").replaceChildren(
    ...[0, 1, 5, 10, 20].map((n) => new Option(n ? n + " " + t("gb") : t("noReserve"), n)),
  );
  render();
}
function renderOptions() {
  const forced = !join && $("trash").checked;
  $("reserve").value = prefs.reserveGb;
  $("notify").checked = prefs.notify;
  $("awake").checked = prefs.awake;
  $("themeChoice").value = systemTheme ? "system" : document.documentElement.dataset.theme;
  $("autoOpen").checked = prefs.autoOpen;
  $("verifyParts").checked = forced || prefs.verify;
  $("verifyParts").disabled = forced;
  set("verifyHint", t(forced ? "forcedHint" : "verifyHint"));
  $("scripts").checked = !prefs.omitScripts;
  set("scriptsHint", t(prefs.omitScripts ? "noScripts" : "scriptsHint"));
}
function renderProgress() {
  const p = progress || { done: 0, index: 1, seconds: 0 };
  const f = activeFile();
  const stage = p.stage || (p.verifying ? "verifying" : join ? "joining" : "splitting");
  const totalBytes = p.total || f.size;
  const fraction = Math.min(1, p.done / totalBytes);
  const total = count(f);
  set("heading", t(paused ? "paused" : stage));
  const percent = Math.floor(fraction * 100);
  $("fill").style.transform = "scaleX(" + fraction + ")";
  set("percent", percent + "%");
  $("fill").parentElement.setAttribute("aria-valuenow", percent);
  set(
    "bytes",
    size(Math.min(p.done, totalBytes)) +
      " / " +
      size(totalBytes) +
      (p.seconds && !paused ? " · " + size(p.done / p.seconds) + t("perSec") : ""),
  );
  const left = Math.ceil((Math.max(0, totalBytes - p.done) * p.seconds) / p.done);
  const eta = [Math.floor(left / 3600), Math.floor(left / 60) % 60, left % 60]
    .map((n) => String(n).padStart(2, "0"))
    .join(":");
  set("eta", !paused && p.seconds >= 1 && isFinite(left) ? t("remaining") + " ≈ " + eta : "");
  set(
    "desc",
    (batch() ? current + 1 + " / " + files().length + " · " : "") +
      f.name +
      " · " +
      t("part") +
      " " +
      p.index +
      " / " +
      total,
  );
}
function renderUpdate() {
  const state = update?.state;
  const active = state === "downloading" || state === "installing";
  show("update", !!update && (active || !src || phase === "done"));
  document.querySelector("main").inert = active || scanning;
  if (!update) return;
  set("updateStatus", state === "available" ? t(state).replace("{version}", update.version) : t(state));
  $("updateStatus").title = update.path || "";
  show("hideUpdate", !active);
  show("updateAction", !active);
  set("updateAction", t(state === "failed" ? "retry" : state === "manual" ? "open" : "install"));
  $("updateAction").title = state === "manual" ? update.path : t("restart");
}
function render() {
  renderUpdate();
  const busy = phase === "busy" || phase === "cancel",
    done = phase === "done",
    idle = phase === "idle";
  const empty = !src && idle;
  renderLibrary();
  show("resumeHint", empty && library.pending.length);
  set("resumeHint", t("resumeHint") + " (" + library.pending.length + ")");
  document.querySelector("main").classList.toggle("scanning", scanning);
  $("drop").classList.toggle("empty", empty);
  $("drop").classList.toggle("batch", batch());
  $("drop").classList.toggle("selected", idle && !!src);
  $("pick").classList.toggle("primary", empty);
  $("fileIcon")
    .querySelector("use")
    .setAttribute("href", done ? "#check" : join ? "#folder" : "#document");
  show("fileIcon", empty || done);
  $("action").parentElement.hidden = empty;
  $("action").parentElement.classList.toggle(
    "standalone",
    idle && !join && (batch() || src?.tree || src?.resume),
  );
  pressed("splitTab", !join);
  pressed("joinTab", join);
  $("splitTab").disabled = $("joinTab").disabled = busy || scanning;
  $("optionsButton").disabled = busy;
  show("trashRow", idle && src && !join && !src.tree && !batch() && !src.resume);
  show("pause", phase === "busy");
  set("pause", t(paused ? "resume" : "pause"));
  show("copy", done && !join);
  set("copy", t("clipboard"));
  show("listButton", batch() && idle);
  set("listButton", en ? "View queue" : "Показать список");
  show("morePick", idle && !batch() && !src?.resume);
  set("morePick", t(join ? "pickZip" : "pickTree"));
  $("browse").disabled = !!src?.resume;
  show("foot", !idle || join);
  renderOptions();
  show("settings", idle);
  show("verifyRow", join && src);
  show("sizeRow", !join);
  show("clear", idle && src);
  show("progress", busy);
  show("pick", !busy && (done || (!src?.resume && !batch())));
  set("dest", folder || t(join ? (src?.zip ? "zipDest" : "inside") : "beside"));
  $("dest").title = folder || "";
  renderSize();
  show("err", !!error);
  if (error) {
    set(
      "err",
      t(error.code === "checksum" && error.detail ? "partError" : error.code) +
        (error.detail && error.code !== "trashFailed" ? " " + error.detail : ""),
    );
    $("err").title = error.detail || "";
  }
  $("action").classList.toggle("cancel", busy);
  set(
    "action",
    t(
      busy
        ? phase === "cancel"
          ? "cancelling"
          : "cancel"
        : done
          ? "open"
          : src?.resume
            ? "resume"
            : batch()
              ? "startBatch"
              : join
                ? src?.tree
                  ? "joinTree"
                  : "joinAction"
                : src?.tree
                  ? "splitTree"
                  : "splitAction",
    ),
  );
  $("heading").title = src ? src.path : "";
  if (busy) {
    renderProgress();
  } else if (done) {
    const summary = [t(batch() ? "allDone" : join ? (src.tree ? "joinedTree" : "joined") : "saved")];
    if (repaired) summary.push(t("repaired") + " " + repaired);
    if (!join) summary.push(parts(files().reduce((sum, f) => sum + count(f), 0)));
    if (join || progress?.verifying) summary.push(t("checked"));
    set("heading", summary.join(" · "));
    set("desc", path);
    set("pick", t("again"));
  } else {
    set(
      "heading",
      scanning
        ? t("scanning")
        : batch()
          ? t("queue") + " · " + files().length
          : src
            ? join
              ? src.name
              : src.original || src.name
            : t(join ? "dropFolder" : "dropFile"),
    );
    set(
      "desc",
      !src
        ? ""
        : batch()
          ? size(files().reduce((sum, f) => sum + f.size, 0)) +
            " · " +
            files()
              .slice(0, 3)
              .map((f) => f.name)
              .join(", ")
          : src.resume
            ? t("continuation") + " · " + size(src.resume.saved) + " / " + size(src.size)
            : size(src.size) +
              (join
                ? " · " + parts(count())
                : src.name !== src.original
                  ? " · " + t("renamed") + " — " + src.name
                  : ""),
    );
    set("pick", t(join ? (src ? "replaceFolder" : "pickFolder") : src ? "replace" : "pickFile"));
  }
  const completed = join ? "safe" : trashed ? "trashed" : "originalKept";
  set(
    "foot",
    done && batch()
      ? en
        ? "Originals kept"
        : "Оригиналы сохранены"
      : !busy && !done && src?.zip
        ? "ZIP · " + t("local")
        : t(busy ? "local" : done ? completed : "footJoin"),
  );
}
function reset(mode) {
  resetSecrets();
  join = mode;
  phase = "idle";
  folder = src = progress = error = null;
  $("trash").checked = false;
  checkSpace();
  send("reset");
  render();
}
function receive(m) {
  switch (m.event) {
    case "library":
      library = m;
      renderLibrary();
      show("resumeHint", !src && !!library.pending.length);
      set("resumeHint", t("resumeHint") + " (" + library.pending.length + ")");
      return;
    case "copied":
      set("copy", t(m.ok ? "copied" : "noCopy"));
      setTimeout(() => set("copy", t("clipboard")), 2200);
      return;
    case "theme":
      systemTheme = m.system;
      applyTheme(m.dark ? "dark" : "light");
      renderOptions();
      return;
    case "scanning":
      scanning = true;
      break;
    case "item":
      current = m.index;
      progress = null;
      renderProgress();
      return;
    case "update":
      update = m;
      renderUpdate();
      return;
    case "drag":
      $("drop").classList.toggle("drag", m.on);
      return;
    case "source":
      scanning = false;
      resetSecrets();
      src = m;
      document.querySelectorAll("dialog[open]").forEach((d) => d.close());
      join = m.join;
      folder = m.folder;
      error = null;
      phase = "idle";
      $("trash").checked = false;
      if ($("options").open) $("options").close();
      if ($("modal").open) $("modal").close();
      checkSpace();
      break;
    case "folder":
      folder = m.path;
      error = null;
      checkSpace();
      break;
    case "space":
      if (m.id !== spaceId || phase !== "idle") return;
      disk = m;
      if (["space", "spaceUnknown"].includes(error?.code)) {
        error = null;
        show("err", false);
      }
      renderDisk();
      return;
    case "declined":
      phase = "idle";
      $("trash").checked = false;
      checkSpace();
      break;
    case "progress":
      progress = m;
      renderProgress();
      return;
    case "done":
      phase = "done";
      repaired = m.repaired;
      clearPasswords();
      path = m.path;
      trashed = m.trashed;
      $("trash").checked = false;
      error = m.warning;
      if (prefs.autoOpen) send("open");
      break;
    case "error":
      scanning = false;
      paused = false;
      if (m.code === "password") clearPasswords();
      error = m;
      if (phase !== "done") {
        phase = "idle";
        $("trash").checked = false;
        checkSpace();
      }
      break;
  }
  render();
}
function clearPasswords() {
  for (const id of ["secret", "confirmSecret", "joinPassword"]) $(id).value = "";
}
function resetSecrets() {
  clearPasswords();
  $("encrypt").checked = $("recovery").checked = false;
  current = 0;
  progress = repaired = null;
  paused = false;
}
$("theme").onclick = () => {
  const dark = document.documentElement.dataset.theme !== "dark";
  systemTheme = false;
  applyTheme(dark ? "dark" : "light");
  send("theme", { dark });
};
$("language").onclick = () => {
  en = !en;
  send("language", { en });
  localize();
};
$("drop").onclick = (event) => {
  if (!src && phase === "idle" && !event.target.closest("button")) send("pick", { join });
};
$("splitTab").onclick = () => {
  if (join || phase === "done") reset(false);
};
$("joinTab").onclick = () => {
  if (!join || phase === "done") reset(true);
};
$("clear").onclick = () => reset(join);
$("pick").onclick = () => (phase === "done" ? reset(join) : send("pick", { join }));
$("browse").onclick = () => send("folder");
$("preset").onchange = (e) => {
  byCount = e.target.value === "count";
  if (e.target.value === "custom") {
    custom = true;
    $("amount").value = preset;
    $("unit").value = "1000000000";
  } else if (!byCount) preset = e.target.value;
  renderSize();
  checkSpace();
  if (custom) $("amount").select();
  if (byCount) $("pieces").select();
};
$("restore").onclick = () => {
  custom = byCount = false;
  $("preset").value = preset;
  renderSize();
  checkSpace();
};
$("pieces").oninput =
  $("unit").onchange =
  $("amount").oninput =
    () => {
      renderSize();
      checkSpace(180);
    };
$("refreshSpace").onclick = () => checkSpace();
$("optionsButton").onclick = () => $("options").showModal();
$("closeOptions").onclick = () => $("options").close();
$("trash").onchange = renderOptions;
$("options").onchange = () => {
  prefs.reserveGb = Number($("reserve").value);
  prefs.autoOpen = $("autoOpen").checked;
  prefs.awake = $("awake").checked;
  prefs.notify = $("notify").checked;
  if (!$("verifyParts").disabled) prefs.verify = $("verifyParts").checked;
  prefs.omitScripts = !$("scripts").checked;
  send("preferences", { prefs });
  renderOptions();
  if (phase === "idle") {
    renderSize();
    checkSpace();
  }
};
$("helpButton").onclick = () => $("modal").showModal();
$("dismiss").onclick = () => $("modal").close();
$("updateAction").onclick = () => send(update.state === "manual" ? "showUpdate" : "installUpdate");
$("hideUpdate").onclick = () => {
  update = null;
  renderUpdate();
};
$("action").onclick = () => {
  if (phase === "done") return send("open");
  if (phase === "busy") {
    phase = "cancel";
    send("cancel");
    render();
    return;
  }
  if (!src || blocked() || phase !== "idle") return;
  progress = error = null;
  paused = false;
  phase = "busy";
  savedMode = { scripts: hasScripts(), encrypted: encrypted(), recovery: recovery() };
  render();
  const args = { ...params(), trash: !join && $("trash").checked };
  if (encrypted()) args.password = $(join || src.resume ? "joinPassword" : "secret").value;
  send("start", args);
};
function row(title, detail, actions) {
  const box = document.createElement("div"),
    caption = document.createElement("div");
  box.className = "row";
  caption.className = "label";
  const name = document.createElement("strong"),
    desc = document.createElement("small");
  name.textContent = title;
  desc.textContent = detail;
  caption.append(name, desc);
  box.append(caption);
  for (const [label, handler] of actions) {
    const button = document.createElement("button");
    button.className = "link";
    button.textContent = t(label);
    button.onclick = handler;
    box.append(button);
  }
  return box;
}
function renderLibrary() {
  const jobs = library.pending;
  $("badge").hidden = !jobs.length;
  $("historyButton").disabled = phase === "busy" || phase === "cancel";
  $("unfinished").replaceChildren(
    ...jobs.map((j, index) => {
      const actions = [
        [
          "resume",
          () => {
            $("library").close();
            send("resume", { index });
          },
        ],
      ];
      if (!src?.resume) actions.push(["forget", () => send("forget", { index })]);
      return row(j.source, t("savedData") + " " + size(j.saved) + " / " + size(j.size), actions);
    }),
  );
  $("past").replaceChildren(
    ...library.history.map((h, index) =>
      row(
        h.name,
        t(h.join ? "join" : "split") +
          " · " +
          size(h.size) +
          " · " +
          new Date(h.time * 1000).toLocaleString(en ? "en-US" : "ru-RU"),
        [["open", () => send("historyOpen", { index })]],
      ),
    ),
  );
  if (!jobs.length && !library.history.length) set("past", t("noHistory"));
  show("erase", library.history.length > 0);
  document
    .querySelectorAll("[data-close]:not([data-t])")
    .forEach((button) => button.setAttribute("aria-label", t("close")));
}
$("historyButton").onclick = $("resumeHint").onclick = () => $("library").showModal();
$("erase").onclick = () => send("historyClear");
$("listButton").onclick = () => {
  $("queueList").replaceChildren(
    ...files().map((f, i) =>
      row(i + 1 + ". " + f.name, size(f.size) + (validate() ? "" : " · " + parts(count(f))), []),
    ),
  );
  $("queue").showModal();
};
$("morePick").onclick = () => send("pick", { join, tree: !join, zip: join });
$("protect").onclick = () => $("advanced").showModal();
$("aboutButton").onclick = $("showAbout").onclick = () => {
  $("modal").close();
  $("about").showModal();
};
$("github").onclick = () => send("profile");
$("repo").onclick = () => send("profile", { repo: true });
document.querySelectorAll("[data-close]").forEach((b) => (b.onclick = () => b.closest("dialog").close()));
$("themeChoice").onchange = () => {
  const value = $("themeChoice").value;
  systemTheme = value === "system";
  const dark = systemTheme ? matchMedia("(prefers-color-scheme: dark)").matches : value === "dark";
  applyTheme(dark ? "dark" : "light");
  send("theme", { dark, system: systemTheme });
};
$("encrypt").onchange = $("recovery").onchange = () => {
  if (!$("encrypt").checked) clearPasswords();
  renderSize();
  checkSpace();
};
$("secret").oninput = $("confirmSecret").oninput = () => renderSize();
$("joinPassword").oninput = () => renderDisk();
$("rescan").onclick = () => send("refresh");
$("pause").onclick = () => {
  paused = !paused;
  send("pause", { paused });
  render();
};
$("copy").onclick = () => {
  const text = en
    ? [
        "Download each complete parts folder. Keep kroivo.json and all part-*.bin files together.",
        "Drop the folder or its ZIP into Kroivo 2. Choose Join and wait for SHA-256 verification.",
        savedMode.scripts &&
          "For an extracted folder from a trusted sender, you can also run Join-Windows.cmd or Join-macOS.command.",
        savedMode.encrypted && "Ask me for the password separately.",
        savedMode.recovery && "Keep recovery.bin to restore one missing or damaged part in Kroivo.",
      ]
    : [
        "Скачай папку целиком. Оставь kroivo.json и все part-*.bin вместе.",
        "Перетащи папку или ZIP в Kroivo 2. Нажми «Собрать» и дождись проверки SHA-256.",
        savedMode.scripts &&
          "Если доверяешь отправителю, после распаковки можно запустить Join-Windows.cmd или Join-macOS.command без установки приложения.",
        savedMode.encrypted && "Пароль передам отдельно.",
        savedMode.recovery &&
          "Сохрани recovery.bin. Он поможет восстановить одну потерянную или повреждённую часть в Kroivo.",
      ];
  text.push("https://github.com/DimonFalkon/Kroivo/releases/latest");
  send("copy", { text: text.filter(Boolean).join("\n") });
};
if (prefs.count >= 2 && prefs.count <= 999999) {
  byCount = true;
  $("pieces").value = prefs.count;
} else if (prefs.sizeLimit >= 1e6 && prefs.sizeLimit <= 50e9) {
  const gb = prefs.sizeLimit / 1e9;
  if ([49, 25, 10, 5, 2, 1].includes(gb)) preset = String(gb);
  else {
    custom = true;
    const unit = gb < 1 ? 1e6 : 1e9;
    $("amount").value = String(prefs.sizeLimit / unit);
    $("unit").value = String(unit);
  }
}
localize();
send("library");
send("checkUpdate");
