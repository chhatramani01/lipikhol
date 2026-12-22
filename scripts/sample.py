"""Regenerate the educational PDF. No proprietary font files needed."""
from reportlab.pdfgen import canvas
from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.pdfmetrics import Font

for label in ["Preeti","Kantipur","Kanchan","FontasyHimali","Sagarmatha","PCSNEPALI"]:
    face = Font(label, 'Courier', 'WinAnsiEncoding')
    pdfmetrics.registerFont(face)
c=canvas.Canvas("web/example.pdf",pagesize=(520,650),invariant=1,pageCompression=0)
c.setTitle("LipiKhol | A legacy font specimen")
for i,rows in enumerate([
 [("Preeti","g]kfn ;/sf/"),("Preeti",'sfg"g, Gofo tyf ;+;bLo dfldnf dGqfno'),("Preeti","l;+xb/af/, sf7df8f}+"),("Kantipur","d'n'sL b]jfgL -;+lxtf_ P]g, @)&$"),("Preeti","k|df0fLs/0f ldlt @)&$.^.#)"),("Preeti","efu–!"),("Preeti","kl/R5]b–!"),("Preeti","!\u003d ;+lIfKt gfd / k|f/De"),("Helvetica","Reference  |  079-WO-1024")],
 [("Preeti","g]kfnsf] ;+ljwfg"),("Kantipur","Gofokflnsf"),("FontasyHimali","g]kfn ;/sf/ 2074"),("Sagarmatha","sfof{no"),("Kanchan","g]kfnL efiff"),("PCSNEPALI","k|df)fLs/)f ldlt 2074"),("Helvetica","English text and citations stay readable.")]
]):
 c.setFillColor(HexColor('#164fbd'));c.setFont("Helvetica-Bold",11)
 c.drawString(46,596,"LIPIKHOL    /    LEGACY TEXT SAMPLE"); c.drawRightString(474,596,f"0{i+1}")
 c.setStrokeColor(HexColor('#b4c4dc'));c.line(46,578,474,578)
 c.setFillColor(HexColor('#182b47'))
 for j,(font,raw) in enumerate(rows):
    c.setFont(font,17 if j==0 else 13)
    c.drawString(46,530-42*j,raw)
 c.line(46,100,474,100);c.setFont("Helvetica",10)
 c.drawString(46,75,"Synthetic example. Raw character codes shown for comparison.")
 c.showPage()
c.save()
# ReportLab aliases all map to Courier. Give each resource its own PDF
# name explicitly. A substitute Latin font shows the original key codes.
from pypdf import PdfReader, PdfWriter
from pypdf.generic import NameObject
w=PdfWriter(clone_from=PdfReader('web/example.pdf'))
for n,label in enumerate(['Preeti','Kantipur','FontasyHimali','Sagarmatha','Kanchan','PCSNEPALI'],3):
    font=w.pages[1]['/Resources']['/Font'][f'/F{n}']
    font[NameObject('/BaseFont')]=NameObject('/'+label)
w.write('web/example.pdf')
