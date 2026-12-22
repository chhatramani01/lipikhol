import { test, expect } from "@playwright/test";
import { readFile } from "node:fs/promises";
const $id = (p, id) => p.locator("#" + id);
test("review, edit, search, export and switch languages", async ({ page }) => {
  const failures = [],
    outside = [];
  page.on("pageerror", (e) => failures.push(e.message));
  page.on("request", (r) => {
    if (
      /^https?:/.test(r.url()) &&
      !r.url().startsWith("http://127.0.0.1:8361/")
    )
      outside.push(r.url());
  });
  const get = (id) => $id(page, id);
  await page.setViewportSize({ width: 1440, height: 980 });
  await page.goto("/");
  await page.evaluate(() => document.fonts.ready);
  if (process.env.PREVIEW)
    await page.screenshot({ path: "docs/preview.png", fullPage: true });
  await get("lang").click();
  await expect(get("title")).toContainText("युनिकोड");
  await get("lang").click();
  await get("textTab").click();
  await get("fill").click();
  await expect(get("target")).toHaveValue(/नेपाल सरकार/);
  await get("pdfTab").click();
  await get("sample").click();
  await expect(get("edit")).toHaveValue(/नेपाल सरकार/);
  await expect(
    page.locator('canvas[aria-label="Original page 1"]'),
  ).toBeVisible();
  if (process.env.PREVIEW)
    await page.screenshot({ path: "docs/review.png", fullPage: true });
  await get("query").fill("न्यायपालिका");
  await get("find").click();
  await expect(get("page")).toHaveValue("2");
  await get("edit").fill("चेक २०७४");
  await get("prev").click();
  await get("next").click();
  await expect(get("edit")).toHaveValue("चेक २०७४");
  await get("export").click();
  const download = page.waitForEvent("download");
  await page.getByText("Corpus · one record per page").click();
  const lines = (await readFile(await (await download).path(), "utf8"))
    .trim()
    .split("\n")
    .map(JSON.parse);
  expect(lines[1].text).toEqual("चेक २०७४");
  page.on("dialog", (d) => d.accept());
  await get("back").click();
  await get("picker").setInputFiles(["web/example.pdf", "web/example.pdf"]);
  await expect(get("zip")).toBeVisible();
  const archive = page.waitForEvent("download");
  await get("zip").click();
  expect((await archive).suggestedFilename()).toBe("lipikhol-corpus.zip");
  await get("inspect").click();
  await page.locator("#mappings select[data-name=Preeti]").selectOption("keep");
  await get("apply").click();
  await expect(get("edit")).toHaveValue(/g\]kfn/);
  await get("remove").click();
  await get("remove").click();
  await get("picker").setInputFiles({
    name: "bad.pdf",
    mimeType: "application/pdf",
    buffer: Buffer.from("invalid"),
  });
  await expect(get("progress")).toContainText("Expected a PDF");
  expect(failures).toEqual([]);
  expect(outside).toEqual([]);
});
test("mobile view has no horizontal overflow", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  await page.evaluate(() => document.fonts.ready);
  if (process.env.PREVIEW)
    await page.screenshot({ path: "docs/mobile.png", fullPage: true });
  for (const id of ["textTab", "pdfTab", "sample"]) {
    await page.locator("#" + id).click();
    if (id === "sample") await expect(page.locator("#edit")).toBeVisible();
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth),
    ).toBeLessThanOrEqual(390);
  }
});
test("on-device OCR", async ({ page }) => {
  test.setTimeout(100000);
  test.skip(!process.env.SCAN);
  page.on("pageerror", (e) => console.log(e.message));
  await page.goto("/");
  await page.locator("#picker").setInputFiles(process.env.SCAN);
  await expect(page.locator("#alerts")).toContainText("No embedded text");
  await page.locator("#ocr").click();
  await expect(page.locator("#edit")).toHaveValue(/[\u0900-\u097f]/, {
    timeout: 75000,
  });
  await expect(page.locator("#alerts")).toContainText("OCR transcription");
});
test("article import, local archive, verification, correction pairs and search", async ({
  page,
}) => {
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("dialog", (d) => d.accept());
  await page.goto("/");
  const el = (id) => page.locator("#" + id);
  await el("webTab").click();
  await el("clip").fill(
    '<article><p style="font-family:Preeti">g]kfn ;/sf/</p><script>throw Error("executed")</script><p>Legal text</p></article>',
  );
  await el("readClip").click();
  await expect(el("edit")).toHaveValue("नेपाल सरकार\nLegal text");
  await expect(el("raw")).toContainText("g]kfn");
  await el("edit").fill("नेपाल सरकार\nOfficial text");
  await el("checked").click();
  await el("keep").click();
  await expect(el("status")).toContainText("Saved locally");
  await el("back").click();
  await el("libTab").click();
  await el("libQ").fill("nepal");
  await el("shelf").getByText("article.html").click();
  await expect(el("edit")).toHaveValue(/Official text/);
  await expect(el("checked")).toContainText("Verified");
  await el("export").click();
  const save = page.waitForEvent("download");
  await page.locator("[data-format=pairs]").click();
  const pair = JSON.parse(await readFile(await (await save).path(), "utf8"));
  expect(pair.input).toContain("Legal text");
  expect(pair.output).toContain("Official text");
  expect(errors).toEqual([]);
});
test("online source, local text tools and opt-in assistance", async ({
  page,
}) => {
  await page.route("https://public.example/**", (r) =>
    r.fulfill({
      contentType: "text/html",
      headers: { "access-control-allow-origin": "*" },
      body: '<article><font face="Preeti">g]kfn</font></article>',
    }),
  );
  await page.route("https://model.example/**", (r) =>
    r.fulfill({
      headers: {
        "access-control-allow-origin": "*",
        "access-control-allow-headers": "content-type",
      },
      json: { choices: [{ message: { content: "Nepal" } }] },
    }),
  );
  await page.goto("/");
  const el = (id) => page.locator("#" + id);
  await el("textTab").click();
  await el("font").selectOption("AD");
  await el("fill").click();
  await expect(el("target")).toHaveValue("2081-04-15");
  await el("webTab").click();
  await el("url").fill("https://public.example/test");
  await el("fetchPage").click();
  await expect(el("edit")).toHaveValue("नेपाल");
  await el("utilities").click();
  await el("aiTools").click();
  await el("endpoint").fill("https://model.example/api");
  await el("model").fill("test");
  await el("purpose").selectOption("translate");
  page.on("dialog", (d) => d.accept());
  await el("sendAi").click();
  await expect(el("suggestion")).toHaveValue("Nepal");
  await el("accept").click();
  await expect(el("edit")).toHaveValue("नेपाल");
  await el("export").click();
  await expect(page.locator("[data-format=parallel]")).toBeVisible();
});
test("Word and searchable PDF exports", async ({ page }, info) => {
  await page.goto("/");
  page.on("dialog", (d) => d.accept());
  await page.locator("#sample").click();
  await expect(page.locator("#edit")).toHaveValue(/नेपाल सरकार/);
  for (const [format, ext] of [
    ["docx", "docx"],
    ["layer", "pdf"],
  ]) {
    await page.locator("#export").click();
    const promise = page.waitForEvent("download");
    await page.locator("[data-format=" + format + "]").click();
    const dl = await promise;
    const path = process.env.EXPORT_TEST
      ? process.env.EXPORT_TEST + "." + ext
      : info.outputPath("output." + ext);
    await dl.saveAs(path);
    if (format === "docx") {
      await page.locator("#picker").setInputFiles(path);
      await expect(page.locator("#fileList")).toHaveValue("1");
      await expect(page.locator("#edit")).toHaveValue(/नेपाल सरकार/);
      await page.locator("#remove").click();
    } else
      expect((await readFile(path)).subarray(0, 4).toString()).toEqual("%PDF");
  }
});
test("recognition of an uploaded image", async ({ page }) => {
  test.skip(!process.env.IMAGE_TEST);
  test.setTimeout(90000);
  await page.goto("/");
  await page.locator("#picker").setInputFiles(process.env.IMAGE_TEST);
  await expect(page.locator("#alerts")).toContainText("OCR transcription", {
    timeout: 75000,
  });
  await expect(page.locator("#edit")).toHaveValue(/[\u0900-\u097f]/);
});
test("date review, Roman input and character inspector", async ({ page }) => {
  const el = (id) => page.locator("#" + id);
  await page.goto("/");
  await el("textTab").click();
  await el("fill").click();
  await page.locator("summary").click();
  await expect(el("scalars")).toContainText("U+0928");
  await el("pdfTab").click();
  await el("sample").click();
  await expect(el("edit")).toHaveValue(/नेपाल सरकार/);
  await el("details").click();
  await expect(el("dates")).toContainText("AD");
  await page.keyboard.press("Escape");
  await el("edit").selectText();
  await el("imeButton").click();
  await el("roman").fill("kaaryaalaya");
  await expect(el("phonetic")).toHaveText("कार्यालय");
  await el("insert").click();
  await expect(el("edit")).toHaveValue("कार्यालय");
});
