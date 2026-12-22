"""End-to-end scan evaluation. Feed raw pixels only, then score full page tokens.
Every unknown box counts as a token. References are extracted, not hand corrected.
"""
from pathlib import Path
import argparse
import json
import subprocess
from PIL import Image

def errors(a,b):
    prev = list(range(len(b)+1))
    for i,token in enumerate(a):
        row=[i+1]
        for j,pred in enumerate(b):
            row.append(min(prev[j]+(token!=pred), row[-1]+1, prev[j+1]+1))
        prev=row
    return prev[-1]

def evaluate(root,engine):
    total=mistakes=accepted=emitted=pages=0
    for line in (root/'pages.jsonl').read_text().splitlines():
        p=json.loads(line)
        if p['split']!='test':continue
        with Image.open(root/p['image']) as im:
            gray=im.convert('L')
            report=json.loads(subprocess.check_output([engine,"--scan",str(im.width),str(im.height)],input=gray.tobytes()))
        truth=p["text"].split()
        words=report["text"].split()
        pages+=1
        total+=len(truth)
        mistakes+=errors(truth,words)
        accepted+=report["accepted"]
        emitted+=len(words)
    print(root.name,dict(pages=pages,reference=total,errors=mistakes,emitted=emitted,accepted=accepted,
          wer=round(100*mistakes/max(total,1),2)),flush=True)
if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("directories",nargs="+",type=Path)
    p.add_argument("--engine",default="target/release/lipikhol")
    args=p.parse_args()
    for directory in args.directories:evaluate(directory,args.engine)
