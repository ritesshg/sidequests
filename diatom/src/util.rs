use crate::Diatom;
use std::path::PathBuf;

impl Diatom {
    pub fn srgb_to_linear(&self, v: u16) -> f32 {
        let x = v as f32 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    }

    pub fn resolve_path(&self, path: &str) -> std::io::Result<PathBuf> {
        let path = PathBuf::from(path);

        if path.is_absolute() {
            return Ok(path);
        }
        return Ok(std::env::current_dir()?.join(path));
    }

    pub fn log<T: FnOnce()>(&self, log: T) {
        if self.verbose {
            log();
        }
    }
}
