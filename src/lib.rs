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
        if let Some(name) = cfg.font {
            let text = std::str::from_utf8(data).map_err(|_| "Invalid UTF-8")?;
            let out = convert(text, Font::identify(&name).ok_or("Unknown font")?);
            return serde_json::to_vec(&serde_json::json!({"text":out})).map_err(|e| e.to_string());
        }
        serde_json::to_vec(&extract_with(data, &cfg.overrides)?).map_err(|e| e.to_string())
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
