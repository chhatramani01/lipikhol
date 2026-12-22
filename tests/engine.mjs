import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { execute } from "../site/engine.mjs";
const core = await WebAssembly.compile(await readFile("site/lipikhol.wasm"));
assert.deepEqual(WebAssembly.Module.imports(core), []);
const report = execute(core, await readFile("site/example.pdf"));
assert.equal(report.pages.length, 2);
assert.match(report.pages[0].text, /नेपाल सरकार/);
assert.match(report.pages[0].text, /079-WO-1024/);
assert.match(report.pages[1].text, /प्रमाणीकरण मिति २०७४/);
assert.equal(
  execute(core, new TextEncoder().encode("g]kfn"), { font: "Preeti" }).text,
  "नेपाल",
);
assert.throws(() => execute(core, new Uint8Array([0, 1, 2])), /PDF/);
console.log("WebAssembly smoke tests passed");
const scan = execute(core, await readFile("tests/public.gray"), {
  scan: [160, 41],
});
assert.equal(scan.text, "सार्वजनिक");
assert.equal(scan.accepted, 1);
assert.throws(
  () => execute(core, new Uint8Array([8]), { scan: [4, 4] }),
  /grayscale/,
);
console.log("Embedded Lekha model passed");
