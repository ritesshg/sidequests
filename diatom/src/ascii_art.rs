use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};

use image::{DynamicImage, ImageError, ImageReader};

// use crate::ASCII_CHARS;

// use crate::ASCII_CHARS;

pub fn bruh() -> Result<bool, ImageError> {
    let ascii_chars: Vec<&str> = vec!["`", "'", ".", ",", "~", "#", "@", "M"];
    // let ascii_chars: Vec<&str> = vec![".", "-", "=", "+", "*", "x", "#", "$", "&", "X", "@"];

    let path = r"G:\personal\sidequests\diatom\testdata\eremika.png";
    let path_ = PathBuf::from(path);
    // let image = image::open(path).unwrap();
    // image.grayscale()
    let img = ImageReader::open(path_)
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

    let file_path = r"G:\personal\sidequests\diatom\testdata\output5.log";
    fs::write(file_path, "")?;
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
            // file.write_all(format!("{:#?}, {:#?}, _{:#?}_\n", x, y, px).as_bytes())?

            file.write_all(ascii_chars[ascii_index as usize].as_bytes())?
        }
        file.write_all("\n".as_bytes())?
    }

    // for (x, y, px) in gray.enumerate_pixels() {
    //     file.write_all(format!("{:#?}, {:#?}, _{:#?}_\n", x, y, px).as_bytes())?;
    // }

    return Ok(true);
}

fn _log_output(img: &DynamicImage, logfile_name: &str) -> Result<(), ImageError> {
    let path = PathBuf::from(format!(
        r"G:\personal\sidequests\diatom\testdata\{}",
        logfile_name
    ));
    fs::write(&path, format!("image details: \n{:#?}", img))?;
    return Ok(());
}
