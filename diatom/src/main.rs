// #[allow(dead_code)]

use crate::art::create_ascii_art;

mod art;
mod util;

// cargo run --manifest-path diatom/Cargo.toml
fn main() {
    // println!("size of ascii_chars vec: {}", ascii_chars.len());
    println!("diatom here");

    match create_ascii_art() {
        Ok(b) => println!("Success {}", b),
        Err(e) => eprintln!("{}", e),
    }
}
