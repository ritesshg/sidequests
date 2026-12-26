use image::{ImageError, ImageReader};
use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};

pub fn create_ascii_art() -> Result<bool, ImageError> {
    const TEST_FILE_NAME: &str = "testdata/eremika.png";
    let ascii_chars: Vec<&str> = vec!["`", "'", ".", ",", "~", "#", "@", "M"];
    // let ascii_chars: Vec<&str> = vec![".", "-", "=", "+", "*", "x", "#", "$", "&", "X", "@"];

    let pwd = match env::var("PWD") {
        Ok(value) => value,
        Err(_) => panic!("couldn't find env variable PWD"),
    };
    let img_path = PathBuf::from(format!("{pwd}/{TEST_FILE_NAME}"));

    // println!("PWD: {:#?}, path: {:#?}", pwd, img_path);
    // return Ok(true);

    let img = ImageReader::open(img_path)
        .expect("Couldn't open image")
        .decode()
        .expect("something went wrong decoding the image");

    println!(
        "total pixels: {} & total raw data length: {}",
        img.height() * img.width(),
        img.as_bytes().len()
    );

    // let gray = img.grayscale();
    let gray = img.to_luma8();
    let (w, h) = gray.dimensions();
    println!("width {:?}, height: {:?}", w, h);

    let logfile = "output52.log";
    let file_path = PathBuf::from(format!("{pwd}/testdata/{logfile}"));

    // cleans up existing content
    fs::write(&file_path, "")?;
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(file_path)?;

    let available_ascii_chars = (ascii_chars.len() - 1) as u16;

    for y in 0..(h - 1) {
        for x in 0..(w - 1) {
            let lumen = gray.get_pixel(x, y).0[0] as u16;

            // let ascii_index = lumen / 255.0 * available_ascii_chars; -> this only works with float
            let ascii_index = lumen * available_ascii_chars / 255;
            let according_ascii_char = ascii_chars.get(ascii_index as usize).unwrap();

            file.write_all(according_ascii_char.as_bytes())?
        }
        file.write_all("\n".as_bytes())?
    }

    return Ok(true);
}
