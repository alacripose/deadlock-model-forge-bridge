//! The pages workflow's pin check.
//!
//! The page itself is rendered by the family dev kit: `devkit-example page --pins site/index.pins.json
//! --out site/index.html`. This binary does not render anything, so it cannot drift from the kit. It
//! only answers one question, with a named refusal: is the committed page the page its pins file
//! names?
//!
//!     cargo run --release --bin page-pin -- site/index.html site/index.pin.json

use std::path::Path;

#[path = "../page_content.rs"]
mod page_content;

fn digest(path: &str) -> Result<String, String> {
    let bytes =
        std::fs::read(path).map_err(|error| format!("page-pin-unreadable: {path} ({error})"))?;
    Ok(format!("blake3:{}", blake3::hash(&bytes).to_hex()))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: page-pin <site/index.html> <site/index.pin.json>");
        std::process::exit(2);
    }
    let (page, pin_path) = (&args[0], &args[1]);
    if !Path::new(page).is_file() {
        eprintln!("REFUSED page-pin-unreadable: {page} is not on disk");
        std::process::exit(1);
    }
    let text = match std::fs::read_to_string(pin_path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("REFUSED page-pin-unreadable: {pin_path} ({error})");
            std::process::exit(1);
        }
    };
    let pin: serde_json::Value = match serde_json::from_str(&text) {
        Ok(pin) => pin,
        Err(error) => {
            eprintln!("REFUSED page-pin-not-json: {pin_path} ({error})");
            std::process::exit(1);
        }
    };
    let wanted = pin
        .get("page")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    let pins_wanted = pin
        .get("pins")
        .and_then(|value| value.as_str())
        .unwrap_or("");
    let found = match digest(page) {
        Ok(found) => found,
        Err(refusal) => {
            eprintln!("REFUSED {refusal}");
            std::process::exit(1);
        }
    };
    let pins_text = match std::fs::read_to_string("site/index.pins.json") {
        Ok(text) => text,
        Err(error) => {
            eprintln!("REFUSED page-pin-unreadable: site/index.pins.json ({error})");
            std::process::exit(1);
        }
    };
    if pins_text.replace("\r\n", "\n") != page_content::pins_json() {
        eprintln!("REFUSED page-pins-not-from-writer: site/index.pins.json differs from src/page_content.rs");
        std::process::exit(1);
    }
    let pins_found = format!("blake3:{}", blake3::hash(pins_text.as_bytes()).to_hex());
    if found != wanted {
        eprintln!("REFUSED page-pin-mismatch: {page} is {found}, and the pin names {wanted}");
        std::process::exit(1);
    }
    if pins_found != pins_wanted {
        eprintln!(
            "REFUSED page-pin-mismatch: site/index.pins.json is {pins_found}, and the pin names \
             {pins_wanted}"
        );
        std::process::exit(1);
    }
    println!("held page-pin: {page} {found} from site/index.pins.json {pins_found}");
}
