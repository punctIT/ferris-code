use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat8bppGray, GUID_WICPixelFormat32bppPBGRA,
    IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::core::{GUID, Result};

const BEACH: &[u8] = include_bytes!("../../../../windows/art/beach.jpg");
const FERRIS: &[u8] = include_bytes!("../../../../windows/art/ferris.jpg");
const SHAPE: &[u8] = include_bytes!("../../../../windows/art/ferris-shape.png");

pub struct Picture {
    pub size: [u32; 2],
    pub pixels: Vec<u8>,
}

pub struct Art {
    pub beach: Picture,
    pub ferris: Picture,
}

impl Art {
    pub fn read() -> Result<Self> {
        let factory: IWICImagingFactory =
            unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)? };
        let color = &GUID_WICPixelFormat32bppPBGRA;
        let beach = read(&factory, BEACH, color, 4)?;
        let mut ferris = read(&factory, FERRIS, color, 4)?;
        let shape = read(&factory, SHAPE, &GUID_WICPixelFormat8bppGray, 1)?;
        for (pixel, shape) in ferris
            .pixels
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(shape.pixels)
        {
            pixel[3] = shape;
            pixel[..3]
                .iter_mut()
                .for_each(|part| *part = (*part).min(shape));
        }
        Ok(Self { beach, ferris })
    }
}

fn read(factory: &IWICImagingFactory, bytes: &[u8], format: &GUID, pixel: u32) -> Result<Picture> {
    unsafe {
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(bytes)?;
        let how = WICDecodeMetadataCacheOnDemand;
        let decoder = factory.CreateDecoderFromStream(&stream, std::ptr::null(), how)?;
        let frame = decoder.GetFrame(0)?;
        let plain = factory.CreateFormatConverter()?;
        let (dither, palette) = (WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom);
        plain.Initialize(&frame, format, dither, None, 0.0, palette)?;
        let mut size = [0; 2];
        plain.GetSize(&mut size[0], &mut size[1])?;
        let row = size[0] * pixel;
        let mut pixels = vec![0; (row * size[1]) as usize];
        plain.CopyPixels(std::ptr::null(), row, &mut pixels)?;
        Ok(Picture { size, pixels })
    }
}
