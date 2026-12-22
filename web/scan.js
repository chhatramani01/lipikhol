// The OCR studio owns a separate preview. Source text is untouched until Apply.
export function installLab({
  $,
  click,
  save,
  copy,
  run,
  page,
  getDoc,
  render,
  show,
  toast,
  add,
  busy,
}) {
  const modal = $("#ocrStudio"),
    view = $("#scanView"),
    field = $("#scanText"),
    info = $("#scanNote");
  let source,
    crop,
    start,
    session = 0,
    result,
    resultCrop,
    recognizing = false,
    resultCanvas,
    prior,
    description;
  function snapshot() {
    if (!result) return null;
    return {
      result,
      crop: resultCrop,
      canvas: resultCanvas,
      text: field.value,
      description,
    };
  }
  function refreshComparison() {
    $("#alternative").hidden = !prior;
    $("#otherText").textContent = prior?.text || "";
    $("#otherName").textContent = prior
      ? (prior.result.engine === "lekha" ? "Lekha" : "General OCR") +
        (prior.crop ? " · region" : " · page")
      : "";
  }
  function display(state) {
    clear();
    result = state.result;
    resultCrop = state.crop;
    resultCanvas = state.canvas;
    description = state.description;
    field.value = state.text;
    info.textContent = description;
    $("#ocrMethod").value = result.engine;
    if (result.words) chipList(result);
    $("#saveBoxes").disabled = !result.words?.length;
    $("#applyScan").disabled = $("#trainingPair").disabled =
      !field.value.trim();
    $("#applyScan").textContent = resultCrop
      ? "Insert region"
      : "Use page text";
    position($("#cropRect"), resultCrop);
    crop = resultCrop;
    refreshComparison();
  }
  $("#swapReading").onclick = () => {
    if (!prior || recognizing) return;
    const old = prior;
    prior = snapshot();
    display(old);
  };
  click("#trainingPair", async () => {
    const state = snapshot();
    if (!state?.text.trim()) return;
    const d = getDoc(),
      p = page();
    const { zipSync, strToU8 } = await import("./vendor/zip.mjs");
    const png = await new Promise((res) =>
      state.canvas.toBlob(res, "image/png"),
    );
    if (!png) throw Error("Failed to encode this image.");
    const record = {
      image: "scan.png",
      width: state.canvas.width,
      height: state.canvas.height,
      source_sha256: d.report.sha256,
      page: p.number,
      rotation: p.rotation || 0,
      region: state.crop,
      engine: state.result.engine,
      raw: state.result.text,
      text: state.text,
      edited: state.text !== state.result.text,
      verified: false,
    };
    const bytes = zipSync(
      {
        "scan.png": new Uint8Array(await png.arrayBuffer()),
        "labels.jsonl": strToU8(JSON.stringify(record) + "\n"),
      },
      { level: 1 },
    );
    save(bytes, "lipikhol-scan-" + p.number + ".zip", "application/zip");
  });
  function position(el, box) {
    el.hidden = !box;
    if (box)
      Object.assign(el.style, {
        left: box.x * 100 + "%",
        top: box.y * 100 + "%",
        width: box.w * 100 + "%",
        height: box.h * 100 + "%",
      });
  }
  function clear() {
    field.value = "";
    result = null;
    resultCanvas = null;
    $("#trainingPair").disabled = true;
    resultCrop = null;
    $("#chips").replaceChildren();
    $("#applyScan").disabled = $("#saveBoxes").disabled = true;
    position($("#wordRect"), null);
  }
  function point(e) {
    const b = view.getBoundingClientRect(),
      clip = (x) => Math.max(0, Math.min(1, x));
    return {
      x: clip((e.clientX - b.left) / b.width),
      y: clip((e.clientY - b.top) / b.height),
    };
  }
  view.onpointerdown = (e) => {
    if (!source || recognizing) return;
    view.setPointerCapture(e.pointerId);
    start = point(e);
    crop = null;
    position($("#cropRect"), null);
  };
  view.onpointermove = (e) => {
    if (!start) return;
    const p = point(e);
    crop = {
      x: Math.min(p.x, start.x),
      y: Math.min(p.y, start.y),
      w: Math.abs(p.x - start.x),
      h: Math.abs(p.y - start.y),
    };
    position($("#cropRect"), crop);
  };
  view.onpointerup = view.onpointercancel = () => {
    if (!start) return;
    start = null;
    if (!crop || crop.w < 0.01 || crop.h < 0.01) crop = null;
    position($("#cropRect"), crop);
    info.textContent = crop
      ? "Region selected. Choose Read scan."
      : "Whole page selected.";
  };
  $("#clearCrop").onclick = () => {
    crop = start = null;
    position($("#cropRect"), null);
    position($("#wordRect"), null);
    info.textContent = "Whole page selected.";
  };
  function chipList(data) {
    const holder = $("#chips");
    holder.replaceChildren();
    let line = 0;
    for (const word of data.words) {
      const chip = document.createElement("button");
      chip.textContent = word.text;
      if (word.line !== line) {
        holder.append(document.createElement("br"));
        line = word.line;
      }
      chip.className = word.text === "□" ? "unknown" : "";
      chip.onclick = chip.onpointerenter = () => {
        const [x, y, w, h] = word.bbox,
          b = resultCrop || { x: 0, y: 0, w: 1, h: 1 };
        position($("#wordRect"), {
          x: b.x + (b.w * x) / data.width,
          y: b.y + (b.h * y) / data.height,
          w: (b.w * w) / data.width,
          h: (b.h * h) / data.height,
        });
      };
      holder.append(chip);
    }
  }
  async function read() {
    if (!source || recognizing) return;
    const id = session,
      method = $("#ocrMethod").value,
      b = crop || { x: 0, y: 0, w: 1, h: 1 };
    const canvas = document.createElement("canvas");
    canvas.width = Math.round(source.width * b.w);
    canvas.height = Math.round(source.height * b.h);
    const ctx = canvas.getContext("2d", { willReadFrequently: true });
    ctx.drawImage(
      source,
      -Math.round(source.width * b.x),
      -Math.round(source.height * b.y),
    );
    let worker;
    try {
      prior = snapshot() || prior;
      refreshComparison();
      recognizing = true;
      $("#runScan").disabled = true;
      $("#ocrMethod").disabled = true;
      clear();
      resultCrop = crop ? { ...crop } : null;
      info.textContent = "Reading the selected image…";
      if (method === "lekha") {
        const p = ctx.getImageData(0, 0, canvas.width, canvas.height).data,
          g = new Uint8Array(canvas.width * canvas.height);
        for (let i = 0; i < g.length; i++)
          g[i] = (p[4 * i] * 77 + p[4 * i + 1] * 150 + p[4 * i + 2] * 29) >> 8;
        const data = await run(new Blob([g]), {
          scan: [canvas.width, canvas.height],
        });
        if (id !== session) return;
        result = data;
        chipList(data);
        field.value = data.text;
        info.textContent =
          "Lekha · " +
          data.accepted +
          " of " +
          data.words.length +
          " regions recognized. □ means unknown. Select a word to locate it.";
        $("#saveBoxes").disabled = !data.words.length;
      } else {
        const { default: T } =
          await import("./vendor/ocr/tesseract.esm.min.js");
        const base = new URL("./vendor/ocr/", import.meta.url).href;
        worker = await T.createWorker(["nep", "eng"], 1, {
          workerPath: base + "worker.min.js",
          corePath: base + "tesseract-core-lstm.wasm.js",
          langPath: base,
          cacheMethod: "none",
          workerBlobURL: false,
          logger: (m) => {
            if (id === session && m.status === "recognizing text")
              info.textContent =
                "General OCR · " + Math.round(m.progress * 100) + "%";
          },
        });
        if (id !== session) return;
        const { data } = await worker.recognize(canvas);
        if (id !== session) return;
        field.value = data.text.trim();
        result = { text: field.value, confidence: data.confidence };
        info.textContent = field.value
          ? "General OCR · " +
            data.confidence +
            "% engine confidence. Check names and numbers."
          : "No text detected. Try a larger area.";
      }
      resultCanvas = canvas;
      description = info.textContent;
      result.engine = method;
      $("#trainingPair").disabled = $("#applyScan").disabled =
        !field.value.trim();
      $("#applyScan").textContent = resultCrop
        ? "Insert region"
        : "Use page text";
    } catch (e) {
      if (id === session) info.textContent = e.message;
    } finally {
      recognizing = false;
      $("#runScan").disabled = false;
      $("#ocrMethod").disabled = false;
      await worker?.terminate();
    }
  }
  field.oninput = () =>
    ($("#trainingPair").disabled = $("#applyScan").disabled =
      !result || !field.value.trim());
  $("#runScan").onclick = read;
  async function open(auto = false) {
    if (busy() || !getDoc()?.report) return;
    const id = ++session;
    source = crop = start = prior = null;
    clear();
    refreshComparison();
    $("#ocrMethod").value = "standard";
    $("#scanImg").removeAttribute("src");
    position($("#cropRect"), null);
    modal.showModal();
    info.textContent = "Rendering source…";
    const d = getDoc(),
      im = await render(d, d.index, true);
    if (id !== session) return;
    source = im;
    $("#scanImg").src = source.toDataURL("image/png");
    info.textContent =
      "Drag to select a region, or read the whole page. Check all names and numbers.";
    if (auto) {
      $("#ocrMethod").value = "lekha";
      await read();
    }
  }
  modal.onclose = () => {
    session++;
    source = prior = null;
    clear();
    refreshComparison();
    $("#scanImg").removeAttribute("src");
  };
  click("#lab", () => open());
  click("#copyScan", () => copy(field.value));
  click("#saveBoxes", () =>
    save(
      JSON.stringify(
        {
          source: getDoc().report.sha256,
          page: page().number,
          region: resultCrop,
          recognition: result,
          reviewedText: field.value,
        },
        null,
        2,
      ),
      "lekha-words.json",
      "application/json",
    ),
  );
  click("#applyScan", () => {
    if (!result || !field.value.trim()) return;
    const p = page(),
      e = $("#edit");
    if (resultCrop) {
      const a = e.selectionStart,
        b = e.selectionEnd;
      if (
        !confirm(
          a === b
            ? "Insert this region at the text cursor?"
            : "Replace the selected text with this region?",
        )
      )
        return;
      e.setRangeText(field.value, a, b, "select");
      e.dispatchEvent(new Event("input"));
      (p.regions ??= []).push({
        region: resultCrop,
        ocr: result.engine,
        text: field.value,
      });
    } else {
      if (p.text && !confirm("Replace page text with the reviewed OCR result?"))
        return;
      p.original ??= p.text;
      p.previousWarnings ??= p.warnings;
      p.ocr = result.engine === "lekha" ? "lekha" : "nep+eng";
      p.ocrBaseline = result.text;
      p.text = field.value;
      p.edited = p.text !== p.ocrBaseline;
      p.recognition = result.words ? result : undefined;
      p.confidence = result.confidence;
      p.warnings = [
        p.ocr === "lekha"
          ? "Lekha is experimental. □ marks unknown text. Check all words."
          : "General OCR. Verify names, dates and numbers.",
      ];
      p.verified = false;
      delete p.translation;
      delete p.lineTranslations;
      delete p.checkedLines;
      getDoc().dirty = true;
    }
    modal.close();
    show();
  });
  async function demo() {
    $("#modelCard").close();
    const r = await fetch("./practice.png");
    if (!r.ok) throw Error("Practice scan unavailable.");
    const sample = new File([await r.blob()], "LipiKhol-practice.png", {
      type: "image/png",
    });
    await add([sample], true);
    if (getDoc()?.file === sample) await open(true);
  }
  click("#scanDemo", demo);
  click("#tryModel", demo);
  return { open };
}
