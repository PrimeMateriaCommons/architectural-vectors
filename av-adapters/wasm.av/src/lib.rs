use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct PrismWasmEngine {
    initialized: bool,
}

#[wasm_bindgen]
impl PrismWasmEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self { initialized: true }
    }

    #[wasm_bindgen]
    pub fn verify_invariant(&self, state_hash: &str) -> bool {
        !state_hash.is_empty() && self.initialized
    }
}
