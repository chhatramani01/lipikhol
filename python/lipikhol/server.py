"""A loopback-only search and review desk for an indexed collection."""
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
from .archive import Archive


DESK = """<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>LipiKhol · Local archive</title>
<style>body{background:#f7f8fb;color:#14223d;font:16px system-ui;margin:5vh auto;width:min(92%,880px)}h1{font:2.5rem Georgia,serif}small{color:#415a7a}button,input,textarea{font:inherit;padding:12px;border-radius:8px;border:1px solid #bfd0ed}form{display:flex;gap:10px}input{flex:1;min-width:0}textarea{display:block;width:100%;box-sizing:border-box;margin:16px 0;line-height:1.85}
button{background:#194ec6;color:white;cursor:pointer}article{background:white;border:1px solid #d5deeb;border-radius:15px;padding:18px;margin:18px 0;overflow-wrap:anywhere}a{color:#194ec6}</style>
<h1>LipiKhol · Local archive</h1><p>Search your indexed documents and verify transcriptions. Edits stay in this SQLite file.</p>
<form><input placeholder="Search a Nepali phrase" aria-label="Search" required><button>Search</button></form>
<p><a href="/pairs" download="verified.jsonl">Export verified corrections</a></p>
<main></main><script>
const el=s=>document.querySelector(s);
async function post(path,data){const r=await fetch(path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data)});if(!r.ok) throw Error("Request failed");return r.json()}
el('form').onsubmit=async e=>{
e.preventDefault();const box=el('main');box.textContent='Searching…';
try{const hits=await post('/search',{q:el('input').value});box.textContent=hits.length+" results shown";
for(const h of hits){const card=document.createElement('article'),t=document.createElement('textarea'),b=document.createElement('button');
card.textContent=h.source+' · p. '+h.page;t.rows=8;t.value=h.text;
b.textContent=h.verified?'Verified':'Verify and save';
t.oninput=()=>b.textContent='Verify and save';
b.onclick=async()=>{try{await post('/verify',{page:h.page,sha256:h.sha256,text:t.value});b.textContent='Verified'}catch{b.textContent='Save failed'}};
card.append(t,b);box.append(card)}}catch{box.textContent="Could not search this archive."}}
</script></html>"""


def serve(path, port=8721):
    """Bind only to the local IPv4 loopback address. No file paths in HTTP routes."""
    with Archive(path) as archive:
        class Handler(BaseHTTPRequestHandler):
            def reply(self, body, mime="application/json", status=200):
                data = body.encode("utf8")
                self.send_response(status)
                self.send_header("Content-Type", mime + "; charset=utf-8")
                self.send_header("X-Content-Type-Options", "nosniff")
                self.send_header("X-Frame-Options", "DENY")
                self.send_header("Cache-Control", "no-store")
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def valid(self):
                host = f"127.0.0.1:{self.server.server_port}"
                return (self.headers.get("Host") == host and
                        self.headers.get("Origin", "http://" + host) == "http://" + host)

            def do_GET(self):
                if not self.valid():
                    return self.send_error(403)
                if self.path == "/":
                    return self.reply(DESK, "text/html")
                if self.path == "/pairs":
                    return self.reply("".join(json.dumps(x, ensure_ascii=False) + "\n"
                                              for x in archive.pairs()), "application/x-ndjson")
                self.send_error(404)

            def do_POST(self):
                if not self.valid() or self.headers.get("Content-Type") != "application/json":
                    return self.send_error(403)
                try:
                    size = int(self.headers.get("Content-Length", 0))
                    if not 0 < size <= 4 * 1024**2:
                        return self.send_error(413)
                    payload = json.loads(self.rfile.read(size))
                    if self.path == "/search" and isinstance(payload["q"], str):
                        return self.reply(json.dumps(archive.search(payload["q"][:512])))
                    if (self.path == "/verify" and isinstance(payload["text"], str)
                            and isinstance(payload["sha256"], str) and isinstance(payload["page"], int)):
                        archive.verify(payload["sha256"], payload["page"], payload["text"])
                        return self.reply('{"ok":true}')
                    self.send_error(404)
                except (KeyError, TypeError, ValueError, OverflowError):
                    self.send_error(400)

        with HTTPServer(("127.0.0.1", port), Handler) as server:
            print(f"LipiKhol archive at http://127.0.0.1:{server.server_port}/", flush=True)
            server.serve_forever()
