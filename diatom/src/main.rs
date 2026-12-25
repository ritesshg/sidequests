// #[allow(dead_code)]

use crate::ascii_art::bruh;

mod ascii_art;

// cargo run --manifest-path diatom/Cargo.toml
fn main() {
    // println!("size of ascii_chars vec: {}", ascii_chars.len());
    let _x: i8 = 2;
    println!("diatom here");

    match bruh() {
        Ok(b) => println!("Success {}", b),
        Err(e) => eprintln!("{}", e),
    }
}
