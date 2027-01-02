use clap::Parser;
use std::path::PathBuf;

mod art;
mod util;

/// Default output dimensions for downscaling images, formatted as width x height,
/// where height is 1.5 times the width.
const DEFAULT_DOWNSCALE_DIMENSION: &str = "8x12";

#[derive(Parser, Debug)]
#[command(version,
    about = "A CLI that converts images or videos to ASCII art",
    long_about = None
)]
struct Diatom {
    /// File path of an image or a video to convert to ascii art
    #[arg(short, long = "file-path")]
    file_path: PathBuf,
    /// Downscale dimension, written as WxH, where H>W eg: 14x15.
    /// Recommended height is 1.2-1.5 times the width
    #[arg(short, long, default_value_t = String::from(DEFAULT_DOWNSCALE_DIMENSION))]
    downscale_dimension: String,
    /// Enable diagnostic logging
    #[arg(short, long, default_value_t = false)]
    verbose: bool,

    #[arg(skip)]
    pwd: String,
    #[arg(skip)]
    downscale_width: u8,
    #[arg(skip)]
    downscale_height: u8,
}

impl Diatom {
    fn init() -> Self {
        // parse cli arguments
        let mut diatom = Diatom::parse();

        diatom.pwd = std::env::current_dir()
            .expect("Error resolving pwd")
            .to_string_lossy()
            .to_string();

        (diatom.downscale_width, diatom.downscale_height) = diatom
            .downscale_dimension
            .split_once("x")
            .and_then(|(w, h)| {
                Some((w.trim().parse::<u8>().ok()?, h.trim().parse::<u8>().ok()?))
            })
            .expect("invalid pair");

        return diatom;
    }
}

// cargo run --manifest-path diatom/Cargo.toml
// cargo run -- -h
// cargo run -- -v -f 'testdata/eremika.png' -d 8x12
fn main() {
    let diatom = Diatom::init();
    // println!("{:#?}", diatom);

    match diatom.create_ascii_art() {
        Ok(output_file_path) => {
            println!("Success, file at {output_file_path}");
        }
        Err(e) => {
            eprintln!("{}", e);
        }
    }
}
