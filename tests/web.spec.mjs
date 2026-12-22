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
