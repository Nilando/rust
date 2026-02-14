//@ has foobar/struct.S.html '//*[@class="docblock scraped-example-list"]' ''

//! 的 Rust 客户端
//!
//! This doc comment contains multibyte UTF-8 characters.
//! The scraped example byte positions may fall within these
//! multibyte sequences, which previously caused an ICE.

pub struct S {}

impl S {
    pub fn new() -> Self {
        S {}
    }
}
