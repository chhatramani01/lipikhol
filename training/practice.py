"""Make a synthetic, unbranded practice scan. Takes a local font, embeds no font file."""
import io
import subprocess
import sys
import pymupdf as fitz
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor

lines=["सार्वजनिक सूचना", "यस कार्यालयमा निवेदन दिने व्यक्तिले आफ्नो नाम", "र ठेगाना स्पष्ट उल्लेख गर्नु पर्नेछ ।", "निवेदनको साथमा आवश्यक प्रमाण पेश गर्नु पर्नेछ ।", "सम्बन्धित व्यक्तिले कागजको प्रतिलिपि लिन सक्नेछ ।"]
pdfmetrics.registerFont(TTFont("local",sys.argv[1]))
buf=io.BytesIO()
c=canvas.Canvas(buf,pagesize=(484,259),invariant=1)
c.setTitle("LipiKhol practice sheet")
c.setFillColor(HexColor("#234174"))
c.setFont("Helvetica-Bold",8)
c.drawString(30,236,"LIPIKHOL    /    OCR PRACTICE")
c.drawRightString(454,236,"SYNTHETIC DOCUMENT    01")
c.setStrokeColor(HexColor("#b4c7e1"))
c.line(30,224,454,224)
c.line(30,37,454,37)
c.setFont("Helvetica",8)
c.drawString(30,19,"Training example only. This is a fictional notice.")
for i,line in enumerate(lines):
    raw=subprocess.check_output(["target/release/lipikhol","--text","PreetiOut"],input=line.encode()).decode()
    c.setFont("local",21 if i==0 else 15)
    c.setFillColor(HexColor("#141e30"))
    if i==0:c.drawCentredString(242,191,raw)
    else:c.drawString(43,184-28*i,raw)
c.save()
with fitz.open(stream=buf.getvalue(),filetype="pdf") as doc:
    doc[0].get_pixmap(matrix=fitz.Matrix(2.5,2.5)).save("web/practice.png")
