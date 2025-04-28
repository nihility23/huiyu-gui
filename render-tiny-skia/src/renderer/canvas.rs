use render::render::canvas::CanvasImpl;
use tiny_skia::Pixmap;

pub struct TinySkiaCanvas {
    pixmap: Pixmap,
}

impl TinySkiaCanvas {
    pub fn new(width: u32, height: u32) -> TinySkiaCanvas {
        let pixmap = Pixmap::new(width, height).unwrap();
        Self{
            pixmap,
        }
    }
}

impl CanvasImpl for TinySkiaCanvas{
    // fn new(width: u32, height: u32) -> Self{
    //     let pixmap = Pixmap::new(width, height).unwrap();
    //     Self{
    //         pixmap,
    //     }
    //
    // }

    // fn resize(&mut self, width: u32, height: u32) {
    //     self.pixmap = Pixmap::new(width, height).unwrap();
    // }
    //
    // fn rotate(&mut self, angle: u32) {
    //     todo!()
    // }
    //
    // fn translate(&mut self, x: u32, y: u32) {
    //     todo!()
    // }
    //
    // fn scale(&mut self, factor_x: f32, factor_y: f32) {
    //     todo!()
    // }
    //
    // fn draw_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
    //     let mut pixmap_mut = self.pixmap.as_mut();
    //     let path = PathBuilder::from_rect(Rect::from_xywh(x as f32,y as f32,w as f32,h as f32).unwrap());
    //     draw_fill_path(&mut pixmap_mut,&path,&FillAttr::new().color_style(ColorStyle::Color(Color::rgb(0,0,0))));
    // }

    fn render(&mut self) {
        todo!()
    }
}
