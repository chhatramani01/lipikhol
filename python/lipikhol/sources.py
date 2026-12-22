"""Optional network and optical inputs. Never used for local text extraction."""
from hashlib import sha256
from io import BytesIO
from ipaddress import ip_address
from pathlib import Path
from socket import getaddrinfo, gaierror
import subprocess
from urllib.parse import quote, urlsplit, urlunsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener, getproxies, proxy_bypass


def _public(url):
    parsed = urlsplit(url)
    if parsed.scheme not in ("https", "http") or not parsed.hostname or parsed.username is not None:
        raise ValueError("Provide a public HTTP(S) URL without credentials")
    host = parsed.hostname.rstrip(".")
    if host == "localhost" or host.endswith((".local", ".localhost", ".internal")):
        raise ValueError("Only public URLs are accepted")
    try:
        addresses = getaddrinfo(host, parsed.port or 443)
    except gaierror:
        # Some corporate networks resolve public hostnames only at their proxy.
        # Accept only a named public domain via a configured environment proxy.
        if (not getproxies().get(parsed.scheme) or proxy_bypass(host)
                or "." not in host or not host.rsplit(".", 1)[-1].isalpha()):
            raise
        addresses = []
    for address in addresses:
        if not ip_address(address[4][0]).is_global:
            raise ValueError("Only public URLs are accepted")
    return urlunsplit((parsed.scheme, parsed.netloc, quote(parsed.path, safe="/%:@!$&'()*+,;=-._~"),
                       quote(parsed.query, safe="=&%/+?:,;@"), ""))


class _Redirects(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return super().redirect_request(req, fp, code, msg, headers, _public(newurl))


def download(url, timeout):
    request = Request(_public(url), headers={"User-Agent": "LipiKhol/0.3 (document reader)"})
    with build_opener(_Redirects()).open(request, timeout=timeout) as response:
        data = response.read(64 * 1024**2 + 1)
        if len(data) > 64 * 1024**2:
            raise ValueError("Remote file exceeds 64 MiB")
        name = Path(urlsplit(response.url).path).name
        kind = response.headers.get_content_type()
        if kind in ("text/html", "application/xhtml+xml"):
            name += ".html"
        elif kind == "text/plain":
            name += ".txt"
        return data, name


def _recognize(image, lang):
    from PIL import Image
    image.thumbnail((4000, 4000))
    image = image.convert("RGBA")
    background = Image.new("RGB", image.size, "white")
    background.paste(image, mask=image.getchannel("A"))
    buf = BytesIO()
    background.save(buf, format="PNG")
    try:
        result = subprocess.run(["tesseract", "stdin", "stdout", "-l", lang],
                                input=buf.getvalue(), capture_output=True, timeout=120, check=True)
    except (FileNotFoundError, subprocess.CalledProcessError) as error:
        raise RuntimeError(f"Install Tesseract and the {lang} language data for OCR.") from error
    return result.stdout.decode().strip()


def _apply(page, image, lang, engine):
    if engine == "lekha":
        from . import recognize
        from PIL import Image
        image.thumbnail((3200, 3200))
        rgba = image.convert("RGBA")
        gray = Image.new("L", rgba.size, 255)
        gray.paste(rgba.convert("L"), mask=rgba.getchannel("A"))
        result = recognize(gray.tobytes(), *gray.size)
        if not result["accepted"]:
            page["warnings"].append("No recognized words. Try general OCR.")
            return
        page.update(original=page["text"], text=result["text"], ocr="lekha",
                    recognition=result, warnings=["Experimental legal vocabulary. □ means unknown. Verify against the page."])
        return
    text = _recognize(image, lang)
    if text:
        page.update(original=page["text"], text=text, ocr=lang,
                    warnings=["OCR transcription. Verify names, dates and numbers."])
    else:
        page["warnings"].append("OCR returned no text.")


def scan(data, lang, engine):
    from PIL import Image, ImageOps, ImageSequence
    report = {"sha256": sha256(data).hexdigest(), "pages": []}
    with Image.open(BytesIO(data)) as images:
        for i, frame in enumerate(ImageSequence.Iterator(images)):
            if i >= 100 or frame.width * frame.height > 50_000_000:
                raise ValueError("Scan exceeds 100 frames or 50 megapixels")
            page = {"number": i + 1, "text": "", "warnings": [], "spans": []}
            _apply(page, ImageOps.exif_transpose(frame), lang, engine)
            report["pages"].append(page)
    return report


def scan_pdf(data, report, lang, force, engine):
    import pypdfium2 as pdfium
    with pdfium.PdfDocument(data) as doc:
        for page in report["pages"]:
            if page["text"].strip() and not force:
                continue
            handle = doc[page["number"] - 1]
            try:
                width, height = handle.get_size()
                bitmap = handle.render(scale=min(2.5 if engine == "lekha" else 3.5, 3600 / max(width, height)))
                try:
                    _apply(page, bitmap.to_pil(), lang, engine)
                finally:
                    bitmap.close()
            finally:
                handle.close()
