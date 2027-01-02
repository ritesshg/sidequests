use crate::Diatom;
use image::{
    DynamicImage, GenericImageView, ImageError, ImageReader, imageops::FilterType,
};
use std::{
    fs::OpenOptions,
    io::Write,
    path::{MAIN_SEPARATOR_STR, PathBuf},
};

impl Diatom {
    fn downscale_image(
        &self,
        w: u32,
        h: u32,
        img: DynamicImage,
    ) -> Result<DynamicImage, ImageError> {
        // let downscale_width = 8;
        // let downscale_height = 12; // downscale_width * 1.5

        let new_w = w / (self.downscale_width as u32);
        let new_h = h / (self.downscale_height as u32);

        self.log(|| {
            println!("original width: {w}, height: {h}");
            println!("expected width: {new_w}, height: {new_h}");
        });

        // let downscaled_image = img.resize(new_w, new_h, FilterType::Lanczos3);
        let downscaled_image = img.resize_exact(new_w, new_h, FilterType::Triangle);
        // let downscaled_image = img.resize_to_fill(new_w, new_h, FilterType::Triangle);

        return Ok(downscaled_image);
    }

    pub fn create_ascii_art(&self) -> Result<String, ImageError> {
        // let ascii_chars = vec![" ", "`", "'", ".", ",", "~", "#", "@", "■"];
        let ascii_chars = vec![" ", ".", ";", "c", "o", "P", "O", "?", "@", "■"];
        // ascii_chars.reverse(); // takes light mode into account

        // let img_path = PathBuf::from(format!("{pwd}/{}", self.file_path));
        let img_path = self
            .resolve_path(&self.file_path.to_string_lossy())
            .expect("Error resolving file path");

        self.log(|| {
            println!("PWD: {:#?}\npath: {:#?}", self.pwd, img_path);
        });

        let img = ImageReader::open(img_path)
            .expect("Couldn't open image")
            .decode()
            .expect("something went wrong decoding the image");

        let mut w = img.width();
        let mut h = img.height();
        self.log(|| {
            println!(
                "\ntotal pixels: {} & total raw data length: {}\n",
                w * h,
                img.as_bytes().len()
            );
        });

        let downscaled_image = self.downscale_image(w, h, img)?;
        (w, h) = downscaled_image.dimensions();

        let gray = downscaled_image.to_luma8();
        self.log(|| {
            println!("downscaled width {:?}, height: {:?}\n", w, h);
        });

        let logfile = "output6.log";
        let file_path = &PathBuf::from(format!(
            "{}{MAIN_SEPARATOR_STR}testdata{MAIN_SEPARATOR_STR}{logfile}",
            self.pwd
        ));

        // cleans up existing content
        std::fs::write(&file_path, "")?;
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(file_path)?;

        let available_ascii_chars = (ascii_chars.len() - 1) as u16;

        // nested loop for ascii rendering
        for y in 0..h {
            for x in 0..w {
                let lumen = gray.get_pixel(x, y).0[0] as u16;
                let lum = self.srgb_to_linear(lumen);

                // let ascii_index = lumen / 255.0 * available_ascii_chars; -> this only works with float
                // let ascii_index = lumen * available_ascii_chars / 255;
                let ascii_index = ((lum * 10.0) as u16).min(available_ascii_chars);
                let according_ascii_char =
                    ascii_chars.get(ascii_index as usize).unwrap();

                file.write_all(according_ascii_char.as_bytes())?
            }
            file.write_all("\n".as_bytes())?
        }

        return Ok(file_path.to_string_lossy().to_string());
    }
}
