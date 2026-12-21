//! The document printer on documents built from arbitrary bytes, in both
//! modes: no panic, every token printed once, the output verifies and has
//! no whitespace at the end of a line, and a document built the same way
//! over the output prints it back. The checks are `check` in
//! `tests/support/doc_gen.rs`, where the integration tests replay inputs
//! this target failed on.

#![no_main]

use libfuzzer_sys::fuzz_target;

mod api {
    pub use chairlift::doc;
    pub use chairlift::lexer;
    pub use chairlift::split;
    pub use chairlift::verify;
}

#[path = "../../tests/support/doc_gen.rs"]
mod doc_gen;

fuzz_target!(|data: &[u8]| doc_gen::check(data));
