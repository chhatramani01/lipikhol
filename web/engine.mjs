// No imports in the Wasm module. Documents are passed as raw bytes.
export function execute(engine, bytes, options = {}) {
  const e = new WebAssembly.Instance(engine, {}).exports;
  const meta = new TextEncoder().encode(JSON.stringify(options));
  const start = e.reserve(bytes.length + meta.length);
  if (!start) throw Error("File or options too large");
  const buf = new Uint8Array(e.memory.buffer);
  buf.set(meta, start);
  buf.set(bytes, start + meta.length);
  const size = e.run(meta.length);
  const result = JSON.parse(
    new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.result(), size)),
  );
  if (result.error) throw Error(result.error);
  return result;
}
