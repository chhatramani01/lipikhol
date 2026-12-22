// Repaint on a copy only. Each affected line must still map to the same
// baseline. Refuse unsupported rewrites instead of silently shifting edits.
let chosen, legacy;
async function loadPreeti() {
  const file = document.querySelector("#localTTF").files[0];
  if (!file)
    throw Error(
      "Select your local Preeti font under the export options first.",
    );
  if (file === chosen) return;
  if (file.size > 8 * 1024 * 1024) throw Error("Use a font under 8 MiB.");
  const face = new FontFace("ReviewPreeti", await file.arrayBuffer());
  await face.load();
  if (legacy) document.fonts.delete(legacy);
  chosen = file;
  legacy = face;
  document.fonts.add(face);
}
export async function paintLayout(canvas, p, boxes, kind, run) {
  const lines = p.text.split("\n"),
    before = (p.original ?? p.text).split("\n");
  if (
    p.ocr ||
    p.rotation ||
    boxes.length !== lines.length ||
    before.length !== lines.length ||
    canvas.view?.rotation !== 0
  )
    throw Error(
      "Page " +
        p.number +
        " needs a reflowed export. Use Print for scans, rotations and changed line counts.",
    );
  const ctx = canvas.getContext("2d"),
    ttf = kind === "ttfPDF";
  if (ttf) await loadPreeti();
  else await document.fonts.load("22px Deva", "नेपाल");
  const jobs = [];
  for (let j = 0; j < lines.length; j++) {
    const value = lines[j];
    if (value === before[j] && (ttf || !/[\u0900-\u097f]/.test(value)))
      continue;
    const b = boxes[j];
    if (!b) throw Error("No geometry for line " + (j + 1));
    const x = b.x * canvas.width,
      y = b.y * canvas.height,
      w = b.w * canvas.width,
      h = b.h * canvas.height;
    if (x < 0 || y < 0 || w < 1 || h < 1)
      throw Error("Invalid line position. Use Print for this document.");
    const old = ttf && /[\u0900-\u097f]/.test(value);
    if (old && /[a-zA-Z0-9]/.test(value))
      throw Error(
        "Mixed Latin and Nepali in an edited line. Choose Unicode PDF.",
      );
    const text = old ? (await run(value, { font: "PreetiOut" })).text : value;
    if (old && (await run(text, { font: "Preeti" })).text !== value)
      throw Error(
        "This edit cannot safely round-trip through Preeti. Choose Unicode PDF.",
      );
    const style = old ? "ReviewPreeti" : "Deva, Inter, sans-serif";
    const font = (size) => size + "px " + style;
    ctx.font = font(h * 0.84);
    const width = ctx.measureText(text).width;
    const maxWidth = Math.min(canvas.width * 0.965 - x, Math.max(w, w * 1.25));
    const scale = Math.min(1, maxWidth / Math.max(width, 1));
    if (scale < 0.54)
      throw Error(
        "Line " +
          (j + 1) +
          " is too long to fit. Shorten the edit or use Print.",
      );
    jobs.push({ x, y, w, h, style: font(h * 0.84 * scale), text });
  }
  for (const { x, y, w, h } of jobs) {
    ctx.fillStyle = "white";
    ctx.fillRect(x - 1, y - 1, w + 3, h + 2);
  }
  for (const { x, y, h, style, text } of jobs) {
    ctx.fillStyle = "#141820";
    ctx.font = style;
    ctx.fillText(text, x, y + h * 0.76);
  }
}
export function bilingual(d, box) {
  box.replaceChildren();
  for (const p of d.report.pages) {
    const a = document.createElement("article"),
      title = document.createElement("small"),
      pair = document.createElement("div");
    title.textContent = d.file.name + " · " + p.number;
    pair.className = "paired";
    for (const [i, s] of [
      p.text,
      p.translation || "Translation unavailable",
    ].entries()) {
      const section = document.createElement("section");
      section.lang = i === 0 ? "ne" : "en";
      section.textContent = s;
      pair.append(section);
    }
    a.append(title, pair);
    box.append(a);
  }
  window.print();
  box.replaceChildren();
}
