use std::thread::scope;
use eframe::{
    egui::{
        self, Color32, ColorImage, Image, Rect, Response, TextureHandle, TextureOptions, Ui, Vec2, load::SizedTexture,
    }
};
use tracing::info;
use crate::FractalType::Mandelbrot;
const MAX_ITERATIONS: usize = 512;
const ZOOM:f32  = 8.;
const SCREEN_INITIAL_WIDTH: f32 = 800.;
const SCREEN_INITIAL_HEIGHT: f32 = 600.;
const NUM_THREADS: usize = 16;

fn main() -> eframe::Result<()> {
    #[cfg(debug_assertions)]
    {
        use tracing_subscriber::{
            util::SubscriberInitExt,
            filter::EnvFilter,
            layer::SubscriberExt
        };

        tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| env!("CARGO_CRATE_NAME").into()))
        .with(tracing_subscriber::fmt::layer().pretty())
        .init();
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(Vec2::new(SCREEN_INITIAL_WIDTH, SCREEN_INITIAL_HEIGHT))
            // .with_fullscreen(true)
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
    Julia
}

// ---

impl FractalType {
    fn get_initial(&self) -> ((f64, f64), (f64, f64)) {
        // -0.418977, -0.418817 y: 0.602202, 0.602293
        match self {
            // Self::Mandelbrot =>  ((-0.418908, -0.418889) , (0.602211, 0.602222)),
            // Self::Mandelbrot => ((-0.418977, -0.418817) , (0.602202, 0.602293)),
            // Self::Mandelbrot => ((0.418921, -0.418901) , (0.602236, 0.602248)),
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
                // -0.4, 0.6,
                // -0.70176 , - 0.3842,
                // 0.355534 , -0.337292,
                // -0.835, -0.2321,
                // -0.7269 ,0.1889,
                -0.8, 0.156,

                x, y)

        };

        while zx * zx + zy * zy <= 4.0  && iter < MAX_ITERATIONS {
            let next_zx = zx * zx - zy * zy + cx;
            zy = 2.0 * zx * zy + cy;
            zx = next_zx;
            iter += 1;
        }
        // attempt to smooth
        let l = zx * zx + zy * zy;
        iter as f32  + 1. - l.log2().log2() as f32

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
    frame_offset: Vec2,
}

impl FractalApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        tracing::info!("Start!!!");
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
        let timer = std::time::Instant::now();
        let width = self.view_size.x as usize ;
        let height = NUM_THREADS * (self.view_size.y as usize / NUM_THREADS);

        let height_step = height / NUM_THREADS;
        let val_x = self.range_x.1 - self.range_x.0;
        let val_y = self.range_y.1 - self.range_y.0;
        self.step = if width > height {val_y / height as f64} else  {val_x / width as f64};

        let mut buffer = Vec::new();
        buffer.resize(width * height,  Color32::GREEN);
        let range_x = self.range_x;
        let range_y = self.range_y;
        let step = self.step;
        scope(| s | {
            let mut handles = Vec::new();
            for (idx, chunk) in buffer.chunks_mut(width * height_step).enumerate() {
                let fract_type = self.fractal_type.clone();
                let handle = s.spawn(move || {
                    let y_add = idx * height_step;
                    for y in 0 .. height_step {
                        for x in 0 .. width as usize {
                            chunk[y * width +  x] =
                                Self::get_color(
                                    fract_type.
                                    escape_time(
                                        range_x.0 + x as f64 * step,
                                        range_y.0 + (y + y_add) as f64 * step
                                    )
                                )
                            ;
                        }
                    }
                });
                handles.push(handle);
            }
            for handle  in  handles {
                handle.join().unwrap();
            }
        });

        info!("{}", timer.elapsed().as_millis());

        let image = ColorImage::new([width , height], buffer.clone());
        if let Some(texture) = &mut self.texture {
            texture.set(image, TextureOptions::default());
        } else {
            self.texture = Some(ui.load_texture("pixel-canvas", image, TextureOptions::default()));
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
        self.step *= ZOOM as f64;

        self.range_x = (
            data_pos.0 - (self.step * self.view_size.x as f64 / 2.),
            data_pos.0 + (self.step * self.view_size.x as f64 / 2.)
        );
        self.range_y = (
            data_pos.1 - (self.step * self.view_size.y as f64 / 2.),
            data_pos.1 + (self.step* self.view_size.y as f64 / 2.)
        );
    }

    // ---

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
        let frame_size = self.view_size / ZOOM;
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

            if self.view_size != ui.available_size() {
                self.view_size = ui.available_size();
                self.calculate_fractal(ui);
            }
            self.canvas(ui);
            self.frame(ui);
        });
    }
}
