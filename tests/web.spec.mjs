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
  await get("plainBtn").click();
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
    if (id === "sample") await expect(page.locator("#lineList")).toBeVisible();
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
  await page.getByText("Character inspector", { exact: true }).click();
  await expect(el("scalars")).toContainText("U+0928");
  if (process.env.PREVIEW)
    await page.screenshot({ path: "docs/scratchpad.png", fullPage: true });
  await el("pdfTab").click();
  await el("sample").click();
  await expect(el("edit")).toHaveValue(/नेपाल सरकार/);
  await el("details").click();
  await expect(el("dates")).toContainText("AD");
  await page.keyboard.press("Escape");
  await el("plainBtn").click();
  await el("edit").selectText();
  await el("imeButton").click();
  await el("roman").fill("kaaryaalaya");
  await expect(el("phonetic")).toHaveText("कार्यालय");
  await el("insert").click();
  await expect(el("edit")).toHaveValue("कार्यालय");
});
test("line edits, linked highlights, searchable layout and saved collections", async ({
  page,
}, info) => {
  test.setTimeout(65000);
  await page.setViewportSize({ width: 1440, height: 980 });
  const el = (id) => page.locator("#" + id);
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("dialog", (d) => d.accept());
  await page.goto("/");
  await el("sample").click();
  await expect(el("overlay").locator("button").nth(1)).toBeVisible();
  await page.getByRole("button", { name: "Edit line 2", exact: true }).click();
  await page.getByLabel("Line replacement").fill("नेपाल सरकारको सूचना");
  await page.locator(".inlineForm .primary").click();
  await expect(el("lineList")).toContainText("नेपाल सरकारको सूचना");
  await expect(page.locator(".region.modified")).toHaveCount(1);
  await page.getByLabel("Check line 2", { exact: true }).click();
  await el("next").click();
  await el("beforeEdit").click();
  await expect(el("page")).toHaveValue("1");
  await expect(page.locator(".active.approved.modified")).toContainText("सूचना");
  await el("moreZoom").click();
  await expect(el("zoom")).toContainText("125%");
  await el("zoom").click();
  await page.getByRole("button", { name: "Edit line 4", exact: true }).click();
  await page.getByLabel("Replacement format").selectOption("Roman");
  await page.getByLabel("Line replacement").fill("kaaryaalaya");
  await expect(page.locator(".inlineForm .result")).toHaveText("कार्यालय");
  if (process.env.PREVIEW)
    await page.screenshot({ path: "docs/editing.png", fullPage: true });
  await page.locator(".inlineForm .link").first().click();
  await el("export").click();
  const promise = page.waitForEvent("download", { timeout: 16000 });
  await page.locator('[data-format="unicodePDF"]').click();
  const path = process.env.EXPORT_TEST
    ? process.env.EXPORT_TEST + "-layout.pdf"
    : info.outputPath("review.pdf");
  await (await promise).saveAs(path);
  expect((await readFile(path)).subarray(0, 4).toString()).toBe("%PDF");
  await el("domain").selectOption("Gazette");
  await el("checked").click();
  await el("keep").click();
  await expect(el("status")).toContainText("Saved locally");
  await el("back").click();
  await el("libTab").click();
  await el("filterDomain").selectOption("Gazette");
  await el("filterState").selectOption("edited");
  await el("libQ").fill("नेपाल");
  await expect(page.locator(".snippet mark").first()).toContainText("नेपाल");
  if (process.env.PREVIEW)
    await page.screenshot({ path: "docs/library.png", fullPage: true });
  await page.locator(".snippet").first().click();
  await expect(page.locator(".textRow.approved")).toContainText("सूचना");
  expect(errors).toEqual([]);
});
test("Lekha practice, word positions, custom crop, review and OCR correction pairs", async ({
  page,
}) => {
  test.setTimeout(60000);
  await page.setViewportSize({ width: 1440, height: 980 });
  const el = (id) => page.locator("#" + id);
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("dialog", (d) => d.accept());
  await page.goto("/");
  await el("scanDemo").click();
  await expect(el("scanText")).toHaveValue(/[\u0900-\u097f]/, {
    timeout: 18000,
  });
  await el("chips").locator("button:not(.unknown)").first().hover();
  await expect(el("wordRect")).toBeVisible();
  if (process.env.PREVIEW)
    await page.screenshot({ path: "docs/lekha.png", fullPage: false });
  const save = page.waitForEvent("download");
  await el("saveBoxes").click();
  const words = JSON.parse(await readFile(await (await save).path(), "utf8"));
  expect(words.recognition.accepted).toBeGreaterThan(4);
  const b = await el("scanView").boundingBox();
  await page.mouse.move(b.x + b.width * 0.05, b.y + b.height * 0.2);
  await page.mouse.down();
  await page.mouse.move(b.x + b.width * 0.95, b.y + b.height * 0.89);
  await page.mouse.up();
  await expect(el("cropRect")).toBeVisible();
  await el("runScan").click();
  await expect(el("applyScan")).toHaveText("Insert region");
  await el("clearCrop").click();
  await el("runScan").click();
  await expect(el("applyScan")).toHaveText("Use page text");
  await el("scanText").fill("सुधारिएको पाठ");
  await el("applyScan").click();
  await expect(el("edit")).toHaveValue("सुधारिएको पाठ");
  await el("checked").click();
  await el("export").click();
  const pairs = page.waitForEvent("download");
  await page.locator("[data-format=pairs]").click();
  const pair = JSON.parse(await readFile(await (await pairs).path(), "utf8"));
  expect(pair.input).toEqual(words.recognition.text);
  expect(pair.output).toEqual("सुधारिएको पाठ");
  expect(errors).toEqual([]);
});
test("quick review, selection and optional browser controls", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.tools = new Map();
    Object.defineProperty(navigator, "modelContext", {
      value: { registerTool: (t) => window.tools.set(t.name, t) },
    });
  });
  const el = (id) => page.locator("#" + id);
  await page.goto("/");
  await page.locator('button[data-open="dev"]').first().click();
  await el("workMcp").click();
  await page.keyboard.press("Escape");
  const call = (name, params = {}) =>
    page.evaluate(
      async ([name, params]) =>
        JSON.parse(
          (await window.tools.get("lipikhol_" + name).execute(params))
            .content[0].text,
        ),
      [name, params],
    );
  await el("sample").click();
  await expect(el("lineList")).toBeVisible();
  expect(
    (await call("review_state", { includeText: true })).lines,
  ).toBeUndefined();
  expect((await call("go_to_page", { page: 2 })).page).toBe(2);
  await call("go_to_page", { page: 1 });
  await call("select_text", { line: 2, start: 0, end: 5 });
  await expect(page.getByLabel("Line replacement")).toHaveValue("नेपाल");
  await page.getByLabel("Line replacement").press("Escape");
  await page.keyboard.press("v");
  await expect(page.locator(".textRow.approved")).toContainText("नेपाल सरकार");
  await page.keyboard.press("Shift+v");
  await expect(el("checked")).toContainText("Verified");
});
test("mobile OCR studio keeps the review controls reachable", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  await page.locator("#scanDemo").click();
  await expect(page.locator("#scanText")).toHaveValue(/[\u0900-\u097f]/);
  expect(
    await page
      .locator("#ocrStudio")
      .evaluate((d) => d.scrollWidth - d.clientWidth),
  ).toBeLessThan(2);
  const zip = page.waitForEvent("download");
  await page.locator("#trainingPair").click();
  const file = await zip;
  expect(file.suggestedFilename()).toMatch(/scan-1.zip/);
  if (process.env.EXPORT_TEST)
    await file.saveAs(process.env.EXPORT_TEST + "-train.zip");
});
test("comparison keeps a reviewed reading after general OCR", async ({
  page,
}) => {
  test.skip(!process.env.IMAGE_TEST);
  test.setTimeout(100000);
  const el = (id) => page.locator("#" + id);
  await page.goto("/");
  await el("scanDemo").click();
  await expect(el("scanText")).toHaveValue(/[\u0900-\u097f]/);
  await el("scanText").fill("समीक्षा");
  await el("ocrMethod").selectOption("standard");
  await el("runScan").click();
  await expect(el("scanNote")).toContainText("engine confidence", {
    timeout: 75000,
  });
  await expect(el("otherText")).toHaveText("समीक्षा");
  await el("swapReading").click();
  await expect(el("scanText")).toHaveValue("समीक्षा");
  await expect(el("otherText")).toContainText(/[\u0900-\u097f]/);
});
test("Preeti ink export with a reader-supplied font", async ({
  page,
}, info) => {
  test.skip(!process.env.PREETI_FILE);
  page.on("dialog", (d) => d.accept());
  await page.goto("/");
  await page.locator("#sample").click();
  await page.getByRole("button", { name: "Edit line 2", exact: true }).click();
  await page.getByLabel("Line replacement").fill("नेपाल");
  await page.locator(".inlineForm .primary").click();
  await page.locator("#export").click();
  await page.locator("#localTTF").setInputFiles(process.env.PREETI_FILE);
  const promise = page.waitForEvent("download", { timeout: 18000 });
  await page.locator("[data-format=ttfPDF]").click();
  const path = process.env.EXPORT_TEST
    ? process.env.EXPORT_TEST + "-legacy.pdf"
    : info.outputPath("legacy.pdf");
  await (await promise).saveAs(path);
  expect((await readFile(path)).subarray(0, 4).toString()).toBe("%PDF");
});
