//! Segment a scan by whitespace projection. Refuse oversized inputs and
//! return explicit unknowns. A visual match never certifies a transcription.
use crate::vision::{Model, feature};
use serde::Serialize;
use std::sync::LazyLock;
static MODEL: LazyLock<Model> =
    LazyLock::new(|| Model::load(include_bytes!("../models/lekha.bin")));
#[derive(Debug, Serialize)]
pub struct Word {
    pub line: usize,
    pub bbox: [usize; 4],
    pub text: String,
    pub cost: Option<u32>,
    pub margin: u32,
}
#[derive(Debug, Serialize)]
pub struct Scan {
    pub text: String,
    pub words: Vec<Word>,
    pub accepted: usize,
    pub width: usize,
    pub height: usize,
}
fn groups(mask: impl Iterator<Item = bool>, gap: usize) -> Vec<(usize, usize)> {
    let mut bounds: Vec<(usize, usize)> = vec![];
    for (i, set) in mask.enumerate() {
        if !set {
            continue;
        }
        if let Some((_, end)) = bounds.last_mut()
            && i <= *end + gap
        {
            *end = i + 1
        } else {
            bounds.push((i, i + 1))
        }
    }
    bounds
}
/// Input is a single tightly packed 8-bit grayscale page, dark ink on white.
pub fn recognize(pixels: &[u8], width: usize, height: usize) -> Result<Scan, String> {
    if !(4..=8192).contains(&width)
        || !(4..=8192).contains(&height)
        || pixels.len() != width * height
        || pixels.len() > 16_777_216
    {
        return Err("Expected a tightly packed grayscale scan up to 16 megapixels.".into());
    }
    let mut words = vec![];
    let mut accepted = 0;
    let mut text = String::new();
    let bands = groups(
        pixels
            .chunks_exact(width)
            .map(|row| row.iter().filter(|v| **v < 145).take(3).count() >= 2),
        (width / 500).clamp(1, 6),
    );
    let mut line = 0;
    for (top, bottom) in bands {
        let h = bottom - top;
        if !(6..=500).contains(&h) {
            continue;
        }
        let mut ink = vec![false; width];
        for row in pixels[top * width..bottom * width].chunks_exact(width) {
            for (col, &v) in ink.iter_mut().zip(row) {
                *col |= v < 145
            }
        }
        let mut first = true;
        for (l, r) in groups(ink.into_iter(), (h / 7).clamp(1, 30)) {
            let w = r - l;
            if w < 3 || w > h * 22 {
                continue;
            }
            if words.len() >= 3000 {
                return Err("Scan is too dense. Crop a region and retry.".into());
            }
            let mut data = Vec::with_capacity(w * h);
            for y in top..bottom {
                data.extend_from_slice(&pixels[y * width + l..y * width + r]);
            }
            let Some(x) = feature(&data, w, h) else {
                continue;
            };
            let guess = MODEL.predict(&x);
            let matched = guess.accepted(MODEL.threshold);
            let word = if matched {
                accepted += 1;
                guess.word
            } else {
                "□"
            };
            if !text.is_empty() {
                text.push(if first { '\n' } else { ' ' })
            }
            text.push_str(word);
            words.push(Word {
                line,
                bbox: [l, top, w, h],
                text: word.into(),
                cost: (guess.cost != u32::MAX).then_some(guess.cost),
                margin: guess.margin,
            });
            first = false;
        }
        if !first {
            line += 1
        }
    }
    Ok(Scan {
        text,
        words,
        accepted,
        width,
        height,
    })
}
