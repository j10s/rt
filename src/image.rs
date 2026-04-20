use imgref::Img;
use rgb::RGB8;

use std::{
    fs::File,
    io::{BufWriter, Result},
    path::Path,
};

pub struct Image {
    pixel_buf: Img<Vec<RGB8>>,
}

impl Image {
    pub fn new(height: usize, width: usize) -> Self {
        let pixel_buf = Img::new(vec![RGB8::default(); width * height], width, height);

        Image { pixel_buf }
    }

    pub fn pixels_mut(&mut self) -> &mut Vec<RGB8> {
        self.pixel_buf.buf_mut()
    }

    pub fn save<P>(&mut self, path: P) -> Result<()>
    where
        P: AsRef<Path>,
    {
        let file = File::create(path)?;
        let ref mut w = BufWriter::new(file);

        let (buf, width, height) = self.pixel_buf.as_contiguous_buf();
        let mut encoder = png::Encoder::new(w, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();

        writer.write_image_data(bytemuck::cast_slice(buf)).unwrap();

        Ok(())
    }
}
