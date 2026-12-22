const $ = (s) => document.querySelector(s),
  all = (s) => Array.from(document.querySelectorAll(s));
const paths = {
  globe:
    "M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0 M3 12h18M12 3c5 5 5 13 0 18-5-5-5-13 0-18",
  git: "M8 21v-3c-4 1-4-2-6-2m14 5v-4c0-1-.3-1.5-.8-1.8 3-.3 6-1.4 6-6 0-1.2-.5-2.3-1.3-3.1.2-1.1.2-2.1-.3-3.2-1.5.1-2.9.7-4 1.5a12 12 0 0 0-7.2 0C7.3 3.6 6 3 4.4 2.9c-.5 1.1-.5 2.1-.3 3.2a4.3 4.3 0 0 0-1.3 3.1c0 4.6 3 5.7 6 6A2.7 2.7 0 0 0 8 17v4",
  arrow: "M6 18 18 6M6 6h12v12",
  right: "M4 12h16m-6-6 6 6-6 6",
  left: "M20 12H4m6 6-6-6 6-6",
  up: "M12 20V4m-6 6 6-6 6 6",
  upload: "M12 15V3M7 8l5-5 5 5M4 14v5q0 2 2 2h12q2 0 2-2v-5",
  down: "M12 3v12M7 10l5 5 5-5M4 15v4q0 2 2 2h12q2 0 2-2v-4",
  pdf: "M5 4q0-2 2-2h7l5 5v13q0 2-2 2H7q-2 0-2-2zM14 2v6h5M9 12h6m-6 4h5",
  type: "M4 8V4h16v4M12 4v16m-4 0h8",
  shield: "M12 2 4 5v6c0 6 4 9 8 11 4-2 8-5 8-11V5zM8.5 12l2.3 2.4 5-5",
  copy: "M9 9h12v12H9zM5 15H3V3h12v2",
  plus: "M4 12h16M12 4v16",
  trash: "M3 6h18M5 6l1 15h12l1-15M9 6V3h6v3M10 10v7m4 0v-7",
  search: "M17 17l4 4M18 10.5a7.5 7.5 0 1 0-15 0 7.5 7.5 0 1 0 15 0",
  scan: "M3 8V3h5m8 0h5v5m0 8v5h-5m-8 0H3v-5m0-4h18",
  close: "M5 5l14 14M19 5 5 19",
};
paths.zoom = paths.search + "M7 10.5h7m-3.5-3.5v7";
function icon(k) {
  return (
    '<svg aria-hidden="true" viewBox="0 0 24 24"><path d="' +
    paths[k] +
    '"/></svg>'
  );
}
all("[data-i]").forEach((i) => (i.outerHTML = icon(i.dataset.i)));
let toastTimer;
function toast(s) {
  $("#toast").textContent = s;
  $("#toast").hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => ($("#toast").hidden = true), 3600);
}
function click(id, fn) {
  $(id).onclick = async (e) => {
    try {
      await fn(e);
    } catch (error) {
      toast(error.message);
    }
  };
}
function node(tag, txt, cls) {
  const n = document.createElement(tag);
  n.textContent = txt;
  if (cls) n.className = cls;
  return n;
}
for (const d of all("dialog")) {
  const close = node("button", "", "icon close");
  close.setAttribute("aria-label", "Close");
  close.innerHTML = icon("close");
  close.onclick = () => d.close();
  d.prepend(close);
  d.onclick = (e) => {
    if (e.target === d) {
      const r = d.getBoundingClientRect();
      if (
        e.clientX < r.left ||
        e.clientX > r.right ||
        e.clientY < r.top ||
        e.clientY > r.bottom
      )
        d.close();
    }
  };
}
all("[data-open]").forEach(
  (b) => (b.onclick = () => $("#" + b.dataset.open).showModal()),
);
let ne = false;
const title = $("#title").innerHTML;
click("#lang", () => {
  ne = !ne;
  document.documentElement.lang = ne ? "ne" : "en";
  all("[data-ne]").forEach((e) => {
    e.dataset.en ??= e.textContent;
    e.textContent = ne ? e.dataset.ne : e.dataset.en;
  });
  $("#title").innerHTML = ne
    ? "नेपाली पीडीएफबाट<br><em>युनिकोड पाठ।</em>"
    : title;
  $("#lang span").textContent = ne ? "English" : "नेपाली";
});
async function copy(value) {
  if (!value) return toast("Nothing to copy yet.");
  try {
    await navigator.clipboard.writeText(value);
  } catch {
    const field = node("textarea", value);
    ($("dialog[open]") || document.body).append(field);
    field.select();
    const ok = document.execCommand("copy");
    field.remove();
    if (!ok) throw Error("Select the text and copy manually.");
  }
  toast(ne ? "प्रतिलिपि बनाइयो" : "Copied to clipboard");
}
click("#copyInstall", async () => {
  await copy($("#install").textContent);
  $("#copyInstall").textContent = "Copied";
  setTimeout(
    () => ($("#copyInstall").textContent = "Copy install command"),
    2000,
  );
});
const families = [
  "Preeti",
  "Kantipur",
  "Himali",
  "Sagarmatha",
  "Kanchan",
  "PCS",
  "Siddhi",
  "Himali1993",
];
for (const f of families) $("#font").add(new Option(f, f));
let serial = 0,
  worker;
const pending = new Map();
function stop(reason) {
  worker?.terminate();
  worker = null;
  for (const { reject, timer } of pending.values()) {
    clearTimeout(timer);
    reject(Error(reason));
  }
  pending.clear();
}
function run(input, options = {}) {
  if (!worker) {
    worker = new Worker(new URL("./worker.js", import.meta.url), {
      type: "module",
    });
    worker.onmessage = ({ data: { id, report, error } }) => {
      const task = pending.get(id);
      if (!task) return;
      clearTimeout(task.timer);
      pending.delete(id);
      if (error) task.reject(Error(error));
      else task.resolve(report);
    };
    worker.onerror = () => stop("Converter could not start. Reload this page.");
  }
  const id = ++serial;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(
      () => stop("Conversion timed out. Split the document and retry."),
      90000,
    );
    pending.set(id, { resolve, reject, timer });
    worker.postMessage({ id, input, options });
  });
}
function tab(text) {
  for (const [sel, on] of [
    ["#pdfTab", !text],
    ["#textTab", text],
  ]) {
    $(sel).classList.toggle("selected", on);
    $(sel).setAttribute("aria-pressed", on);
  }
  $("#pdfPanel").hidden = text;
  $("#typePanel").hidden = !text;
  if (text) $("#source").focus();
}
click("#pdfTab", () => tab(false));
click("#textTab", () => tab(true));
let debounce,
  revision = 0;
function type() {
  const id = ++revision;
  clearTimeout(debounce);
  const s = $("#source").value;
  $("#target").value = "";
  if (!s) return;
  debounce = setTimeout(async () => {
    try {
      const r = await run(s, { font: $("#font").value });
      if (id === revision) $("#target").value = r.text;
    } catch (e) {
      toast(e.message);
    }
  }, 100);
}
$("#source").oninput = $("#font").onchange = type;
click("#fill", () => {
  $("#source").value = "g]kfn ;/sf/\ng]kfnsf] ;+ljwfg\nsfof{no";
  type();
});
click("#copyText", () => copy($("#target").value));
click("#clear", () => {
  $("#source").value = "";
  type();
  $("#source").focus();
});
const docs = [];
let current,
  generation = 0,
  renderId = 0,
  bulk = false,
  scanning = false;
const page = () => current.report.pages[current.index];
const modified = (d) => d?.report?.pages.some((p) => p.edited || p.ocr);
const changed = () => docs.some(modified);
window.addEventListener("beforeunload", (e) => {
  if (changed()) {
    e.preventDefault();
    e.returnValue = "";
  }
});
function home() {
  if (
    changed() &&
    !confirm("Discard page edits and OCR text? Export first to keep a copy.")
  )
    return;
  generation++;
  renderId++;
  stop("Cancelled");
  current?.pdf?.destroy();
  docs.length = 0;
  current = null;
  bulk = false;
  $("#work").hidden = true;
  $("#intro").hidden = false;
  $("#progress").textContent = "";
  tab(false);
}
click("#home", home);
click("#back", home);
click("#browse", () => $("#picker").click());
click("#new", () => $("#picker").click());
$("#picker").onchange = (e) => {
  const files = [...e.target.files];
  e.target.value = "";
  add(files);
};
const drop = $("#drop");
drop.onclick = (e) => {
  if (!e.target.closest("button")) $("#picker").click();
};
for (const name of ["dragover", "dragleave", "drop"])
  drop.addEventListener(name, (e) => {
    e.preventDefault();
    drop.classList.toggle("over", name === "dragover");
    if (name === "drop") add([...e.dataTransfer.files]);
  });
click("#sample", async () => {
  const r = await fetch("./example.pdf");
  if (!r.ok) throw Error("Sample unavailable");
  await add([
    new File([await r.blob()], "Legacy-sample.pdf", {
      type: "application/pdf",
    }),
  ]);
});
function list() {
  const el = $("#fileList");
  el.replaceChildren();
  docs.forEach((d, i) =>
    el.add(new Option(d.file.name + (d.error ? " · Error" : ""), i)),
  );
  el.selectedIndex = docs.indexOf(current);
  $("#zip").hidden = docs.filter((d) => d.report).length < 2;
  $("#new").disabled =
    $("#remove").disabled =
    $("#fileList").disabled =
    $("#apply").disabled =
      bulk || scanning;
  $("#zip").disabled = bulk || scanning;
}
async function add(files) {
  if (!files.length || bulk || scanning) return;
  const total = [...docs.map((d) => d.file), ...files].reduce(
    (a, f) => a + f.size,
    0,
  );
  if (total > 128 * 1024 * 1024 || docs.length + files.length > 50)
    return toast("Choose up to 50 documents totaling at most 128 MiB.");
  const id = ++generation;
  bulk = true;
  $("#work").hidden = false;
  $("#intro").hidden = true;
  $("#review").hidden = true;
  $("#export").disabled = true;
  const first = docs.length;
  for (const file of files) {
    const d = { file, index: 0, overrides: {} };
    docs.push(d);
    list();
    $("#progress").textContent =
      "Reading " +
      file.name +
      " · " +
      (docs.length - first) +
      " / " +
      files.length;
    try {
      if (file.size > 64 * 1024 ** 2) throw Error("File exceeds 64 MiB.");
      d.report = await run(file);
    } catch (e) {
      d.error = e.message;
    }
    if (generation !== id) return;
  }
  bulk = false;
  select(docs.slice(first).find((d) => d.report) ?? docs[first]);
}
function select(d) {
  if (current !== d && current?.pdf) {
    current.pdf.destroy();
    current.pdf = null;
  }
  current = d;
  list();
  $("#query").value = "";
  $("#review").hidden = !d.report;
  $("#export").disabled = !d.report;
  $("#progress").textContent = d.error || "";
  if (d.report) show();
}
$("#fileList").onchange = (e) => select(docs[+e.target.value]);
click("#remove", () => {
  if (
    modified(current) &&
    !confirm("Remove the document and discard its changes?")
  )
    return;
  docs.splice(docs.indexOf(current), 1);
  if (!docs.length) return home();
  select(docs[0]);
});
async function render(d, index, high = false) {
  const lib = await import("./vendor/pdf.min.mjs");
  lib.GlobalWorkerOptions.workerSrc = new URL(
    "./vendor/pdf.worker.min.mjs",
    import.meta.url,
  ).href;
  const abs = (dir) => new URL("./vendor/" + dir + "/", import.meta.url).href;
  if (!d.pdf)
    d.pdf = lib.getDocument({
      data: new Uint8Array(await d.file.arrayBuffer()),
      isEvalSupported: false,
      standardFontDataUrl: abs("standard_fonts"),
      wasmUrl: abs("wasm"),
      useSystemFonts: true,
    });
  const pdf = await d.pdf.promise;
  const p = await pdf.getPage(index + 1),
    native = p.getViewport({ scale: 1 });
  const scale = Math.min(
    high ? 3 : 2,
    (high ? 3400 : 1650) / Math.max(native.width, native.height),
  );
  const viewport = p.getViewport({ scale });
  const canvas = document.createElement("canvas");
  canvas.width = viewport.width;
  canvas.height = viewport.height;
  await p.render({ canvasContext: canvas.getContext("2d"), viewport }).promise;
  return canvas;
}
function rawText(p) {
  let last = 0;
  return p.spans
    .map((r) => {
      const s = (last && last !== r.line ? "\n" : "") + r.raw;
      last = r.line;
      return s;
    })
    .join("");
}
function raw(yes) {
  $("#raw").hidden = !yes;
  $("canvas").hidden = yes;
  $("#rawBtn").textContent = yes ? "Page image" : "Raw text";
  $("#zoom").disabled = yes;
}
click("#rawBtn", () => raw($("#raw").hidden));
click("#zoom", () => $(".viewer").classList.toggle("zoom"));
function meta() {
  const p = page();
  $("#count").textContent =
    p.text.trim().split(/\s+/).filter(Boolean).length +
    " words · " +
    new Set(p.spans.map((r) => r.font)).size +
    " fonts";
  $("#status").textContent =
    (p.edited ? "Edited · " : "") + (p.ocr ? "OCR · " : "") + "In memory";
  const n = current.report.pages.filter((x) => x.warnings.length).length;
  $("#flags").textContent = n ? n + " to review →" : "No flags";
  $("#flags").disabled = !n;
  $("#alerts").hidden = !p.warnings.length;
  $("#alerts").textContent = p.warnings.join(" ");
}
async function show() {
  const d = current,
    p = page(),
    id = ++renderId;
  $("#page").max = d.report.pages.length;
  $("#page").value = p.number;
  $("#pages").textContent = "/ " + d.report.pages.length;
  $("#prev").disabled = !d.index;
  $("#next").disabled = p.number === d.report.pages.length;
  $("#edit").value = p.text;
  $("#edit").scrollTop = 0;
  $("#edit").placeholder = "No embedded text. Try OCR for this page.";
  $("#raw").textContent = rawText(p) || "No embedded text";
  raw(false);
  meta();
  $(".viewer").scrollTop = 0;
  const blank = document.createElement("canvas");
  blank.setAttribute("aria-label", "Loading PDF page");
  $("canvas").replaceWith(blank);
  try {
    const img = await render(d, d.index);
    if (id !== renderId) return;
    img.setAttribute("aria-label", "Original page " + p.number);
    img.hidden = !$("#raw").hidden;
    $("canvas").replaceWith(img);
  } catch {
    if (id === renderId) {
      raw(true);
      toast("Page preview unavailable. Showing extracted codes.");
    }
  }
}
function go(i) {
  if (!current?.report || scanning) return;
  current.index = Math.min(Math.max(0, i), current.report.pages.length - 1);
  show();
}
click("#prev", () => go(current.index - 1));
click("#next", () => go(current.index + 1));
$("#page").onchange = (e) => go(Math.trunc(+e.target.value || 1) - 1);
click("#flags", () => {
  for (let j = 1; j <= current.report.pages.length; j++) {
    const i = (current.index + j) % current.report.pages.length;
    if (current.report.pages[i].warnings.length) return go(i);
  }
});
$("#edit").oninput = (e) => {
  const p = page();
  p.original ??= p.text;
  p.text = e.target.value;
  p.edited = p.text !== p.original;
  meta();
};
click("#copyPage", () => copy(page().text));
click("#reset", () => {
  const p = page();
  if (p.original === undefined) return;
  if (!confirm("Restore this page to its first extraction?")) return;
  p.text = p.original;
  p.warnings = p.previousWarnings ?? p.warnings;
  delete p.original;
  delete p.edited;
  delete p.ocr;
  show();
});
let hit = -1,
  prevSearch = "";
function find() {
  const q = $("#query").value.trim().toLowerCase();
  if (!q || scanning) return;
  const pages = current.report.pages;
  if (q !== prevSearch) hit = -1;
  prevSearch = q;
  for (let j = 0; j <= pages.length; j++) {
    const i = (current.index + j) % pages.length,
      start = j === 0 ? hit + 1 : 0;
    const at = pages[i].text.toLowerCase().indexOf(q, start);
    if (at < 0) continue;
    if (i !== current.index) go(i);
    hit = at;
    const e = $("#edit");
    e.focus();
    e.setSelectionRange(at, at + q.length);
    const fraction =
      pages[i].text.slice(0, at).split("\n").length /
      pages[i].text.split("\n").length;
    e.scrollTop = e.scrollHeight * fraction - e.clientHeight / 2;
    return;
  }
  toast("No matches found.");
}
click("#find", find);
$("#query").onkeydown = (e) => {
  if (e.key === "Enter") find();
};
click("#inspect", () => {
  const rows = new Map();
  for (const p of current.report.pages)
    for (const r of p.spans) rows.set(r.font, r.decoder || "Keep");
  const box = $("#mappings");
  box.replaceChildren();
  for (const [name, auto] of rows) {
    const label = node("label", name);
    const el = node("select", "");
    el.dataset.name = name;
    el.add(new Option("Auto · " + auto, ""));
    el.add(new Option("Keep", "keep"));
    for (const f of families) el.add(new Option(f, f));
    el.value = current.overrides[name] || "";
    label.append(el);
    box.append(label);
  }
  if (!rows.size) box.textContent = "No font runs found. Try OCR.";
  $("#apply").hidden = !rows.size;
  $("#fonts").showModal();
});
click("#apply", async () => {
  if (
    modified(current) &&
    !confirm("Reprocess this file and discard all edits?")
  )
    return;
  const overrides = Object.fromEntries(
    all("#mappings select")
      .filter((el) => el.value)
      .map((el) => [el.dataset.name, el.value]),
  );
  $("#fonts").close();
  const d = current;
  bulk = true;
  list();
  $("#review").hidden = true;
  $("#progress").textContent = "Applying mappings…";
  try {
    d.report = await run(d.file, { overrides });
    d.overrides = overrides;
  } finally {
    if (current === d) {
      bulk = false;
      select(d);
    }
  }
});
click("#ocr", async () => {
  const d = current,
    p = page();
  if (
    scanning ||
    (p.text &&
      !confirm(
        "Replace this page with OCR? Check dates and figures carefully. Reset restores the first extraction.",
      ))
  )
    return;
  scanning = true;
  list();
  $("#edit").readOnly = true;
  $("#ocr").disabled = true;
  $("#reset").disabled = true;
  $("#progress").textContent = "Loading Nepali and English OCR…";
  let ocr;
  try {
    const { default: T } = await import("./vendor/ocr/tesseract.esm.min.js");
    const base = new URL("./vendor/ocr/", import.meta.url).href;
    const canvas = await render(d, d.index, true);
    ocr = await T.createWorker(["nep", "eng"], 1, {
      workerPath: base + "worker.min.js",
      corePath: base + "tesseract-core-lstm.wasm.js",
      langPath: base,
      cacheMethod: "none",
      workerBlobURL: false,
      logger: (m) => {
        if (current === d && m.status === "recognizing text")
          $("#progress").textContent =
            "Reading scan · " + Math.round(100 * m.progress) + "%";
      },
    });
    const { data } = await ocr.recognize(canvas);
    if (!data.text.trim())
      throw Error("OCR found no text. Check the original page.");
    p.original ??= p.text;
    p.previousWarnings ??= p.warnings;
    p.text = data.text.trim();
    p.ocr = "nep+eng";
    p.warnings = ["OCR transcription. Verify names, dates and numbers."];
    p.edited = false;
    if (current === d) show();
  } finally {
    scanning = false;
    list();
    $("#edit").readOnly = false;
    $("#ocr").disabled = false;
    $("#reset").disabled = false;
    if (current === d) $("#progress").textContent = "";
    await ocr?.terminate();
  }
});
function save(data, name, mime = "text/plain;charset=utf-8") {
  const url = URL.createObjectURL(new Blob([data], { type: mime }));
  const a = node("a", "");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 30000);
}
const stem = (d) =>
  d.file.name.replace(/\.pdf$/i, "").replace(/[\\/:*?"<>|]/g, "_");
function serialize(d, type) {
  const pages = d.report.pages;
  if (type === "json")
    return JSON.stringify(
      { source: d.file.name, overrides: d.overrides, ...d.report },
      null,
      2,
    );
  if (type === "jsonl")
    return (
      pages
        .map((p) =>
          JSON.stringify({
            source: d.file.name,
            sha256: d.report.sha256,
            page: p.number,
            text: p.text,
            warnings: p.warnings,
            ocr: p.ocr || null,
            edited: !!p.edited,
          }),
        )
        .join("\n") + "\n"
    );
  if (type === "md")
    return pages
      .map((p) => "## Page " + p.number + "\n\n" + p.text)
      .join("\n\n");
  return pages.map((p) => p.text).join("\n\f\n");
}
for (const [label, ext] of [
  ["Plain text", "txt"],
  ["Markdown", "md"],
  ["Corpus · one record per page", "jsonl"],
  ["Audit · includes original text", "json"],
  ["Print / Save PDF · reflowed", "pdf"],
]) {
  const b = node("button", label, "outline");
  b.onclick = () => {
    $("#download").close();
    if (ext === "pdf") {
      const box = $("#print");
      box.replaceChildren();
      for (const p of current.report.pages) {
        const a = node("article", p.text);
        a.prepend(node("small", current.file.name + " · " + p.number));
        box.append(a);
      }
      window.print();
      box.replaceChildren();
      return;
    }
    save(serialize(current, ext), stem(current) + "-unicode." + ext);
  };
  $("#formats").append(b);
}
click("#export", () => $("#download").showModal());
click("#zip", async () => {
  const { zipSync, strToU8 } = await import("./vendor/zip.mjs");
  const data = {};
  docs.forEach((d, i) => {
    if (d.report)
      data[i + 1 + "-" + stem(d) + ".jsonl"] = strToU8(serialize(d, "jsonl"));
  });
  data["manifest.json"] = strToU8(
    JSON.stringify(
      docs.map((d) => ({
        source: d.file.name,
        sha256: d.report?.sha256,
        error: d.error,
      })),
      null,
      2,
    ),
  );
  save(zipSync(data, { level: 3 }), "lipikhol-corpus.zip", "application/zip");
});
