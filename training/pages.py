"""Align selectable PDF word boxes to LipiKhol Unicode, render once per page.

Training intermediates are local. Never add the page images or text to Git.
"""
import argparse
from collections import defaultdict
from hashlib import sha256
import json
from pathlib import Path
import struct
import subprocess
import pymupdf as fitz
import numpy as np

def prepare(args):
    pdf = Path(args.pdf)
    digest = sha256(pdf.read_bytes()).hexdigest()
    report = json.loads(subprocess.check_output([args.engine, "--json", str(pdf)]))
    assert digest == report["sha256"]
    directory = Path(args.out)
    directory.mkdir(exist_ok=True, parents=True)
    counts = defaultdict(int)
    with fitz.open(pdf) as doc, (directory/"words.bin").open("wb") as out, (directory/"pages.jsonl").open("w", encoding="utf8") as meta:
        for i, (page, text) in enumerate(zip(doc,report["pages"],strict=True),1):
            # The split is assigned before rasterizing or creating noisy views.
            split = 2 if args.external or i>args.val_end else int(i>args.train_end)
            name = f"{i:04d}"
            labels = defaultdict(set)
            for s in text["spans"]:
                if s['decoder'] != 'Preeti':
                    continue
                a,b = s["raw"].split(),s["text"].split()
                if len(a) != len(b):
                    continue
                for key,t in zip(a,b):
                    if 1<=len(t)<=36 and all('\u0900'<=c<='\u097f' for c in t) and ('क'<=t[0]<='ह' or 'अ'<=t[0]<='औ' or '०'<=t[0]<='९') and not t.endswith('्'):
                        labels[key].add(t)
            pix=page.get_pixmap(matrix=fitz.Matrix(2.5,2.5),colorspace=fitz.csGRAY,alpha=False,annots=False)
            img=np.frombuffer(pix.samples,dtype=np.uint8).reshape(pix.height,pix.width)
            if args.images:
                pix.save(str(directory/(name+".png")))
            boxes=[]
            for x0,y0,x1,y1,raw,*_ in page.get_text('words'):
                if len(labels.get(raw,()))!=1:
                    continue
                word=next(iter(labels[raw]))
                x,y=max(0,round(x0*2.5)-1),max(0,round(y0*2.5)-2)
                r,b=min(pix.width,round(x1*2.5)+1),min(pix.height,round(y1*2.5)+3)
                w,h=r-x,b-y
                if not (6<=w<=600 and 12<=h<=160):continue
                crop=img[y:b,x:r]
                if (crop<144).sum()<15:continue
                encoded=word.encode()
                out.write(struct.pack("<BHHHH",split,i,w,h,len(encoded)))
                out.write(encoded)
                out.write(crop.tobytes())
                boxes.append([x,y,w,h,word])
                counts[split]+=1
            print(json.dumps(dict(sha256=digest,page=i,split=["train","validation","test"][split],
                 width=pix.width,height=pix.height,image=name+".png" if args.images else None,
                 text=text["text"],warnings=text["warnings"],words=boxes),ensure_ascii=False),file=meta)
            if i%40==0:print(i,dict(counts),flush=True)
    print(digest,len(report["pages"]),dict(counts))
if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("pdf")
    p.add_argument("out")
    p.add_argument("--engine",default="target/release/lipikhol")
    p.add_argument("--train-end",type=int,default=190)
    p.add_argument("--val-end",type=int,default=210)
    p.add_argument("--external",action="store_true")
    p.add_argument("--images",action="store_true")
    prepare(p.parse_args())
