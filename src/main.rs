use eframe::{egui::{
    self, Color32, ColorImage, Image, Rect, Response, TextureHandle, TextureOptions, Ui, Vec2, ecolor::Hsva, load::SizedTexture, vec2,
}, emath::Numeric};
use tracing_appender::non_blocking;
use tracing_subscriber::fmt;
use tracing::info;
use std::{fs::File};

use crate::FractalType::Mandelbrot;


const MAX_ITERATIONS: usize = 256;
const DIVIDER:f32  = 8.;

fn main() -> eframe::Result<()> {

    let file = File::create("app.log").expect("");
    let (non_blocking, _guard) = non_blocking(file);
    fmt()
        .with_writer(non_blocking)
        .with_ansi(false)
        .init();
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(Vec2::new(800., 600.))
        ,
        ..Default::default()
    };

    eframe::run_native(
        "Fractals",
        native_options,
        Box::new(|cc| Ok(Box::new(FractalApp::new(cc)))),
    )
}
#[derive(Default, PartialEq, Clone)]
enum FractalType {
    #[default]
    Mandelbrot,
    Julia,
    Serpinsky
}

impl FractalType {

    fn get_initial(&self) -> ((f64, f64), (f64, f64)){
        match self {
            Self::Mandelbrot => ((-2., 2.), (-1.5, 1.5 )),
            _ => ((-2., 2.), (-1.5, 1.5 ))
        }
    }

    // --

    fn escape_time(&self, x: f64, y: f64) -> f32 {
        let mut iter = 0;
        let (cx, cy, mut zx, mut zy) = match self {
            Mandelbrot => (x, y, 0.,0.),
            _ =>
            (
                // -0.8, 0.156,
                // -0.7, 0.27015,
                -0.4, 0.6,
                x, y
            )
        };

        while zx * zx + zy * zy <= 4.0  && iter < MAX_ITERATIONS {
            let next_zx = zx * zx - zy * zy + cx;
            zy = 2.0 * zx * zy + cy;
            zx = next_zx;
            iter += 1;
        }
        let v = vec2(zx as f32, zy as f32);
        iter as f32  + 1. - v.length().log2().log2() as f32
    }


    fn ship(&self, x: f64, y: f64) -> f32 {
        let (mut zx, mut zy) = (0.to_f64(), 0.to_f64());
        let mut iter = 0;

        while (zx * zx + zy * zy <= 4.0) && (iter < MAX_ITERATIONS) {
            let ax = zx.abs();
            let ay = zy.abs();
            let x_new = ax * ax - ay * ay + x;
            let y_new = 2.0 * ax * ay + y;
            zx = x_new;
            zy = y_new;
            iter += 1
        }

        let v = vec2(zx as f32, zy as f32);
        iter as f32  + 1. - v.length().log2().log2() as f32
    }

}


#[derive(Default)]
struct FractalApp {
    fractal_type: FractalType,
    texture: Option<TextureHandle>,
    view_size: Vec2,
    range_x: (f64, f64),
    range_y: (f64, f64),
    step: f64,
    frame_offset: Vec2
}

impl FractalApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let initial = FractalType::Mandelbrot.get_initial();
        Self {
            fractal_type: FractalType::Mandelbrot,
            texture: None,
            view_size: Vec2::ZERO,
            range_x: initial.0,
            range_y: initial.1,
            frame_offset: Vec2::new(0., 0.),
            step: 0.,
        }
    }

    // ---

    fn get_color(iter: f32) -> Color32 {
        if iter >= MAX_ITERATIONS as f32 {
            return Color32::BLACK;
        }
        let t = iter  * 0.05;
        let r = (0.5 + 0.5 * (t + 0.0).cos()) * 255.0;
        let g = (0.5 + 0.5 * (t + 2.094).cos()) * 255.0;
        let b = (0.5 + 0.5 * (t + 4.188).cos()) * 255.0;
        Color32::from_rgb(r as u8, g as u8 , b as u8)
    }

    // ---

    fn calculate_fractal(&mut self, ui: &mut Ui) {
            let width = self.view_size.x as usize;
            let height = self.view_size.y as usize;        // let mut zx = cx;
            let val_x = self.range_x.1 - self.range_x.0;
            let val_y = self.range_y.1 - self.range_y.0;
            self.step = if width > height {val_y / height as f64} else  {val_x / width as f64};
            let mut buffer = Vec::with_capacity(width * height);

            for y in 0 .. height as usize {
                for x in 0 .. width as usize {
                    buffer.push(
                        // Color32::RED
                        Self::get_color(
                            self.fractal_type.
                            escape_time(
                                self.range_x.0 + x as f64 * self.step,
                                self.range_y.0 + y as f64 * self.step
                            )
                        )
                    );
                }
            }

            let image = ColorImage::new([width , height], buffer.clone());

            if let Some(texture) = &mut self.texture {
                texture.set(image, TextureOptions::default());
            } else {
                self.texture = Some(ui.load_texture(
                    "pixel-canvas",
                    image,
                    TextureOptions::default(),
                ));
            }
    }

    // ---

    fn top_panel(&mut self, ui: &mut Ui) -> Response {

        ui.style_mut().text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::new(16.0, egui::FontFamily::Proportional),
        );

        ui.horizontal(|ui| {
            let prev = self.fractal_type.clone();
            ui.selectable_value(&mut self.fractal_type, FractalType::Mandelbrot, "Mandelbrot");
            ui.selectable_value(&mut self.fractal_type, FractalType::Julia, "Julia");
            ui.selectable_value(&mut self.fractal_type, FractalType::Serpinsky, "Serpinsky");
            // ui.label(&format!("x: {:.6}, {:.6}  y: {:.6} , {:.6} ", self.range_x.0, self.range_x.1, self.range_y.0, self.range_y.1));
            ui.label(&format!("x: {:.6}, {:.6}", self.range_x.0, self.range_x.1));
            ui.label(&format!("y: {:.6}, {:.6}", self.range_y.0, self.range_y.1));
            if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                let x = self.range_x.0 + pos.x as f64 * self.step;
                let y = self.range_y.0 + pos.y as f64 * self.step;
                ui.label(&format!("{:.6} {:.6}", x, y));
            }
            if prev != self.fractal_type {
                let initial = self.fractal_type.get_initial();
                self.range_x = initial.0;
                self.range_y = initial.1;
                self.calculate_fractal(ui);
            }
        }).response
    }

    // ---

    fn central_panel(&mut self, ui: &mut Ui) -> Response {
        self.canvas(ui)
    }

    // ---

    fn canvas (&mut self, ui: &mut Ui) -> Response {
        if let Some(texture) = &mut self.texture {
            let sized_texture = SizedTexture::new(
                texture.id(),
                self.view_size
            );
            ui.add(Image::new(sized_texture))
        } else {
            ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover())
        }
    }

    // ---

    fn range_out( &mut self, pos: Vec2) {
        let data_pos = (
            pos.x as f64  * self.step + self.range_x.0,
            pos.y as f64  * self.step + self.range_y.0,
        );
        self.step *= DIVIDER as f64;

        self.range_x = (
            data_pos.0 - (self.step * self.view_size.x as f64 / 2.),
            data_pos.0 + (self.step * self.view_size.x as f64 / 2.)
        );
        self.range_y = (
            data_pos.1 - (self.step * self.view_size.y as f64 / 2.),
            data_pos.1 + (self.step* self.view_size.y as f64 / 2.)
        );
    }

    // ---info!("step  clac {}", self.step);

    fn range_in( &mut self, rect: Rect) {
        self.range_x = (
            self.range_x.0 + rect.min.x as f64 * self.step,
            self.range_x.0 + rect.max.x as f64 * self.step,
        );
        self.range_y = (
            self.range_y.0 + rect.min.y as f64 * self.step,
            self.range_y.0 + rect.max.y as f64 * self.step,
        );
    }


    fn frame (&mut self, ui: &mut Ui) -> Response {
        let rect = ui.min_rect();
        let frame_size = self.view_size / DIVIDER;
        let frame_min = rect.min + self.frame_offset;
        let mut frame_rect = Rect::from_min_size(frame_min, frame_size);
        let frame_id = ui.make_persistent_id("moving_frame");
        let frame_response = ui.interact(frame_rect, frame_id, egui::Sense::drag());
        if frame_response.dragged() {
            self.frame_offset += frame_response.drag_delta();
            let max_offset = self.view_size  - frame_size;
            self.frame_offset = self.frame_offset.clamp(egui::Vec2::ZERO, max_offset.max(egui::Vec2::ZERO));
            frame_rect = egui::Rect::from_min_size(rect.min + self.frame_offset, frame_size);
        }
        if frame_response.drag_stopped() {
            self.range_in(frame_response.rect);
            self.calculate_fractal(ui);
        }
        ui.painter().rect_stroke(
            frame_rect,
            0.0,
            egui::Stroke::new(2.0, egui::Color32::DARK_RED),
            egui::StrokeKind::Inside,
        );
        frame_response
    }
}

// ===

impl eframe::App for FractalApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::Panel::bottom("bottom_panel").show(ui, |ui| {
            self.top_panel(ui)
        });
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let mut flag = false;
            ui.input(|i| {
               if i.pointer.secondary_clicked() {
                   if let Some(pos) = i.pointer.interact_pos() {
                       self.range_out(pos - ui.min_rect().min);
                       flag = true;
                   }
               }
            });

            if flag {
                self.calculate_fractal(ui);
            }

            self.view_size = ui.available_size();
            if self.texture.is_none() {
                self.calculate_fractal(ui);
            }
            self.central_panel(ui);
            self.frame(ui);
        });
    }
}
