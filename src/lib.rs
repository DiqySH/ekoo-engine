mod utils;

use std::i32;

use wasm_bindgen::prelude::*;
use js_sys::Int32Array;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet() {
    alert("Hello, wasm-engine!");
}

#[wasm_bindgen]
pub fn test(target: i32) -> Int32Array {
    let mut numbers = Vec::with_capacity(target as usize);

    for number in 1..target {
        numbers.push(number);
    }

    Int32Array::from(numbers.as_slice())
}

