use eframe::egui;
use egui::Pos2;

#[derive(PartialEq)]
enum Enum {
    First,
    Second,
    Third,
}
impl Default for Enum {
    fn default() -> Self {
        Enum::First
    }
}

#[derive(Default)]
struct MyApp {
    // my_string: String,
    // my_boolean: bool,
    // my_f32: f32,
    // my_enum: Enum,
    // my_image: Option<egui::TextureHandle>,
    ball_pos: egui::Pos2,
    segments: Vec<[Pos2; 2]>,
    pen_down: bool,
}

impl MyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            pen_down: false,
            ..Default::default()
        };

        // // Load an image (e.g. "assets/texture.png")
        // if let Some((image, _)) = egui_extras::image_from_file("assets/texture.png").ok() {
        //     app.my_image = Some(cc.egui_ctx.load_texture(
        //         "my_image",
        //         image,
        //         egui::TextureOptions::default(),
        //     ));
        // }

        app
    }
    // fn quick_start(&mut self, ui: &mut egui::Ui) {
    //     ui.label("This is a label");
    //     ui.hyperlink("https://github.com/emilk/egui");
    //     ui.text_edit_singleline(&mut self.my_string);
    //     if ui.button("Click me").clicked() {
    //         // do something
    //     }
    //     ui.add(egui::Slider::new(&mut self.my_f32, 0.0..=100.0));
    //     ui.add(egui::DragValue::new(&mut self.my_f32));
    //
    //     ui.checkbox(&mut self.my_boolean, "Checkbox");
    //
    //     ui.horizontal(|ui| {
    //         ui.radio_value(&mut self.my_enum, Enum::First, "First");
    //         ui.radio_value(&mut self.my_enum, Enum::Second, "Second");
    //         ui.radio_value(&mut self.my_enum, Enum::Third, "Third");
    //     });
    //
    //     ui.separator();
    //
    //     if let Some(texture_id) = &self.my_image {
    //         ui.image((texture_id.id(), egui::Vec2::new(640.0, 480.0)));
    //     }
    //     ui.collapsing("Click to see what is hidden!", |ui| {
    //         ui.label("Not much, as it turns out");
    //     });
    // }

    fn draw_segment(&mut self, seg: [Pos2; 2]) {
        if self.pen_down {
            self.segments.push(seg);
        }
    }
}

impl eframe::App for MyApp {
    /// NOTE: This is THE stuff!!!
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.set_max_size(egui::Vec2 { x: 800.0, y: 600.0 });
        egui::CentralPanel::default().show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter().circle(
                self.ball_pos,
                10.0,
                egui::Color32::RED,
                egui::Stroke::new(2.0, egui::Color32::WHITE),
            );
            if ui.button("Down").clicked() {
                let old_pos = self.ball_pos;
                self.ball_pos.y += 50.0;
                self.draw_segment([old_pos, self.ball_pos]);
            }
            if ui.button("Right").clicked() {
                let old_pos = self.ball_pos;
                self.ball_pos.x += 50.0;
                self.draw_segment([old_pos, self.ball_pos]);
            }
            if ui.button("Pen Up").clicked() {
                self.pen_down = false;
            }
            if ui.button("Pen Down").clicked() {
                self.pen_down = true;
            }
            for &seg in &self.segments {
                ui.painter().line_segment(
                    seg,
                    egui::Stroke {
                        width: 32.0,
                        color: egui::Color32::WHITE,
                    },
                );
            }
        });
    }
}

pub fn run() -> eframe::Result {
    // env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([700.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "My egui App",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    )
}
