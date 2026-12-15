//! Prints the bridge site pins from the page content writer.
//!
//!     cargo run --release --bin page-pins > site/index.pins.json

#[path = "../page_content.rs"]
mod page_content;

fn main() {
    print!("{}", page_content::pins_json());
}
