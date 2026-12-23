use eframe::egui::{ColorImage, Vec2, vec2};
use image::ImageFormat;
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};
use windows::core::{GUID, HRESULT, Result as Outcome};

use crate::platform::pdf::Trouble;

const AS_BMP: GUID = GUID::from_u128(0x69be_8bb4_d66d_47c8_865a_ed15_8943_3782);
const WRONG_PASSWORD: HRESULT = HRESULT(0x8007_052B_u32.cast_signed());

pub struct Paper(PdfDocument);

impl Paper {
    pub fn open(bytes: &[u8]) -> Result<Self, Trouble> {
        load(bytes).map(Self).map_err(|err| {
            if err.code() == WRONG_PASSWORD {
                Trouble::HasPassword
            } else {
                Trouble::CantRead
            }
        })
    }

    pub fn sizes(&self) -> Vec<Vec2> {
        let count = self.0.PageCount().unwrap_or(0);
        let size = |page: u32| {
            let size = self.0.GetPage(page)?.Size()?;
            Outcome::Ok(vec2(size.Width, size.Height))
        };
        (0..count)
            .map(|page| size(page).unwrap_or(Vec2::ZERO))
            .collect()
    }

    pub fn draw(&self, page: usize, width: u32) -> Option<ColorImage> {
        let bytes = self.draw_as_bmp(u32::try_from(page).ok()?, width).ok()?;
        let image = image::load_from_memory_with_format(&bytes, ImageFormat::Bmp).ok()?;
        let image = image.into_rgb8();
        let size = [image.width() as usize, image.height() as usize];
        Some(ColorImage::from_rgb(size, image.as_raw()))
    }

    fn draw_as_bmp(&self, page: u32, width: u32) -> Outcome<Vec<u8>> {
        let page = self.0.GetPage(page)?;
        let options = PdfPageRenderOptions::new()?;
        options.SetDestinationWidth(width)?;
        options.SetIsIgnoringHighContrast(true)?;
        options.SetBitmapEncoderId(AS_BMP)?;
        let stream = InMemoryRandomAccessStream::new()?;
        page.RenderWithOptionsToStreamAsync(&stream, &options)?
            .join()?;
        page.Close()?;
        let length = u32::try_from(stream.Size()?).unwrap_or(0);
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0)?)?;
        reader.LoadAsync(length)?.join()?;
        let mut bytes = vec![0; length as usize];
        reader.ReadBytes(&mut bytes)?;
        Ok(bytes)
    }
}

fn load(bytes: &[u8]) -> Outcome<PdfDocument> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    PdfDocument::LoadFromStreamAsync(&stream)?.join()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pdf(pages: usize) -> Vec<u8> {
        let mut text = b"%PDF-1.4\n".to_vec();
        let mut places = Vec::new();
        let kids: Vec<String> = (0..pages).map(|i| format!("{} 0 R", 4 + i)).collect();
        let mark = "0 0 1 rg 0 0 100 100 re f";
        let mut objects = vec![
            "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
            format!("<</Type/Pages/Count {pages}/Kids[{}]>>", kids.join(" ")),
            format!("<</Length {}>>stream\n{mark}\nendstream", mark.len()),
        ];
        objects.extend((0..pages).map(|_| {
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 400]/Contents 3 0 R>>".to_owned()
        }));
        for (i, object) in objects.iter().enumerate() {
            places.push(text.len());
            text.extend(format!("{} 0 obj\n{object}\nendobj\n", i + 1).bytes());
        }
        let start = text.len();
        let count = objects.len() + 1;
        text.extend(format!("xref\n0 {count}\n0000000000 65535 f \n").bytes());
        for place in places {
            text.extend(format!("{place:010} 00000 n \n").bytes());
        }
        let end = format!("trailer<</Size {count}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF");
        text.extend(end.bytes());
        text
    }

    #[test]
    fn pages_are_drawn_as_wide_as_asked() {
        let paper = Paper::open(&pdf(2)).unwrap();
        let sizes = paper.sizes();
        assert_eq!(sizes.len(), 2);
        assert!((sizes[0].y / sizes[0].x - 2.0).abs() < 0.01);
        let drawn = paper.draw(1, 300).unwrap();
        assert_eq!(drawn.resolution(), [300, 600]);
        let at = |x: usize, y: usize| drawn.pixels()[y * 300 + x].to_array();
        assert_eq!(at(20, 580), [0, 0, 255, 255]);
        assert_eq!(at(280, 20), [255, 255, 255, 255]);
        assert!(paper.draw(7, 300).is_none());
    }

    #[test]
    fn other_files_are_not_pdfs() {
        assert_eq!(Paper::open(b"just words").err(), Some(Trouble::CantRead));
        assert_eq!(Paper::open(b"").err(), Some(Trouble::CantRead));
    }
}
