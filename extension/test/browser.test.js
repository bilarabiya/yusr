import assert from "node:assert/strict";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const dist = join(dirname(fileURLToPath(import.meta.url)), "..", "dist");
const profile = mkdtempSync(join(tmpdir(), "yusr-"));
const program = [process.env.CHROMIUM_PATH, "/usr/bin/chromium", "/usr/bin/chromium-browser"].find((p) => p && existsSync(p));
const PAGE = `<!doctype html><html lang="ar" dir="rtl"><meta charset="utf-8"><title>t</title>
<style>.gone{display:none}.pale{visibility:hidden}</style>
<p id="one">ذهب <b>أَحْـ</b>مَدُ إلى المكتبة</p>
<p id="two">سنة ٢٠٠٤</p><p>كانت 2004</p>
<p>آخر السطر ذهب</p><p>احمد</p>
<p class="gone">احمد</p><p class="pale">احمد</p><script>var x = "احمد"</script>
<p id="line">على
السطر</p><p>علي</p>
<input id="field" value="احمد"><div style="height:4000px"></div><p id="far">بَعِيد</p></html>`;

let server, context, worker, url;

before(async () => {
  server = createServer((q, r) => {
    r.writeHead(200, { "content-type": "text/html; charset=utf-8", "content-security-policy": "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'" });
    r.end(PAGE);
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  url = `http://127.0.0.1:${server.address().port}/`;
  context = await chromium.launchPersistentContext(profile, {
    executablePath: program,
    headless: false,
    args: ["--headless=new", "--enable-unsafe-extension-debugging", `--disable-extensions-except=${dist}`, `--load-extension=${dist}`],
    ignoreDefaultArgs: ["--disable-extensions"],
  });
  worker = context.serviceWorkers()[0] ?? (await context.waitForEvent("serviceworker", { timeout: 10000 }));
});

after(async () => {
  await context?.close();
  server?.close();
  rmSync(profile, { recursive: true, force: true });
});

async function press(page) {
  const id = new URL(worker.url()).host;
  const session = await context.browser()?.newBrowserCDPSession() ?? (await context.newCDPSession(page));
  const page_ = await context.newCDPSession(page);
  const { targetInfo } = await page_.send("Target.getTargetInfo");
  const { targetInfos } = await page_.send("Target.getTargets", { filter: [{ type: "tab" }] }).catch(() => ({ targetInfos: [] }));
  const tab = targetInfos.find((t) => t.url === targetInfo.url);
  await session.send("Extensions.triggerAction", { id, targetId: (tab ?? targetInfo).targetId });
}

async function open() {
  const page = await context.newPage();
  await page.goto(url);
  await press(page);
  await page.waitForSelector("yusr-find", { state: "attached" });
  return page;
}

const marked = (page) =>
  page.evaluate(() => {
    const list = (n) => [...(CSS.highlights.get(n) ?? [])].map((r) => r.toString());
    return { all: list("yusr-all"), now: list("yusr-now") };
  });

async function search(page, words) {
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(words);
  await page.waitForTimeout(500);
  return marked(page);
}

test("finds Arabic however it was written, across tags, on a strict page", async () => {
  const page = await open();
  const got = await search(page, "احمد");
  assert.deepEqual(got.all, ["أَحْـمَدُ", "احمد"]);
  assert.deepEqual(got.now, ["أَحْـمَدُ"]);
  assert.deepEqual((await search(page, "2004")).all, ["٢٠٠٤", "2004"]);
  assert.equal((await search(page, "المكتبه")).all.length, 1);
  assert.deepEqual((await search(page, "ذهب احمد")).all, ["ذهب أَحْـمَدُ"]);
  assert.equal((await search(page, "علي السطر")).all.length, 1);
  assert.deepEqual((await search(page, "زرافة")).all, []);
  await page.close();
});

test("moves between matches, wraps around, and scrolls", async () => {
  const page = await open();
  await search(page, "احمد");
  await page.keyboard.press("Enter");
  assert.deepEqual((await marked(page)).now, ["احمد"]);
  await page.keyboard.press("Enter");
  assert.deepEqual((await marked(page)).now, ["أَحْـمَدُ"]);
  await page.keyboard.press("Shift+Enter");
  assert.deepEqual((await marked(page)).now, ["احمد"]);
  assert.deepEqual((await search(page, "بعيد")).all, ["بَعِيد"]);
  assert.ok((await page.evaluate(() => scrollY)) > 1000);
  await page.close();
});

test("leaves the page as it was", async () => {
  const page = await context.newPage();
  await page.goto(url);
  const first = await page.evaluate(() => document.documentElement.outerHTML);
  await press(page);
  await page.waitForSelector("yusr-find", { state: "attached" });
  await search(page, "احمد");
  await page.keyboard.press("Escape");
  assert.equal(await page.evaluate(() => document.documentElement.outerHTML), first);
  assert.deepEqual(await marked(page), { all: [], now: [] });
  await press(page);
  await page.waitForSelector("yusr-find", { state: "attached" });
  await page.waitForTimeout(400);
  assert.equal((await marked(page)).all.length, 2);
  await page.close();
});

test("strict and whole word switches work from the keyboard", async () => {
  const page = await open();
  assert.deepEqual((await search(page, "علي")).all, ["على", "علي"]);
  for (let i = 0; i < 4; i++) await page.keyboard.press("Tab");
  await page.keyboard.press("Space");
  await page.waitForTimeout(300);
  assert.deepEqual((await marked(page)).all, ["علي"]);
  await page.close();
});
