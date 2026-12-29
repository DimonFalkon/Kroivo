"use strict";
const $ = (id) => document.getElementById(id);
const send = (cmd, args = {}) => window.ipc.postMessage(JSON.stringify({ cmd, ...args }));
const strings = {
  light: ["Светлая тема", "Light theme"],
  dark: ["Тёмная тема", "Dark theme"],
  split: ["Разделить", "Split"],
  join: ["Собрать", "Join"],
  splitAction: ["Разделить файл", "Split file"],
  joinAction: ["Собрать файл", "Join file"],
  dropFile: ["Перетащите файл сюда", "Drop a file here"],
  dropFolder: ["Перетащите папку с частями", "Drop a parts folder here"],
  pickFile: ["Выбрать файл", "Choose file"],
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
  verifyHint: ["Повторное чтение и сверка SHA-256 займут время", "Reading the parts back to check SHA-256 takes extra time"],
  forcedHint: ["Обязательно перед переносом в корзину", "Required before moving the original to the Trash"],
  scripts: ["Добавлять скрипты сборки", "Include join scripts"],
  scriptsHint: ["Для Windows и macOS, с инструкцией", "For Windows and macOS, with instructions"],
  noScripts: ["Для сборки получателю понадобится Kroivo", "The recipient will need Kroivo to join the parts"],
  trash: ["Оригинал в корзину после проверки", "Move original to Trash after verification"],
  trashed: ["Оригинал перемещён в корзину", "Original moved to Trash"],
  kept: ["Оригинал не перемещён в корзину.", "Original was not moved to Trash."],
  trashFailed: ["Не удалось переместить оригинал в корзину. Проверьте права доступа и размер корзины.", "Couldn’t move the original to Trash. Check permissions and Trash capacity."],
  verifying: ["Проверяем части по SHA-256", "Verifying parts with SHA-256"],
  verifyFailed: ["Записанные части не прошли проверку. Оригинал сохранён.", "Written parts failed verification. The original was kept."],
  checking: ["Проверяем место…", "Checking space…"],
  refresh: ["Проверить место заново", "Check space again"],
  required: ["Нужно", "Required"],
  free: ["Свободно", "Free"],
  missing: ["Не хватает", "Short by"],
  spaceUnknown: ["Не удалось проверить место на диске.", "Couldn’t check free space."],
  reserveUnknown: ["Запас не проверить. Выберите другой диск или уберите запас.", "Can’t verify the reserve. Choose another drive or remove the reserve."],
  footJoin: ["Понадобятся все части и файл kroivo.json", "Keep all parts and kroivo.json together"],
  local: ["Обработка на этом компьютере", "Processing locally"],
  safe: ["Исходные части сохранены", "Original parts kept"],
  originalKept: ["Оригинал сохранён", "Original file kept"],
  help: ["Как это работает", "How it works"],
  helpSplit: [
    "Выберите файл и максимальный размер части. Для лимита 50 ГБ оставьте 49 ГБ. На диске должно хватать места для копии файла. Загрузите полученную папку целиком на Яндекс Диск.",
    "Choose a file and maximum part size. Keep 49 GB for a 50 GB limit. Allow enough space for a copy. Upload the entire output folder to Yandex Disk.",
  ],
  helpJoin: [
    "Скачайте всю папку, распакуйте её, если нужно, и откройте во вкладке «Собрать». Kroivo проверит результат по SHA-256.",
    "Download the whole folder, unzip if needed and select it in the Join tab. Kroivo will check the SHA-256 digest.",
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
  single: ["Перетащите один файл или одну папку.", "Drop a single file or folder."],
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
let update = null;
const prefs = Object.assign({ reserveGb: 0, autoOpen: false, verify: false, omitScripts: false }, /*PREFS*/);
let disk = null, spaceId = 0, spaceTimer, trashed = false;
const t = (key) => strings[key][+en];
const number = (n) => n.toLocaleString(en ? "en-US" : "ru-RU", { maximumFractionDigits: 2 });
function size(n) {
  const i = n ? Math.min(4, Math.floor(Math.log10(n) / 3)) : 0;
  return number(n / 1000 ** i) + " " + t(["b", "kb", "mb", "gb", "tb"][i]);
}
function chunk() {
  return custom
    ? Math.round(Number($("amount").value.replace(",", ".")) * Number($("unit").value))
    : Number(preset) * 1e9;
}
function count() {
  return join ? src.count : Math.ceil(src.size / chunk());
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
  const n = chunk();
  if (join) return "";
  if (!(n >= 1e6 && n <= 50e9)) return "badSize";
  if (src && count() > 999999) return "tooMany";
  return "";
}
function blocked() {
  return !!validate() || !disk || disk.short || (disk.available == null && prefs.reserveGb > 0);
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
  spaceTimer = setTimeout(() => send("space", { id, chunk: join ? 0 : chunk() }), delay);
}
function renderSize() {
  show("amount", custom);
  show("preset", !custom);
  show("unit", custom);
  show("restore", custom);
  const issue = validate();
  let hint = chunk() === 49e9 ? t("yandex") : "";
  const bar = $("parts");
  bar.hidden = true;
  if (src && !join && !issue && phase === "idle") {
    const n = count();
    const last = src.size - (n - 1) * chunk();
    hint = n === 1 ? t("one") : parts(n);
    if (n > 1 && last !== chunk()) {
      hint += en ? " · Last part " + size(last) : " · Последняя — " + size(last);
    }
    // Individual cuts stop being legible for large part counts.
    if (n > 1 && n <= 24) {
      bar.replaceChildren();
      for (let i = 0; i < n; i++) {
        const part = document.createElement("span");
        const length = i === n - 1 ? last : chunk();
        part.style.flex = String(length / src.size);
        part.style.minWidth = "2px";
        part.title = t("part") + " " + (i + 1) + " · " + size(length);
        bar.append(part);
      }
      bar.hidden = false;
    }
  }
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
  $("theme").querySelector("use").setAttribute("href", dark ? "#sun" : "#moon");
  label("theme", t(dark ? "light" : "dark"));
}

function localize() {
  document.documentElement.lang = en ? "en" : "ru";
  applyTheme(document.documentElement.dataset.theme);
  set("language", en ? "EN" : "RU");
  label("language", en ? "Переключить на русский" : "Switch to English");
  document.querySelectorAll("[data-t]").forEach((el) => (el.textContent = t(el.dataset.t)));
  for (const [id, key] of Object.entries({
    helpButton: "help", dismiss: "close", clear: "clear", restore: "presets", hideUpdate: "close",
    amount: "size", preset: "size", unit: "size",
    optionsButton: "options", closeOptions: "close", refreshSpace: "refresh", reserve: "reserve",
  })) label(id, t(key));
  $("preset").replaceChildren(
    ...[49, 25, 10, 5, 2, 1].map((n) => new Option(n + " " + t("gb"), n)),
    new Option(t("custom"), "custom"),
  );
  $("preset").value = preset;
  $("unit").options[0].text = t("gb");
  $("unit").options[1].text = t("mb");
  $("reserve").replaceChildren(...[0, 1, 5, 10, 20].map((n) => new Option(n ? n + " " + t("gb") : t("noReserve"), n)));
  render();
}
function renderOptions() {
  const forced = !join && $("trash").checked;
  $("reserve").value = prefs.reserveGb;
  $("autoOpen").checked = prefs.autoOpen;
  $("verifyParts").checked = forced || prefs.verify;
  $("verifyParts").disabled = forced;
  set("verifyHint", t(forced ? "forcedHint" : "verifyHint"));
  $("scripts").checked = !prefs.omitScripts;
  set("scriptsHint", t(prefs.omitScripts ? "noScripts" : "scriptsHint"));
}
function renderProgress() {
  const p = progress || { done: 0, index: 1, seconds: 0 };
  set("heading", t(p.verifying ? "verifying" : join ? "joining" : "splitting"));
  const percent = Math.floor((p.done / src.size) * 100);
  $("fill").style.transform = "scaleX(" + p.done / src.size + ")";
  set("percent", percent + "%");
  $("fill").parentElement.setAttribute("aria-valuenow", percent);
  set(
    "bytes",
    size(p.done) + " / " + size(src.size) + (p.seconds ? " · " + size(p.done / p.seconds) + t("perSec") : ""),
  );
  set("desc", t("part") + " " + p.index + " / " + count());
}
function renderUpdate() {
  const state = update?.state;
  const active = state === "downloading" || state === "installing";
  show("update", !!update && (active || !src || phase === "done"));
  document.querySelector("main").inert = active;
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
  $("drop").classList.toggle("empty", empty);
  $("drop").classList.toggle("selected", idle && !!src);
  $("pick").classList.toggle("primary", empty);
  $("fileIcon").querySelector("use").setAttribute("href", done ? "#check" : join ? "#folder" : "#document");
  show("fileIcon", empty || done);
  $("action").parentElement.hidden = empty;
  pressed("splitTab", !join);
  pressed("joinTab", join);
  $("splitTab").disabled = $("joinTab").disabled = busy;
  $("optionsButton").disabled = busy;
  show("trashRow", idle && src && !join);
  show("foot", !idle || join);
  renderOptions();
  show("settings", idle);
  show("verifyRow", join);
  show("sizeRow", !join);
  show("clear", idle && src);
  show("progress", busy);
  show("pick", !busy);
  set("dest", folder || t(join ? "inside" : "beside"));
  $("dest").title = folder || "";
  renderSize();
  show("err", !!error);
  if (error) {
    set("err", t(error.code) + (error.detail && error.code !== "trashFailed" ? " " + error.detail : ""));
    $("err").title = error.detail || "";
  }
  $("action").classList.toggle("cancel", busy);
  set("action", t(
    busy ? (phase === "cancel" ? "cancelling" : "cancel")
      : done ? "open" : join ? "joinAction" : "splitAction",
  ));
  $("heading").title = src ? src.path : "";
  if (busy) {
    renderProgress();
  } else if (done) {
    const summary = [t(join ? "joined" : "saved")];
    if (!join) summary.push(parts(count()));
    if (join || progress?.verifying) summary.push(t("checked"));
    set("heading", summary.join(" · "));
    set("desc", path);
    set("pick", t("again"));
  } else {
    set("heading", src ? src.original || src.name : t(join ? "dropFolder" : "dropFile"));
    set(
      "desc",
      !src
        ? ""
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
  set("foot", t(busy ? "local" : done ? completed : "footJoin"));
}
function reset(mode) {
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
    case "update":
      update = m;
      renderUpdate();
      return;
    case "drag":
      $("drop").classList.toggle("drag", m.on);
      return;
    case "source":
      src = m;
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
      path = m.path;
      trashed = m.trashed;
      $("trash").checked = false;
      error = m.warning;
      if (prefs.autoOpen) send("open");
      break;
    case "error":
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
$("theme").onclick = () => {
  const dark = document.documentElement.dataset.theme !== "dark";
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
  if (e.target.value === "custom") {
    custom = true;
    $("amount").value = preset;
    $("unit").value = "1000000000";
  } else preset = e.target.value;
  renderSize();
  checkSpace();
  if (custom) $("amount").select();
};
$("restore").onclick = () => {
  custom = false;
  $("preset").value = preset;
  renderSize();
  checkSpace();
};
$("unit").onchange = $("amount").oninput = () => {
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
  if (!$("verifyParts").disabled) prefs.verify = $("verifyParts").checked;
  prefs.omitScripts = !$("scripts").checked;
  send("preferences", { prefs });
  renderOptions();
  if (phase === "idle") checkSpace();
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
  phase = "busy";
  render();
  send("start", { chunk: join ? 0 : chunk(), trash: !join && $("trash").checked });
};
localize();
send("checkUpdate");
