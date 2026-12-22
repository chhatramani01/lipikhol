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
if __name__=="__main__":
    unittest.main()
