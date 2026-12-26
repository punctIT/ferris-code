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
