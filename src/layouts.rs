//! Transcribed from glyph proofs. Each cell is a key position, starting at
//! decimal 33. A dot with a ring denotes an unused position.
use super::text::Font;
use std::collections::HashMap;
pub type Keys = HashMap<char, &'static str>;
const LETTERS: &str = "
१ ू ३ ४ ५ ७ ु ९ ० ८ ं , ( । र
ण् ज्ञ द्द घ द्ध छ ट ठ ड ढ स् स ? . श्र रु
२ ब् द्य ऋ म् भ् ँ न् ज् क्ष् व् प् ी ः ल् इ
ए त्त च् क् त् ग् ख् ध् ह् थ् श् ृ ् े ६ )
ञ ब द अ म भ ा न ज ष् व प ि ◌ ल य
उ त्र च क त ग ख ध ह थ श { ्र ै ्रँ";
fn row(map: &mut Keys, start: u8, letters: &'static str) {
    for (n, cell) in letters.split_whitespace().enumerate() {
        if cell == "◌" {
            continue;
        }
        let b = start + n as u8;
        let key = encoding_rs::WINDOWS_1252
            .decode(&[b])
            .0
            .chars()
            .next()
            .unwrap();
        map.insert(key, cell);
    }
}
pub fn layout(font: Font) -> Keys {
    use Font::*;
    if font == Himali1993 {
        return serde_json::from_str(include_str!("himali1993.json")).unwrap();
    }
    let mut m = Keys::new();
    row(&mut m, 33, LETTERS);
    row(
        &mut m,
        161,
        "ज्ञ् द्ध द्य ◌ ्र ट्ट ठ्ठ ◌ ◌ ङ ◌ ◌ ◌ ◌ ◌ ङ्ग + ◌ ◌ झ ◌ ष्ठ",
    );
    row(&mut m, 198, "”");
    row(&mut m, 216, "च्");
    row(&mut m, 223, "झ्");
    row(&mut m, 229, "द्व “ ॐ");
    row(&mut m, 247, "/");
    match font {
        Himali | PCS | Himalaya | Everest => {
            row(&mut m, 33, "ज्ञ ु घ द्ध छ ठ ू ढ ण् ड");
            row(&mut m, 48, "० १ २ ३ ४ ५ ६ ७ ८ ९");
            row(&mut m, 64, "द्द");
            row(&mut m, 70, "ा");
            row(&mut m, 94, "ट");
            row(&mut m, 164, "ँ ऋ");
            row(&mut m, 170, "ञ");
            row(&mut m, 174, "+");
            row(&mut m, 177, "◌ ◌ ◌ झ");
            m.remove(&'±');
            row(&mut m, 209, "ङ् ू ◌ क्ष");
            row(&mut m, 217, "ह ु");
            row(&mut m, 233, "ङ्ग ◌ ◌ ◌ ष् ◌ ◌ ङ्");
            row(&mut m, 248, "र ् ◌ ू");
            if font == PCS {
                row(&mut m, 60, "^ . श्र रू");
                row(&mut m, 96, "्रँ");
                row(&mut m, 126, "ङ्ग");
                row(&mut m, 67, "=")
            }
            if font == Everest {
                row(&mut m, 63, "रू")
            }
        }
        Kanchan => {
            row(&mut m, 65, "द्व");
            row(&mut m, 96, "ॅ");
            row(&mut m, 131, "रु ङ् ह्");
            row(&mut m, 137, "ॐ");
            m.retain(|c, _| (*c as u32) < 160);
        }
        Sagarmatha => {
            row(&mut m, 130, ") द्र ् ... ; े ृ ङ { ै त्");
            row(&mut m, 145, "‘ ’ ँ");
            row(&mut m, 156, "त्र");
            row(&mut m, 164, "!");
            row(&mut m, 172, "ु ◌ र");
            row(&mut m, 180, "झ भ ष्ठ ज्ञ ङ्ग ◌ ◌ ...");
            row(&mut m, 197, "फ ” प ष् स");
            row(&mut m, 210, "ू ◌ क्ष");
            row(&mut m, 217, "ह ◌ ◌ % ◌ ट्ट");
            row(&mut m, 232, "द्र");
            row(&mut m, 248, "र");
        }
        Kantipur => {
            row(&mut m, 132, "ध्र ‘");
            row(&mut m, 137, "भ ◌ ङ्ग त्");
            row(&mut m, 145, "‘ ’ ँ");
            row(&mut m, 149, "ङ्क - – ऽ");
            row(&mut m, 155, "ऽ त्र");
            row(&mut m, 168, "ङ्ग");
            row(&mut m, 172, "... ◌ र");
            row(&mut m, 194, "र");
            row(&mut m, 200, "ष्");
            row(&mut m, 203, "ङ्ग न्न ङ्क");
            row(&mut m, 210, "... ◌ क्ष");
            row(&mut m, 218, "’");
            row(&mut m, 248, "र");
        }
        _ => {
            row(&mut m, 132, "ध्र ‘");
            row(&mut m, 136, "प भ ◌ ङ्ग");
            row(&mut m, 145, "ु");
            row(&mut m, 149, "ङ्क - – ऽ");
            row(&mut m, 155, "द्र");
            row(&mut m, 197, "हृ");
            row(&mut m, 203, "ङ्ग न्न ङ्क ङ्ग");
            row(&mut m, 214, "= ◌ च् ; ’ ! % ष्ठ .");
            if font == Siddhi {
                row(&mut m, 48, "० १ २ ३ ४ ५ ६ ७ ८ ९ र् स र")
            }
            if font == Himchuli {
                row(&mut m, 70, "ा")
            }
            if matches!(font, Ganess | Rukmini | Kamana | Sapana) {
                row(&mut m, 63, "रू")
            }
        }
    }
    // Recurrent alternate glyphs in the civil code and film regulations.
    // Printed context distinguishes, e.g., राष्ट्रिय from words ending in reph.
    if !matches!(font, Himali | Himalaya | PCS | Everest | Kanchan) {
        for (key, value) in [
            ('¿', "रू"),
            ('§', "ट्ट"),
            ('«', "्र"),
            ('¥', "र्‍"),
            ('ˆ', "फ्"),
            ('‰', "झ्"),
            ('°', "ङ्क"),
            ('·', "ङ्ग"),
            ('Ç', "फ्"),
            ('“', "ँ"),
        ] {
            m.insert(key, value);
        }
    }
    m
}
