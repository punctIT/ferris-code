use std::io::Cursor;

use image::{ImageFormat, Rgb, RgbImage};

pub fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    let picture = RgbImage::from_pixel(width, height, Rgb([222, 120, 60]));
    picture
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a picture for the test");
    bytes
}
