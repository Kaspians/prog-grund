//! Need to rewrite $ 4301 $ LoC python 💀
//! # TODO: Need to implement
//! - [ ] `turtle.Turtle()`
//!     1. `tt.left(angle: f64)`
//!     1. `tt.right(angle: f64)`
//!     1. `tt.forward(distance: f64)`
//!     1. `tt.mainloop()`
//! - [ ] `turtle.Screen()`
//!     1. ? `ts.bgcolor(color: &str)`
//!     1. `ts.delay(color: &str)`
//!     1. ? `ts.shape(name: enum)`
//!     1. ? `ts.pencolor(color: &str)`
//!     1. `ts.goto(x: f64, y: f64)`
//! - [ ] `window_height()`
//! - [ ] `window_width()`

use std::{process::exit, time::Duration};

use crate::shared::vector::Vec2;

pub trait Vec2Bridge {
    fn as_egui_vec2(self) -> egui::Vec2;
    fn as_egui_pos2(self) -> egui::Pos2;
}
impl Vec2Bridge for Vec2 {
    fn as_egui_vec2(self) -> egui::Vec2 {
        egui::Vec2 {
            x: self.0,
            y: self.1,
        }
    }
    fn as_egui_pos2(self) -> egui::Pos2 {
        egui::Pos2 {
            x: self.0,
            y: self.1,
        }
    }
}

pub enum Shape {
    Arrow,
    Blank,
    Circle,
    Classic,
    Square,
    Triangle,
    Turtle,
}
impl Default for Shape {
    fn default() -> Self {
        Shape::Classic
    }
}

/// `(r:u8, g:u8, b:u8)`
type Rgb = (u8, u8, u8);
type Pixels = f32;
type Degrees = f32;

pub struct Config {
    pub app_name: String,
    pub drawing: bool,
    pub fillcolor: Rgb,
    /// Act as a **unit-circle**
    pub orient: Vec2,
    pub pen_down: bool,
    pub pencolor: Rgb,
    pub position: Vec2,
    pub rotation: Degrees,
    pub screen_size: Vec2,
    pub shape: Shape,
    pub size: f32,
    pub shown: bool,
    /// Time between steps, in millis
    pub step_delay: u64,
}
impl Default for Config {
    fn default() -> Self {
        Config {
            app_name: "Rusty Turtles, btw".to_string(),
            screen_size: Vec2(1200.0, 1600.0),
            drawing: true,
            fillcolor: (0xff, 0x72, 0x00),
            orient: Vec2(1.0, 0.0),
            pen_down: false,
            pencolor: (0xff, 0xff, 0xff),
            position: Vec2(100.0, 100.0),
            rotation: 0.0,
            shape: Shape::default(),
            size: 10.0,
            shown: true,
            step_delay: 164,
        }
    }
}

/// ~RawTurtle TPen and TNavigator~ Stuff auto-creating canvas.
/// Will automatically create a ~TurtleScreen TPen and TNavigator~ itself.
///
/// Was the Daddy of _RawTurtle_, but took their kids, then it
/// was the Daddy of _TPen_ and _TNavigator_,
/// then **IT CONSUMED THEM**
pub struct Turtle {
    pub drawing: bool,
    pub fillcolor: Rgb,
    pub orient: Vec2,
    pub pen_down: bool,
    pub pencolor: Rgb,
    pub position: Vec2,
    pub rotation: Degrees,
    pub segments: Vec<[egui::Pos2; 2]>,
    pub shape: Shape,
    pub size: Pixels,
    pub shown: bool,
}
impl Turtle {
    pub fn new(cfg: Config) -> Self {
        Self {
            drawing: cfg.drawing,
            fillcolor: cfg.fillcolor,
            orient: cfg.orient,
            pen_down: cfg.pen_down,
            pencolor: cfg.pencolor,
            position: cfg.position,
            rotation: cfg.rotation,
            segments: Vec::new(),
            shape: cfg.shape,
            size: cfg.size,
            shown: cfg.shown,
        }
    }
    /// By using `self.orient` as a **unit-circle**, move in that direction times `distance`.
    /// This uses `Mul` and `Add` _implementations_ for `crate::shared::vector::Vec2`
    pub fn forward(&mut self, distance: Pixels) {
        let old_pos = self.position;
        self.position += self.orient * distance;
        if self.pen_down {
            let points = [old_pos.as_egui_pos2(), self.position.as_egui_pos2()];
            // ui.painter().line_segment(
            //     points,
            //     egui::Stroke { width: 32.0, color: egui::Color32::WHITE },
            // );
            self.segments.push(points);
        }
    }
    /// Turn `self.orient` **counter-clockwise** by a number of degrees.
    ///
    /// This does the reverse of what it would in a regular math field,
    /// as _egui_ y-axis is reversed.
    pub fn left(&mut self, angle: Degrees) {
        self.orient.rotate(-angle);
    }
    /// Turn `self.orient` **clockwise** by a number of degrees.
    ///
    /// This does the reverse of what it would in a regular math field,
    /// as _egui_ y-axis is reversed.
    pub fn right(&mut self, angle: Degrees) {
        self.orient.rotate(angle);
    }

    pub fn set_pencolor(&mut self, color: Rgb) {
        self.pencolor = color;
    }
    pub fn set_fillcolor(&mut self, color: Rgb) {
        self.fillcolor = color;
    }
    pub fn pen_down(&mut self, pen_down: bool) {
        self.pen_down = pen_down;
    }
}

pub struct TurtleApp {
    pub count: u64,
    pub running: bool,
    pub size: Vec2,
    pub step_time: u64,
    pub turtles: Vec<Turtle>,
}
impl eframe::App for TurtleApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.set_max_size(self.size.as_egui_vec2());

        egui::CentralPanel::default().show(ui, |ui| {
            for turt in &self.turtles {
                ui.painter().arrow(
                    turt.position.as_egui_pos2(),
                    (turt.orient * 30.0).as_egui_vec2(),
                    //egui::Color32::from_rgb(turt.fillcolor.0, turt.fillcolor.1, turt.fillcolor.2),
                    egui::Stroke::new(
                        10.0,
                        egui::Color32::from_rgb(
                            turt.fillcolor.0,
                            turt.fillcolor.1,
                            turt.fillcolor.2,
                        ),
                    ),
                );
                for seg in &turt.segments {
                    ui.painter().line_segment(
                        *seg,
                        egui::Stroke {
                            width: 8.0,
                            color: egui::Color32::from_rgb(
                                turt.pencolor.0,
                                turt.pencolor.1,
                                turt.pencolor.2,
                            ),
                        },
                    );
                }
            }

            if self.running {
                for turt in &mut self.turtles {
                    // self.turtle_step(turt);
                    turt.turtle_step(self.count);
                }
                self.count += 1;
                ui.ctx()
                    .request_repaint_after(Duration::from_millis(self.step_time));
            }
            if self.count > 100 {
                self.running = false;
                exit(0)
            }
        });
    }
}
impl TurtleApp {
    fn new(cfg: Config, _cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            count: 0,
            running: true,
            size: cfg.screen_size,
            step_time: cfg.step_delay,
            turtles: vec![Turtle::new(Config {
                position: Vec2(100.0, 100.0),
                ..Config::default()
            })],
        }
    }

    pub fn run(cfg: Config) -> eframe::Result {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([700.0, 600.0]),
            ..Default::default()
        };

        eframe::run_native(
            &cfg.app_name,
            options,
            Box::new(|cc| Ok(Box::new(TurtleApp::new(Config::default(), cc)))),
        )
    }
}
