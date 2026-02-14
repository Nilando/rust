//@ needs-target-std
// Test that rustdoc doesn't ICE when scraping examples from code
// with multibyte UTF-8 characters in doc comments.
// The byte positions from scraped example metadata may fall within
// multibyte character sequences, which must be adjusted to valid
// UTF-8 boundaries before creating spans.

#[path = "../rustdoc-scrape-examples-remap/scrape.rs"]
mod scrape;

fn main() {
    scrape::scrape(&[], &[]);
}
