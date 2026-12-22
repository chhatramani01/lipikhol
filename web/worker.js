import { execute } from "./engine.mjs";
let module;
self.onmessage = async ({ data: { id, input, options } }) => {
  try {
    module ??= WebAssembly.compile(
      await (await fetch("./lipikhol.wasm")).arrayBuffer(),
    );
    if (typeof input !== "string") options.filename = input.name;
    const bytes =
      typeof input === "string"
        ? new TextEncoder().encode(input)
        : new Uint8Array(await input.arrayBuffer());
    self.postMessage({ id, report: execute(await module, bytes, options) });
  } catch (e) {
    module = null;
    self.postMessage({ id, error: e.message });
  }
};
