// #[allow(dead_code)]

use clap::Parser;
use std::path::PathBuf;

mod art;
mod util;

#[derive(Parser, Debug)]
#[command(version,
    about = "A CLI that converts images or videos to ascii art",
    long_about = None
)]
struct Diatom {
    /// File path of an image or a video to convert to ascii art
    #[arg(short, long = "file")]
    file_path: PathBuf,

    /// Enable diagnostic logging
    #[arg(short, long, default_value_t = false)]
    verbose: bool,

    #[arg(skip)]
    pwd: String,
}

// cargo run --manifest-path diatom/Cargo.toml
// cargo run -- --help
// cargo run -- -v -f 'testdata/eremika.png'
fn main() {
    let mut diatom = Diatom::parse();
    diatom.init();

    // println!("{:#?}", diatom);

    match diatom.create_ascii_art() {
        Ok(output_file_path) => {
            println!("Success, file at {output_file_path}");
            // diatom.log(|| {
            //     println!("Success, file at {output_file_path}");
            // });
        }
        Err(e) => eprintln!("{}", e),
    }
}
