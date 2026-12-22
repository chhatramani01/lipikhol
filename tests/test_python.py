import hashlib
from pathlib import Path
import unittest
import lipikhol as lk

pdf = Path(__file__).resolve().parents[1] / "web" / "example.pdf"

class LipiKholTests(unittest.TestCase):
    def test_string(self):
        self.assertEqual(lk.convert("g]kfn ;/sf/"), "नेपाल सरकार")
        self.assertEqual(lk.convert("ô³ö¢u", font="Himali1993"), "नेपाल")
        self.assertEqual(lk.convert("2074", "PCS"), "२०७४")
        self.assertEqual(lk.convert(""), "")
        with self.assertRaises(ValueError):
            lk.convert("abc", "typo")
    def test_page(self):
        doc = lk.extract(pdf)
        self.assertEqual(doc["sha256"],hashlib.sha256(pdf.read_bytes()).hexdigest())
        self.assertEqual(len(doc["pages"]), 2)
        self.assertIn("मुलुकी देवानी",doc["pages"][0]["text"])
        self.assertIn("g]kfn ;/sf/",lk.text(pdf, overrides={"Preeti":"keep"}))
        self.assertIn("079-WO-1024",lk.text(pdf.read_bytes()))
    def test_corpus(self):
        rows = list(lk.corpus([pdf,pdf], workers=2))
        self.assertEqual([r["page"] for r in rows], [1,2,1,2])
        self.assertTrue(all(r["source"] == pdf.name for r in rows))
    def test_bad_document(self):
        with self.assertRaisesRegex(ValueError,"PDF"):
            lk.extract(b"not a document")
    def test_tools(self):
        self.assertEqual(lk.transform("samjhauta", "Roman"), "सम्झौता")
        self.assertEqual(lk.transform("२०८१/०४/१५", "BS"), "2024-07-30")
        self.assertEqual(lk.transform("2024-07-30", "AD"), "2081-04-15")
        self.assertEqual(lk.transform("नेपाल सरकार","PreetiOut"),"g]kfn ;/sf/")
        self.assertEqual(lk.convert("2074","Mt Everest"),"२०७४")
        self.assertEqual(lk.transform("नेपाल".encode().decode("latin1"),"Repair"),"नेपाल")

    def test_lekha(self):
        pixels = Path(__file__).with_name("public.gray").read_bytes()
        result = lk.recognize(pixels, 160, 41)
        self.assertEqual(result["text"], "सार्वजनिक")
        self.assertEqual(result["words"][0]["bbox"], [2, 2, 156, 37])
        self.assertFalse(lk.recognize(bytes([255]) * 64, 8, 8)["words"])
        with self.assertRaisesRegex(ValueError, "grayscale"):
            lk.recognize(pixels[:-1], 160, 41)
        with self.assertRaises(ValueError):
            lk.extract(pdf, engine="bad")

    def test_archive(self):
        doc = lk.extract(pdf)
        sha = doc["sha256"]
        with lk.Archive(":memory:") as db:
            db.add("Example", doc)
            self.assertTrue(db.search("नेपाल"))
            db.verify(sha, 1, "सच्याएको")
            db.add("Duplicate", doc)
            self.assertEqual(len(db.search("सच्याएको")), 1)
            self.assertEqual(list(db.pairs())[0]["output"], "सच्याएको")
            db.remove(sha)
            self.assertEqual(db.search("सच्याएको"), [])

    def test_web(self):
        from unittest.mock import patch
        data=b'<script>alert(1)</script><article><p class="Preeti">g]kfn</p></article>'
        with patch("lipikhol.sources.download",return_value=(data,"article.html")):
            self.assertEqual(lk.extract_url("https://example.org")["pages"][0]["text"],"नेपाल")
        for url in ("file:///etc", "http://localhost/", "http://127.0.0.1"):
            with self.assertRaises(ValueError):
                lk.extract_url(url)

    def test_text_and_docx(self):
        import io
        import zipfile
        self.assertEqual(lk.text(b"News g]kfn,2024",filename="notes.csv"), "News नेपाल,2024")
        buf=io.BytesIO()
        with zipfile.ZipFile(buf,"w") as archive:
            archive.writestr("word/document.xml",'<p><r><rPr><rFonts ascii="Preeti"/></rPr><t>g]kfn</t></r></p>')
        self.assertEqual(lk.text(buf.getvalue()),"नेपाल")

if __name__=="__main__":
    unittest.main()
