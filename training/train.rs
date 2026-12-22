//! Supervised, multi-prototype word classification. Build with rustc -O.
//! Synthetic perturbations are applied only after assigning pages to splits.
#[path = "../src/vision.rs"]
mod vision;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
};
use vision::*;
type Example = (String, Feature);
fn augment(data: &[u8], w: usize, pass: usize, seed: usize) -> Vec<u8> {
    let mut out = data.to_vec();
    let mut rng = seed as u32;
    for (i, p) in out.iter_mut().enumerate() {
        if i < w + 1 || i + w + 1 >= data.len() {
            continue;
        }
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (rng >> 28) as i32 - 7;
        let (l, r, u, d, v) = (
            data[i - 1] as i32,
            data[i + 1] as i32,
            data[i - w] as i32,
            data[i + w] as i32,
            data[i] as i32,
        );
        let y = match pass {
            1 => (l + r + u + d + 4 * v) / 8,
            2 => (2 * v + l.min(r).min(u).min(d)) / 3,
            _ => (v * 3 + l.max(r).max(u).max(d)) / 4,
        };
        *p = (y + noise).clamp(0, 255) as u8;
    }
    out
}
fn read(path: &str, train: bool) -> Vec<Vec<Example>> {
    let bytes = fs::read(path).unwrap();
    let mut s = &bytes[..];
    let mut sets: Vec<Vec<Example>> = vec![vec![]; 4];
    while !s.is_empty() {
        let split = s[0] as usize;
        let num = |k: usize| u16::from_le_bytes([s[k], s[k + 1]]) as usize;
        let (id, w, h, len) = (num(1), num(3), num(5), num(7));
        let label = std::str::from_utf8(&s[9..9 + len]).unwrap();
        s = &s[9 + len..];
        let im = &s[..w * h];
        s = &s[w * h..];
        if split != 0 || train {
            if let Some(x) = feature(im, w, h) {
                sets[split].push((label.into(), x));
            }
            if split == 0 {
                for kind in 1..=3 {
                    if let Some(x) = feature(&augment(im, w, kind, id + sets[0].len()), w, h) {
                        sets[0].push((label.into(), x))
                    }
                }
            } else if split == 2 {
                if let Some(x) = feature(&augment(im, w, 1, id), w, h) {
                    sets[3].push((label.into(), x))
                }
            }
        }
    }
    sets
}
fn fit(train: &[Example]) -> Model {
    let mut groups: BTreeMap<&str, Vec<&Feature>> = BTreeMap::new();
    for (word, x) in train {
        groups.entry(word).or_default().push(x)
    }
    let mut items = vec![];
    for (word, group) in groups {
        if group.len() < 8 {
            continue;
        }
        let mut centers = vec![group[0].clone()];
        let k = if group.len() >= 120 {
            5
        } else if group.len() >= 32 {
            3
        } else {
            1
        };
        while centers.len() < k {
            let (cost, x) = group
                .iter()
                .map(|&x| (centers.iter().map(|c| distance(c, x)).min().unwrap(), x))
                .max_by_key(|(d, _)| *d)
                .unwrap();
            if cost < 200 {
                break;
            }
            centers.push(x.clone());
        }
        for _ in 0..6 {
            let mut means = vec![(0i64, 0i64, [0i64; N]); centers.len()];
            for &x in &group {
                let index = (0..centers.len())
                    .min_by_key(|&j| distance(&centers[j], x))
                    .unwrap();
                let m = &mut means[index];
                m.0 += 1;
                m.1 += x.aspect as i64;
                for (sum, &v) in m.2.iter_mut().zip(&x.pixels) {
                    *sum += v as i64
                }
            }
            for (c, (n, a, x)) in centers.iter_mut().zip(means) {
                if n == 0 {
                    continue;
                }
                c.aspect = (a / n) as i16;
                for (p, s) in c.pixels.iter_mut().zip(x) {
                    *p = ((s + n / 2) / n) as u8
                }
            }
        }
        for f in centers {
            items.push((word.to_owned(), f))
        }
    }
    items.sort_by_key(|p| p.1.aspect);
    Model {
        items,
        threshold: 0,
    }
}
fn score(model: &Model, set: &[Example], name: &str, calibrate: bool) -> u32 {
    let vocab: BTreeSet<_> = model.items.iter().map(|p| &p.0).collect();
    let mut known = 0;
    let mut right = 0;
    let mut results = vec![];
    for (word, x) in set {
        let guess = model.predict(x);
        if vocab.contains(word) {
            known += 1
        }
        let hit = guess.word == word;
        if hit {
            right += 1
        }
        results.push((guess, hit));
    }
    let mut best = 0;
    let mut best_correct = 0;
    let choices = if calibrate {
        (100..=3000).step_by(50).collect()
    } else {
        vec![model.threshold]
    };
    for t in choices {
        let mut n = 0;
        let mut correct = 0;
        for (g, ok) in &results {
            if g.accepted(t) {
                n += 1;
                if *ok {
                    correct += 1
                }
            }
        }
        if calibrate {
            if correct > best_correct && correct * 100 >= n * 985 / 10 {
                best = t;
                best_correct = correct
            }
        } else {
            println!(
                "{} samples={} known={} top1={} accepted={} correct={} precision={:.2}% coverage={:.2}%",
                name,
                set.len(),
                known,
                right,
                n,
                correct,
                correct as f32 * 100. / n.max(1) as f32,
                n as f32 * 100. / set.len().max(1) as f32
            );
        }
    }
    best
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let sets = read(&args[1], true);
    let mut model = fit(&sets[0]);
    model.threshold = score(&model, &sets[1], "dev", true);
    assert!(
        model.threshold > 0,
        "No operating point met the validation target"
    );
    let mut file = fs::File::create(&args[2]).unwrap();
    file.write_all(b"LKH1").unwrap();
    file.write_all(&model.threshold.to_le_bytes()).unwrap();
    for (word, x) in &model.items {
        file.write_all(&[word.len() as u8]).unwrap();
        file.write_all(word.as_bytes()).unwrap();
        file.write_all(&x.aspect.to_le_bytes()).unwrap();
        file.write_all(&x.pixels).unwrap()
    }
    drop(file);
    let model = Model::load(&fs::read(&args[2]).unwrap());
    println!(
        "training views={} classes={} prototypes={} threshold={}",
        sets[0].len(),
        model
            .items
            .iter()
            .map(|p| &p.0)
            .collect::<BTreeSet<_>>()
            .len(),
        model.items.len(),
        model.threshold
    );
    score(&model, &sets[1], "validation", false);
    score(&model, &sets[2], "test", false);
    score(&model, &sets[3], "test+blur", false);
    for path in &args[3..] {
        let ext = read(path, false);
        score(&model, &ext[2], path, false);
    }
}
