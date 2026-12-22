use lipikhol::{read, transform};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, Read, Write},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mut map = BTreeMap::new();
    let mut mode = "txt";
    let mut files = vec![];
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "lipikhol [--json | --jsonl] [--map F1=Preeti] file.pdf article.html paper.docx ...\nlipikhol --text Preeti < input.txt\nlipikhol --scan WIDTH HEIGHT < grayscale.raw"
                );
                return Ok(());
            }
            "--scan" => {
                let w = args.next().ok_or("Missing width")?.parse()?;
                let h = args.next().ok_or("Missing height")?.parse()?;
                let mut data = vec![];
                io::stdin().take(16_777_217).read_to_end(&mut data)?;
                serde_json::to_writer(io::stdout(), &lipikhol::ocr::recognize(&data, w, h)?)?;
                return Ok(());
            }
            "--json" => mode = "json",
            "--jsonl" => mode = "jsonl",
            "--map" => {
                let pair = args.next().ok_or("expected PDF-font=decoder")?;
                let (k, v) = pair.split_once('=').ok_or("expected PDF-font=decoder")?;
                map.insert(k.to_owned(), v.to_owned());
            }
            "--text" => {
                let font = args.next().ok_or("Provide a known font")?;
                let mut input = String::new();
                io::stdin().read_to_string(&mut input)?;
                print!("{}", transform(&input, &font)?);
                return Ok(());
            }
            _ => files.push(arg),
        }
    }
    if files.is_empty() {
        return Err("Provide one or more files. See --help".into());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut failed = false;
    for path in files {
        let report = match fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| read(&bytes, &path, &map))
        {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{path} — {e}");
                failed = true;
                continue;
            }
        };
        if mode == "json" {
            serde_json::to_writer(&mut out, &report)?;
            writeln!(out)?;
            continue;
        }
        for p in &report.pages {
            if mode == "jsonl" {
                serde_json::to_writer(
                    &mut out,
                    &serde_json::json!({"source":path,"sha256":report.sha256,"page":p.number,"text":p.text,"warnings":p.warnings}),
                )?;
                writeln!(out)?;
            } else {
                writeln!(out, "{}\n", p.text)?;
                for w in &p.warnings {
                    eprintln!("{path} p{} — {w}", p.number)
                }
            }
        }
    }
    out.flush()?;
    if failed {
        return Err("One or more documents failed".into());
    }
    Ok(())
}
