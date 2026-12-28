use crate::util::srgb_to_linear;
use image::{ImageError, ImageReader, imageops::FilterType};
use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
};

pub fn create_ascii_art() -> Result<bool, ImageError> {
    // let ascii_chars = vec!["`", "'", ".", ",", "~", "#", "■", "@", "R"];
    let ascii_chars = vec![" ", ".", ";", "c", "o", "P", "O", "?", "@", "■"];
    // ascii_chars.reverse(); // takes dark mode into account

    const TEST_FILE_NAME: &str = "testdata/eremika.png";
    const DOWNSCALE_TEST_FILE_NAME: &str = "testdata/eremika__.png";
    // const TEST_FILE_NAME: &str = "testdata/eremika__.png";

    let pwd = match env::var("PWD") {
        Ok(value) => value,
        Err(_) => panic!("couldn't find env variable PWD"),
    };
    // let img_path = PathBuf::from(format!("{pwd}/{TEST_FILE_NAME}"));
    // let img_path = Path::new(&pwd).join(TEST_FILE_NAME);

    const RUN_DOWNSCALE_CODE: bool = false;
    const USE_DOWNSCALE_IMAGE: bool = true;

    let img_path = PathBuf::from(format!(
        "{pwd}/{}",
        if USE_DOWNSCALE_IMAGE && !RUN_DOWNSCALE_CODE {
            DOWNSCALE_TEST_FILE_NAME
        } else {
            TEST_FILE_NAME
        }
    ));

    println!("PWD: {:#?}, path: {:#?}", pwd, img_path);
    // return Ok(true);

    let img = ImageReader::open(img_path)
        .expect("Couldn't open image")
        .decode()
        .expect("something went wrong decoding the image");

    let (w, h) = (img.width(), img.height());
    println!(
        "total pixels: {} & total raw data length: {}",
        w * h,
        img.as_bytes().len()
    );

    if RUN_DOWNSCALE_CODE {
        let downscale_width = 8;
        let downscale_height = 12; // downscale_width * 1.5

        let new_w = w / downscale_width;
        let new_h = h / downscale_height;

        println!("original width: {w}, height: {h}");
        println!("expected width: {new_w}, height: {new_h}");

        // let downscaled_image = img.resize(new_w, new_h, FilterType::Lanczos3);
        let downscaled_image = img.resize_exact(new_w, new_h, FilterType::Triangle);
        // let downscaled_image = img.resize_to_fill(new_w, new_h, FilterType::Triangle);
        println!(
            "downscaled width: {:#?}, height: {:#?}",
            downscaled_image.width(),
            downscaled_image.height()
        );
        downscaled_image
            .save(format!("{pwd}/{DOWNSCALE_TEST_FILE_NAME}"))
            .unwrap();

        return Ok(true);
    }

    // let gray = img.grayscale();
    let gray = img.to_luma8();
    println!("width {:?} & height: {:?}", w, h);

    let logfile = "output52.log";
    let file_path = PathBuf::from(format!("{pwd}/testdata/{logfile}"));

    // cleans up existing content
    fs::write(&file_path, "")?;
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(file_path)?;

    let available_ascii_chars = (ascii_chars.len() - 1) as u16;

    // ascii rendering nested loop
    for y in 0..h {
        for x in 0..w {
            let lumen = gray.get_pixel(x, y).0[0] as u16;
            let lum = srgb_to_linear(lumen);

            // let ascii_index = lumen / 255.0 * available_ascii_chars; -> this only works with float
            // let ascii_index = lumen * available_ascii_chars / 255;
            let ascii_index = ((lum * 10.0) as u16).min(available_ascii_chars);
            let according_ascii_char = ascii_chars.get(ascii_index as usize).unwrap();

            file.write_all(according_ascii_char.as_bytes())?
        }
        file.write_all("\n".as_bytes())?
    }

    return Ok(true);
}
