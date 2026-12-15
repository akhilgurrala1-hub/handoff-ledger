use ledger_core::{audit, parse};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn sample() -> String {
    ledger_core::demo()
}

#[wasm_bindgen]
pub fn reconcile(input: &str, markdown: bool) -> Result<String, String> {
    let mut events = Vec::new();
    for file in input.split('\0') {
        events.extend(parse(file)?)
    }
    let report = audit(events)?;
    Ok(if markdown {
        report.markdown()
    } else {
        report.json()
    })
}
