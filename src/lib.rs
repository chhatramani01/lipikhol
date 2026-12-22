pub mod ocr;
mod tools;
mod vision;
pub use tools::{preeti, roman, transform};
mod formats;
pub use formats::{read, repair};
mod layouts;
pub mod pdf;
pub mod text;
pub use pdf::{Page, Report, Span, extract, extract_with};
pub use text::{Font, convert};

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use serde::Deserialize;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    #[derive(Deserialize)]
    struct Options {
        font: Option<String>,
        scan: Option<[usize; 2]>,
        filename: Option<String>,
        #[serde(default)]
        overrides: BTreeMap<String, String>,
    }
    thread_local! {
     static IO: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    }
    /// One transaction per instance. Input is header JSON followed by raw bytes.
    #[unsafe(no_mangle)]
    pub extern "C" fn reserve(len: usize) -> *mut u8 {
        if len > 65 * 1024 * 1024 {
            return std::ptr::null_mut();
        }
        IO.with_borrow_mut(|b| {
            b.resize(len, 0);
            b.as_mut_ptr()
        })
    }
    fn decode(b: &[u8], h: usize) -> Result<Vec<u8>, String> {
        let (head, data) = b.split_at_checked(h).ok_or("Bad header")?;
        let cfg: Options = serde_json::from_slice(head).map_err(|_| "Invalid options")?;
        if let Some([w, h]) = cfg.scan {
            return serde_json::to_vec(&ocr::recognize(data, w, h)?).map_err(|e| e.to_string());
        }
        if let Some(name) = cfg.font {
            let text = std::str::from_utf8(data).map_err(|_| "Invalid UTF-8")?;
            let out = transform(text, &name)?;
            return serde_json::to_vec(&serde_json::json!({"text":out})).map_err(|e| e.to_string());
        }
        serde_json::to_vec(&read(
            data,
            cfg.filename.as_deref().unwrap_or(""),
            &cfg.overrides,
        )?)
        .map_err(|e| e.to_string())
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn run(header: usize) -> usize {
        IO.with_borrow_mut(|b| {
            *b = decode(b, header)
                .unwrap_or_else(|e| serde_json::json!({"error":e}).to_string().into_bytes());
            b.len()
        })
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn result() -> *const u8 {
        IO.with_borrow(|b| b.as_ptr())
    }
}
