// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
const pw = require(process.env.PLAYWRIGHT || "playwright");
const fs = require("fs"),
  assert = require("node:assert/strict");
const read = (f) => fs.readFileSync(f, "utf8");
const html = read("ui/index.html")
  .replace("/*STYLES*/", () => read("ui/style.css"))
  .replace("<!--LOGO-->", () => read("packaging/icon.svg"))
  .replace("__LANG__", "ru")
  .replace("__THEME__", "light")
  .replace("__AVATAR__", fs.readFileSync("packaging/developer.jpg").toString("base64"))
  .replace("__VERSION__", "2.0.0")
  .replace("__SYSTEM__", "true")
  .replace("__LICENSE__", () =>
    (read("NOTICE") + "\n" + read("LICENSE")).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;"),
  )
  .replace(
    "/*APP*/",
    () =>
      `
window.requests=[];
window.free=71e9;
window.ipc={postMessage:s=>{
  const m=JSON.parse(s);requests.push(m);
  if(m.cmd==='space') {
    const required=files().reduce((acc,file)=>acc+file.size,0)+prefs.reserveGb*1e9;
    setTimeout(()=>receive({event:'space',id:m.id,required,available:free,short:free!=null && free<required}),0);
  }
}};
` + read("ui/app.js").replace("__PREFS__", '{"reserveGb":1}'),
  );
async function test(engine, opts) {
  const browser = await pw[engine].launch(opts);
  try {
    const page = await browser.newPage({ reducedMotion: "reduce", viewport: { width: 608, height: 436 } });
    page.setDefaultTimeout(3000);
    let errors = [];
    page.on("pageerror", (e) => {
      console.log(e);
      errors.push(e);
    });
    const snap = async (name) => {
      await page.mouse.move(2, 2);
      await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
      console.log(
        engine,
        name,
        await page.evaluate(() => [
          document.body.scrollWidth,
          document.body.scrollHeight,
          document.querySelector("dialog[open]")?.scrollHeight,
          document.querySelector("dialog[open]")?.clientHeight,
        ]),
      );
      if (process.env.SNAP_DIR)
        await page.screenshot({ path: process.env.SNAP_DIR + "/" + engine + name + ".png", fullPage: true });
    };
    const click = (id) => page.click("#" + id);
    const source = {
      event: "source",
      name: "Фильм.mov",
      original: "Фильм.mov",
      size: 120e9,
      join: false,
      path: "/a/Фильм.mov",
      folder: null,
    };
    const receive = (m) => page.evaluate((m) => receive(m), m);
    const settled = () => page.waitForFunction(() => !!disk);
    await page.setContent(html);
    await page.setViewportSize({ width: 656, height: 520 });
    await page.mouse.move(2, 2);
    await snap("home");
    await click("aboutButton");
    await snap("about");
    await page.click("#about summary");
    assert.equal(await page.textContent("#about pre"), read("NOTICE") + "\n" + read("LICENSE"));
    assert.match(await page.textContent("#about pre"), /Kroivo by DimonFalkon/);
    await snap("license");
    await page.keyboard.press("Escape");
    await page.evaluate(() => (window.free = 282e9));
    await receive({ ...source, name: "Проект 2026.mov", original: "Проект 2026.mov" });
    await settled();
    await click("theme");
    await page.mouse.move(2, 2);
    await snap("previewDark");
    await click("theme");
    await page.evaluate(() => (window.free = 71e9));
    await receive(source);
    await settled();
    assert(await page.isDisabled("#action"));
    await snap("low");
    await click("optionsButton");
    await snap("settings");
    assert.equal(await page.inputValue("#reserve"), "1");
    await page.selectOption("#reserve", "5");
    await click("autoOpen");
    await click("scripts");
    await click("closeOptions");
    await page.evaluate(() => (window.free = 125e9));
    await click("refreshSpace");
    await settled();
    assert(!(await page.isDisabled("#action")));
    await click("trash");
    await click("optionsButton");
    assert((await page.isDisabled("#verifyParts")) && (await page.isChecked("#verifyParts")));
    await click("closeOptions");
    await click("action");
    assert.deepEqual(await page.evaluate(() => requests.at(-1)), { cmd: "start", chunk: 49e9, trash: true });
    await receive({ event: "declined" });
    await settled();
    assert(!(await page.isChecked("#trash")));
    assert(!(await page.isChecked("#verifyParts")));
    await click("trash");
    await click("action");
    await receive({ event: "progress", done: 1e9, index: 1, seconds: 1, verifying: true });
    assert.match(await page.textContent("#heading"), /SHA-256/);
    await receive({ event: "done", path: "/a/test", trashed: true });
    assert.equal(await page.evaluate(() => requests.at(-1).cmd), "open");
    assert.match(await page.textContent("#foot"), /корзину/);
    await click("theme");
    await click("language");
    await page.setViewportSize({ width: 492, height: 400 });
    await receive({ ...source, folder: "/a very long folder path with some text and numbers/".repeat(6) });
    await settled();
    assert(!(await page.isChecked("#trash")));
    await snap("small");
    await click("optionsButton");
    await snap("small-settings");
    await click("closeOptions");
    await page.selectOption("#preset", "custom");
    await page.fill("#amount", "0");
    assert(await page.isDisabled("#action"));
    await page.fill("#amount", "7.25");
    await settled();
    assert(!(await page.isDisabled("#action")));
    await page.evaluate(() => (window.free = null));
    await receive({ ...source, join: true, count: 3 });
    await settled();
    assert(await page.isDisabled("#action"));
    assert(!(await page.isVisible("#trash")));
    await click("optionsButton");
    await page.selectOption("#reserve", "0");
    await click("closeOptions");
    await settled();
    assert(!(await page.isDisabled("#action")));
    await click("action");
    assert.deepEqual(await page.evaluate(() => requests.at(-1)), { cmd: "start", chunk: 0, trash: false });
    await receive({ event: "done", path: "/a/test" });
    await click("splitTab");
    await page.setViewportSize({ width: 656, height: 520 });
    await page.evaluate(() => (window.free = 600e9));
    await click("language");
    await click("theme");
    await receive({ ...source, files: [source, { ...source, name: "Two.mov" }] });
    await settled();
    await snap("batch");
    await click("listButton");
    await snap("queue");
    await page.keyboard.press("Escape");
    await click("restore");
    await page.selectOption("#preset", "count");
    await page.fill("#pieces", "3");
    await settled();
    await click("protect");
    await click("encrypt");
    await click("recovery");
    await page.fill("#secret", "password123");
    assert(await page.isDisabled("#action"));
    await page.fill("#confirmSecret", "password123");
    await snap("protect");
    await page.keyboard.press("Escape");
    await click("action");
    const request = await page.evaluate(() => requests.at(-1));
    assert(request.encrypted && request.recovery && request.count === 3 && !request.trash);
    await receive({ event: "item", index: 1, chunk: 40e9 });
    await receive({ event: "progress", done: 60e9, index: 2, seconds: 20, stage: "splitting" });
    assert.match(await page.textContent("#eta"), /00:00:20/);
    await snap("progress");
    await click("pause");
    assert.equal(await page.textContent("#pause"), "Продолжить");
    await click("pause");
    await receive({ event: "done", path: "/a/out" });
    assert.equal(await page.inputValue("#secret"), "");
    await click("copy");
    assert(!(await page.evaluate(() => requests.at(-1).text)).includes("password123"));
    await snap("complete");
    await receive({ ...source, join: true, missing: [3], count: 3, encrypted: true, canRepair: false });
    await settled();
    await page.fill("#joinPassword", "123");
    assert(await page.isDisabled("#action"));
    await snap("missing");
    await receive({ ...source, join: true, missing: [3], count: 3, encrypted: true, canRepair: true });
    await settled();
    await page.fill("#joinPassword", "123");
    assert(!(await page.isDisabled("#action")));
    await click("clear");
    await receive({
      event: "library",
      history: [{ name: "Видео.mov", size: 9e9, time: 1700000000 }],
      pending: [{ source: "/tmp/job.mov", size: 2e9, saved: 9e8 }],
    });
    await click("resumeHint");
    await snap("history");
    await page.keyboard.press("Escape");
    await receive({ ...source, resume: { chunk: 100e6, encrypted: true, recovery: false, saved: 1e9 } });
    await settled();
    assert(await page.isDisabled("#action"));
    await page.fill("#joinPassword", "123");
    assert(!(await page.isDisabled("#action")));
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
}
(async () => {
  await test("webkit", {});
  await test("chromium", { executablePath: process.env.CHROME_BIN });
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
