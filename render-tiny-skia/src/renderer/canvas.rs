use tiny_skia::PixmapMut;
use render::render::canvas::Canvas;

pub struct TinySkiaCanvas {
    data: Vec<u8>,
    width: u32,
    height: u32,
    // pixmap_mut: PixmapMut<'a>,
}

impl <'a>Canvas for TinySkiaCanvas{
    fn new(width: u32, height: u32) -> Self{
        let mut data = vec![0u8; (width * height * 4) as usize];
        let data_u8 = data.as_mut_slice();
        let pixmap_mut = PixmapMut::from_bytes(data_u8,width,height);

        Self{
            data,
            width,
            height,
            // pixmap_mut: pixmap_mut.unwrap()
        }
    }
}