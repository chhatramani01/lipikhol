//! Lekha, a small visual word recognizer. All features are computed from
//! grayscale pixels. No PDF text or glyph indices are available at inference.
pub const W: usize = 24;
pub const H: usize = 12;
pub const N: usize = W * H;
#[derive(Clone)]
pub struct Feature {
    pub aspect: i16,
    pub pixels: [u8; N],
}

pub fn feature(data: &[u8], w: usize, h: usize) -> Option<Feature> {
    if w == 0 || h == 0 || w.checked_mul(h)? != data.len() {
        return None;
    }
    let (mut l, mut t, mut r, mut b) = (w, h, 0, 0);
    for (y, row) in data.chunks_exact(w).enumerate() {
        for (x, &v) in row.iter().enumerate() {
            if v < 145 {
                l = l.min(x);
                t = t.min(y);
                r = r.max(x + 1);
                b = b.max(y + 1);
            }
        }
    }
    if r < l + 3 || b < t + 4 {
        return None;
    }
    let (ww, hh) = (r - l, b - t);
    let mut pixels = [0; N];
    // Area pooling in a shared integer grid makes results independent of DPI.
    for j in 0..H {
        let (a, z) = (j * hh, (j + 1) * hh);
        for i in 0..W {
            let (c, d) = (i * ww, (i + 1) * ww);
            let mut sum = 0u64;
            for y in a / H..z.div_ceil(H) {
                let dy = z.min((y + 1) * H) - a.max(y * H);
                for x in c / W..d.div_ceil(W) {
                    let dx = d.min((x + 1) * W) - c.max(x * W);
                    sum += ((255 - data[(y + t) * w + x + l]) as usize * dx * dy) as u64;
                }
            }
            pixels[j * W + i] = (sum / (ww * hh) as u64) as u8;
        }
    }
    let avg = pixels.iter().map(|v| *v as u32).sum::<u32>() / N as u32;
    if !(10..=218).contains(&avg) {
        return None;
    }
    // Normalize contrast without amplifying faint dust strokes.
    for x in &mut pixels {
        *x = ((*x as u32 * 76) / avg.clamp(47, 107)).min(255) as u8
    }
    Some(Feature {
        aspect: ((ww as f32 / hh as f32).ln() * 128.).round() as i16,
        pixels,
    })
}

pub fn distance(a: &Feature, b: &Feature) -> u32 {
    let mut sum = (a.aspect as i32 - b.aspect as i32).pow(2) as u32 * 200;
    for j in 0..N {
        let d = a.pixels[j] as i32 - b.pixels[j] as i32;
        sum += (d * d) as u32;
    }
    sum / N as u32
}
pub struct Model {
    pub items: Vec<(String, Feature)>,
    pub threshold: u32,
}
pub struct Guess<'a> {
    pub word: &'a str,
    pub cost: u32,
    pub margin: u32,
}
impl Guess<'_> {
    pub fn accepted(&self, threshold: u32) -> bool {
        self.cost <= threshold && self.margin >= 17
    }
}

impl Model {
    pub fn load(mut data: &[u8]) -> Self {
        assert_eq!(&data[..4], b"LKH1"); // A build-time artifact, never user data.
        let threshold = u32::from_le_bytes(data[4..8].try_into().unwrap());
        data = &data[8..];
        let mut items = Vec::new();
        while !data.is_empty() {
            let len = data[0] as usize;
            let word = std::str::from_utf8(&data[1..1 + len]).unwrap().to_string();
            data = &data[1 + len..];
            let aspect = i16::from_le_bytes([data[0], data[1]]);
            let pixels = data[2..2 + N].try_into().unwrap();
            items.push((word, Feature { aspect, pixels }));
            data = &data[2 + N..];
        }
        Self { items, threshold }
    }
    pub fn predict(&self, x: &Feature) -> Guess<'_> {
        let (mut best, mut second, mut label) = (u32::MAX, u32::MAX, "");
        let start = self
            .items
            .partition_point(|(_, f)| f.aspect < x.aspect - 60);
        for (word, f) in &self.items[start..] {
            if f.aspect > x.aspect + 60 {
                break;
            }
            let cost = distance(f, x);
            if cost < best {
                if word != label {
                    second = best
                }
                label = word;
                best = cost;
            } else if word != label {
                second = second.min(cost)
            }
        }
        Guess {
            word: label,
            cost: best,
            margin: ((second - best) as u64 * 100 / (second as u64 + 1)) as u32,
        }
    }
}
