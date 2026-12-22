// Geometry shared by the reviewer, line highlights and printed layout.
const $ = (s) => document.querySelector(s);
function el(tag, cls, text) {
  const n = document.createElement(tag);
  n.className = cls;
  if (text !== undefined) n.textContent = text;
  return n;
}
function button(label, fn, cls = "link") {
  const b = el("button", cls, label);
  b.onclick = fn;
  return b;
}
const split = (p) => p.text.split("\n");
function changed(p) {
  if (!p.edited || p.original == null) return [];
  const baseline = (p.ocrBaseline ?? p.original).split("\n");
  return split(p).flatMap((s, i) => (s !== baseline[i] ? [i] : []));
}
function grouping(p) {
  const lines = new Map();
  for (const span of p.spans) {
    if (!lines.has(span.line)) lines.set(span.line, []);
    lines.get(span.line).push(span);
  }
  return Array.from(lines.values());
}
export function positions(p, canvas) {
  if (p.rotation) return [];
  if (p.ocr && p.recognition) {
    const r = p.recognition,
      out = [];
    for (const {
      bbox: [x, y, w, h],
      line,
    } of r.words) {
      const b = out[line] ?? { x: x / r.width, y: y / r.height, r: 0, b: 0 };
      b.r = Math.max(b.r, (x + w) / r.width);
      b.b = Math.max(b.b, (y + h) / r.height);
      out[line] = b;
    }
    return out.map(({ x, y, r, b }) => ({ x, y, w: r - x, h: b - y }));
  }
  if (!canvas?.view || p.ocr) return [];
  const v = canvas.view;
  return grouping(p).map((group) => {
    const boxes = group.map((s) =>
      v.convertToViewportRectangle([
        s.x,
        s.y - 0.26 * s.size,
        s.x + (s.width || s.size * s.raw.length * 0.46),
        s.y + s.size * 0.87,
      ]),
    );
    const min = (k) => Math.min(...boxes.map((b) => Math.min(b[k], b[k + 2])));
    const max = (k) => Math.max(...boxes.map((b) => Math.max(b[k], b[k + 2])));
    const x = min(0) / v.width,
      y = min(1) / v.height;
    return {
      x,
      y,
      w: Math.min(1 - x, (max(0) - min(0)) / v.width),
      h: Math.max(0.009, (max(1) - min(1)) / v.height),
    };
  });
}
function reveal(box, item) {
  if (!item) return;
  const r = item.getBoundingClientRect(),
    b = box.getBoundingClientRect();
  if (r.top < b.top + 24 || r.bottom > b.bottom - 24)
    box.scrollTop += r.top - b.top - box.clientHeight * 0.33;
  if (r.left < b.left || r.right > b.right)
    box.scrollLeft += r.left - b.left - 20;
}

export function initialize(ctx) {
  const { getDoc, page, go, run, toast, find, meta, busy, families } = ctx;
  const editor = $("#edit"),
    list = $("#lineList"),
    mask = $("#overlay"),
    paper = $("#paper");
  let romanMode = false,
    active = 0,
    mode = "lines",
    zoom = 100,
    showPins = true,
    rows = [],
    groups = [],
    form = null,
    lastG = 0,
    dateVersion = 0;
  const available = () => getDoc()?.report && !busy();
  function navigate(index, scroll = true) {
    active = Math.max(0, Math.min(rows.length - 1, index));
    for (const n of document.querySelectorAll(".textRow.active,.region.active"))
      n.classList.remove("active");
    const row = rows[active],
      region = mask.children[active];
    row?.classList.add("active");
    region?.classList.add("active");
    if (scroll) {
      reveal(list, row);
      reveal($(".viewer"), region);
    }
  }
  function magnify(delta) {
    zoom = delta === 0 ? 100 : Math.max(50, Math.min(300, zoom + delta));
    paper.style.width = zoom + "%";
    $("#zoom").textContent = zoom + "%";
  }
  function pins() {
    mask.replaceChildren();
    mask.hidden = !showPins;
    const p = page(),
      marked = new Set(changed(p));
    positions(p, paper.querySelector("canvas")).forEach(({ x, y, w, h }, i) => {
      const n = button(
        "",
        () => {
          display("lines");
          navigate(i);
        },
        "region" + (marked.has(i) ? " modified" : ""),
      );
      n.title = "Line " + (i + 1);
      n.setAttribute("aria-label", n.title);
      n.tabIndex = -1;
      Object.assign(n.style, {
        left: x * 100 + "%",
        top: y * 100 + "%",
        width: w * 100 + "%",
        height: h * 100 + "%",
      });
      n.onpointerenter = () => {
        if (!form) navigate(i, false);
      };
      mask.append(n);
    });
    navigate(active, false);
  }
  function indexPages() {
    const d = getDoc(),
      p = d.report.pages,
      updates = p.flatMap((x, i) => changed(x).map((l) => [i, l]));
    const strip = $("#pageStrip");
    strip.replaceChildren(el("small", "", "PAGES"));
    for (let i = 0; i < p.length; i++) {
      if (
        p.length > 64 &&
        i !== 0 &&
        i !== p.length - 1 &&
        Math.abs(i - d.index) > 7 &&
        !p[i].edited
      )
        continue;
      const b = button(
        i + 1,
        () => go(i),
        "pagePill" +
          (i === d.index ? " on" : "") +
          (p[i].edited ? " altered" : "") +
          (p[i].verified ? " confirmed" : ""),
      );
      b.setAttribute("aria-label", "Page " + (i + 1));
      strip.append(b);
    }
    $("#editCount").textContent = updates.length
      ? updates.length + " edited line" + (updates.length === 1 ? "" : "s")
      : "No line edits";
    for (const [sel, k] of [
      ["#beforeEdit", -1],
      ["#afterEdit", 1],
    ]) {
      const b = $(sel);
      b.disabled = !updates.length;
      b.onclick = () => {
        if (!available()) return;
        const sorted = k > 0 ? updates : [...updates].reverse();
        const [no, line] =
          sorted.find(
            ([i, j]) =>
              k * (i - d.index) > 0 || (i === d.index && k * (j - active) > 0),
          ) || sorted[0];
        if (d.index !== no) go(no);
        display("lines");
        navigate(line);
      };
    }
  }
  function assign(i, start, end, value) {
    if (!available()) return;
    const lines = split(page()),
      offset = lines.slice(0, i).reduce((a, s) => a + s.length + 1, 0);
    editor.setRangeText(
      value.replace(/[\r\n]+/g, " "),
      offset + start,
      offset + end,
      "select",
    );
    editor.dispatchEvent(new Event("input"));
    navigate(i);
  }
  function applyFromSheet(i, tool, target) {
    const txt = split(page()),
      pos = txt.slice(0, i).reduce((a, s) => a + s.length + 1, 0);
    editor.setSelectionRange(pos, pos + txt[i].length);
    if (tool === "ocr") return $("#lab").click();
    $("#utilities").click();
    $("#aiTools").click();
    $("#purpose").value = target || "clean";
  }
  function closeForm() {
    form?.remove();
    form = null;
  }
  function editLine(
    i,
    start = 0,
    end = null,
    roman = romanMode,
    remap = false,
  ) {
    if (!available()) return;
    closeForm();
    navigate(i);
    const p = page(),
      source = split(p)[i] || "";
    end ??= source.length;
    const original = source.slice(start, end);
    form = el("div", "inlineForm");
    const parent = form,
      top = el("div", "line"),
      title = el(
        "strong",
        "",
        start === 0 && end === source.length
          ? "Edit line " + (i + 1)
          : "Replace selection",
      );
    top.append(title, button("Close", closeForm));
    const input = el("input", ""),
      select = el("select", ""),
      result = el("div", "result");
    input.setAttribute("aria-label", "Line replacement");
    select.setAttribute("aria-label", "Replacement format");
    select.add(new Option("Unicode", "keep"));
    select.add(new Option("Roman", "Roman"));
    for (const f of families) select.add(new Option(f, f));
    const raw = (groups[i] || []).map((x) => x.raw).join("");
    select.value = remap
      ? groups[i]?.[0]?.decoder || "Preeti"
      : roman
        ? "Roman"
        : "keep";
    input.value = remap ? raw : roman ? "" : original;
    input.placeholder = roman ? "Type a Nepali word…" : "Replacement";
    let seq = 0,
      preview = "";
    const submit = button(
      "Apply",
      () => {
        if (form === parent && page() === p && !submit.disabled)
          assign(i, start, end, preview);
      },
      "primary",
    );
    async function update() {
      const id = ++seq;
      submit.disabled = true;
      try {
        const next =
          select.value === "keep"
            ? input.value
            : (await run(input.value, { font: select.value })).text;
        if (id !== seq) return;
        preview = next;
        result.replaceChildren(
          document.createTextNode(source.slice(0, start)),
          el("mark", "", preview || "∅"),
          document.createTextNode(source.slice(end)),
        );
        submit.disabled = !preview && select.value !== "keep";
      } catch (e) {
        result.textContent = e.message;
      }
    }
    input.oninput = update;
    select.onchange = () => {
      if (
        families.includes(select.value) &&
        raw &&
        start === 0 &&
        end === source.length
      )
        input.value = raw;
      update();
    };
    input.onkeydown = (e) => {
      if (e.key === "Enter" && !e.isComposing) submit.click();
      if (e.key === "Escape") closeForm();
    };
    const field = el("div", "lineFields");
    field.append(select, input, submit);
    const bar = el("div", "lineActions");
    bar.append(
      button("Full line", () => editLine(i)),
      button("Fix font", () => editLine(i, 0, null, false, true)),
      button("AI proofread", () => applyFromSheet(i, "ai")),
      button("Translate", () => applyFromSheet(i, "ai", "translate")),
    );
    if (getDoc().paged || getDoc().image)
      bar.append(button("OCR", () => applyFromSheet(i, "ocr")));
    form.append(top, field, result, bar);
    rows[i].after(form);
    update();
    input.focus({ preventScroll: true });
    input.select();
    reveal(list, form);
  }
  function lines() {
    closeForm();
    const p = page(),
      data = split(p),
      isChanged = new Set(changed(p)),
      version = ++dateVersion;
    groups = grouping(p);
    const scroll = list.scrollTop;
    list.replaceChildren();
    if (!p.text) {
      list.append(
        el("p", "emptyText", "No text on this page. Try OCR studio."),
      );
      rows = [];
      return;
    }
    if (data.length > 3500) {
      list.append(
        el(
          "p",
          "emptyText",
          "Use Text mode for documents with over 3,500 lines.",
        ),
      );
      rows = [];
      return;
    }
    rows = data.map((text, i) => {
      const row = el(
        "div",
        "textRow" +
          (isChanged.has(i) ? " modified" : "") +
          (p.checkedLines?.[i] === text ? " approved" : ""),
      );
      const label = el("span", "rowNum", String(i + 1).padStart(2, "0")),
        value = el("div", "lineText", text);
      const actions = el("div", "rowBtns");
      const change = button("✎", () => editLine(i), "mini"),
        check = button(
          "✓",
          () => {
            if (!available()) return;
            p.checkedLines ??= {};
            if (p.checkedLines[i] === text) delete p.checkedLines[i];
            else p.checkedLines[i] = text;
            row.classList.toggle("approved", p.checkedLines[i] === text);
            getDoc().dirty = true;
            meta();
          },
          "mini",
        );
      change.setAttribute("aria-label", "Edit line " + (i + 1));
      check.setAttribute("aria-label", "Check line " + (i + 1));
      actions.append(change, check);
      row.append(label, value, actions);
      if (isChanged.has(i)) {
        const reset = button(
          "↺",
          () =>
            assign(
              i,
              0,
              text.length,
              (p.ocrBaseline ?? p.original).split("\n")[i] || "",
            ),
          "mini",
        );
        reset.title = "Restore original line";
        actions.prepend(reset);
      }
      value.onpointerup = () => {
        navigate(i);
        const s = window.getSelection();
        if (
          s &&
          !s.isCollapsed &&
          s.anchorNode === value.firstChild &&
          s.focusNode === s.anchorNode
        ) {
          const a = Math.min(s.anchorOffset, s.focusOffset),
            b = Math.max(s.anchorOffset, s.focusOffset);
          editLine(i, a, b);
        } else closeForm();
      };
      value.ondblclick = () => editLine(i);
      list.append(row);
      const dt = text.match(/[०-९\d]{4}[-।./][०-९\d]{1,2}[-।./][०-९\d]{1,2}/);
      if (
        dt &&
        i < 120 &&
        +dt[0].slice(0, 4).replace(/[०-९]/g, (c) => c.charCodeAt(0) - 2406) >=
          1970
      ) {
        run(dt[0].replaceAll("।", "-"), { font: "BS" })
          .then((r) => {
            if (version === dateVersion)
              row.append(el("small", "datePill", "If BS → " + r.text + " AD"));
          })
          .catch(() => {});
      }
      return row;
    });
    list.scrollTop = scroll;
    navigate(active, false);
  }
  function display(value) {
    if (value === "lines" && split(page()).length > 3500) value = "text";
    mode = value;
    closeForm();
    for (const [key, id, btn] of [
      ["lines", "#lineList", "#blocksBtn"],
      ["text", "#edit", "#plainBtn"],
      ["english", "#english", "#englishBtn"],
    ]) {
      $(id).hidden = mode !== key;
      $(btn).classList.toggle("on", mode === key);
    }
    if (value === "english")
      $("#english").textContent =
        page().translation ||
        "No translation yet. Choose Review tools → Optional AI or translate a line.";
    if (value === "lines") {
      lines();
      pins();
    }
  }
  function refresh(reset) {
    if (reset) {
      active = 0;
      list.scrollTop = 0;
      mask.replaceChildren();
      zoom = 100;
      magnify(0);
    }
    if (reset && (!getDoc().paged || !page().text)) mode = "text";
    if (reset && getDoc().paged && page().text && getDoc().lineMode !== false)
      mode = "lines";
    display(mode);
    indexPages();
    if (mode !== "lines") pins();
    $("#lab").hidden = !(getDoc().paged || getDoc().image);
    $("#pins").hidden = !getDoc().paged && !page().recognition;
    $(".magnify").hidden = !(getDoc().paged || getDoc().image);
  }
  $("#blocksBtn").onclick = () => {
    getDoc().lineMode = true;
    display("lines");
  };
  $("#plainBtn").onclick = () => {
    getDoc().lineMode = false;
    display("text");
    editor.focus();
  };
  $("#englishBtn").onclick = () =>
    display(mode === "english" ? "lines" : "english");
  $("#moreZoom").onclick = () => magnify(25);
  $("#lessZoom").onclick = () => magnify(-25);
  $("#zoom").onclick = () => magnify(0);
  $("#pins").onclick = () => {
    showPins = !showPins;
    mask.hidden = !showPins;
    $("#pins").setAttribute("aria-pressed", showPins);
  };
  function searchHit(i, offset, len) {
    if (mode !== "lines") {
      display("text");
      return;
    }
    navigate(i);
    const row = rows[i]?.querySelector(".lineText");
    if (!row?.firstChild) return;
    const range = new Range();
    range.setStart(row.firstChild, offset);
    range.setEnd(
      row.firstChild,
      Math.min(row.textContent.length, offset + len),
    );
    const sel = window.getSelection();
    sel.removeAllRanges();
    sel.addRange(range);
  }
  document.addEventListener("keydown", (e) => {
    if (!available() || e.altKey || e.ctrlKey || e.metaKey || $("dialog[open]"))
      return;
    if (e.target.matches("textarea,input,select")) {
      if (e.key === "Escape") e.target.blur();
      return;
    }
    const jump = (n) => {
      display("lines");
      navigate(n);
    };
    const edit = () => {
      jump(active);
      if (rows.length) editLine(active);
    };
    const checkLine = () => {
      if (mode !== "lines") display("lines");
      if (rows[active] && !rows[active].classList.contains("approved"))
        rows[active].querySelector(".rowBtns button:last-child").click();
      navigate(active + 1);
    };
    const action = {
      j: () => jump(active + 1),
      k: () => jump(active - 1),
      g: () => {
        if (Date.now() - lastG < 650) jump(0);
        lastG = Date.now();
      },
      G: () => jump(1e6),
      h: () => go(getDoc().index - 1),
      l: () => go(getDoc().index + 1),
      H: () => go(0),
      L: () => go(1e6),
      ":": () => $("#page").select(),
      "/": () => $("#query").focus(),
      n: () => find(),
      N: () => find(true),
      "+": () => magnify(25),
      "-": () => magnify(-25),
      z: () => magnify(0),
      i: edit,
      e: edit,
      Enter: () => {
        if (!e.target.matches("button")) edit();
        else e.target.click();
      },
      a: () => {
        jump(active);
        if (rows.length) editLine(active, 0, null, true);
      },
      f: () => {
        jump(active);
        if (rows.length) editLine(active, 0, null, false, true);
      },
      E: () => $("#englishBtn").click(),
      r: () => applyFromSheet(active, "ai"),
      t: () => applyFromSheet(active, "ai", "translate"),
      o: () => {
        if (!$("#lab").hidden) $("#lab").click();
      },
      "[": () => $("#beforeEdit").click(),
      "]": () => $("#afterEdit").click(),
      " ": () => {
        if (e.target.matches("button")) e.target.click();
        else checkLine();
      },
      v: checkLine,
      V: () => $("#checked").click(),
      m: () => {
        romanMode = !romanMode;
        toast(romanMode ? "Roman editing enabled" : "Unicode editing enabled");
      },
      y: () => ctx.copy(split(page())[active] || ""),
      Y: () => ctx.copy(page().text),
      s: () => $("#keep").click(),
      "?": () => $("#keys").showModal(),
      Escape: closeForm,
    }[e.shiftKey && e.key.length === 1 ? e.key.toUpperCase() : e.key];
    if (typeof action === "function") {
      e.preventDefault();
      action();
    }
  });
  return {
    refresh,
    pins,
    display,
    searchHit,
    navigate,
    indexPages,
    state: () => ({ activeLine: active + 1, mode, romanMode, zoom }),
    inputMode: (value) => {
      romanMode = value === "roman";
    },
    selectRange: (line, start, end) => {
      if (
        !Number.isInteger(line) ||
        !Number.isInteger(start) ||
        !Number.isInteger(end) ||
        line < 1 ||
        start < 0 ||
        end <= start ||
        end > (split(page())[line - 1]?.length ?? 0)
      )
        throw Error("Invalid range");
      display("lines");
      if (!rows[line - 1]) throw Error("Line unavailable");
      editLine(line - 1, start, end, false);
    },
  };
}
