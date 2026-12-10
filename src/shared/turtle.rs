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

#[derive(Clone, Copy, Debug)]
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

#[derive(Clone, Debug)]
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
#[derive(Debug)]
pub struct Turtle {
    pub cfg: Config,
    pub position: Vec2,
    pub pen_down: bool,
    pub orient: Vec2,
    pub pencolor: Rgb,
    pub fillcolor: Rgb,
    pub segments: Vec<[egui::Pos2; 2]>,
}
impl Turtle {
    pub fn new(cfg: &Config) -> Self {
        Self {
            cfg: cfg.clone(),
            position: cfg.position,
            pen_down: cfg.pen_down,
            orient: cfg.orient,
            pencolor: cfg.pencolor,
            fillcolor: cfg.fillcolor,
            segments: Vec::new(),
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
    pub cfg: Config,
    pub closures: Vec<(Box<dyn Fn(&mut Turtle, &mut usize) -> bool>, usize)>,
    pub count: usize,
    pub running: bool,
    pub turtles: Vec<Turtle>,
}
impl eframe::App for TurtleApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.set_max_size(self.cfg.screen_size.as_egui_vec2());

        egui::CentralPanel::default().show(ui, |ui| {
            self.run_mainloop(ui);
        });
    }
}
impl TurtleApp {
    // fn new(cfg: Config, _cc: &eframe::CreationContext<'_>) -> Self {
    pub fn new(cfg: &Config) -> Self {
        Self {
            cfg: cfg.clone(),
            closures: Vec::new(),
            count: 0,
            running: true,
            turtles: Vec::new(),
        }
    }

    /// Will return the index of the new `Turtle` of `self.turtles`
    pub fn new_turtle(&mut self, cfg: &Config) -> usize {
        let turt = Turtle::new(cfg);
        let len = self.turtles.len();
        self.turtles.push(turt);
        len
    }

    pub fn push<F>(&mut self, closure: F, turtle_index: &usize)
    where
        F: for<'a> Fn(&'a mut Turtle, &mut usize) -> bool + 'static,
    {
        self.closures
            .push((Box::new(closure), turtle_index.clone()))
    }

    fn run_mainloop(&mut self, ui: &mut egui::Ui) {
        self.redraw_turtles(ui);

        if self.running {
            // for turt in &mut self.turtles {
            //     // self.turtle_step(turt);
            //     turt.turtle_step(self.count);
            // }
            for (f, turtles_index) in &mut self.closures {
                if !f(&mut self.turtles[turtles_index.clone()], &mut self.count) {
                    self.running = false;
                }
            }
            // println!("count:{}", self.count);
            ui.ctx()
                .request_repaint_after(Duration::from_millis(self.cfg.step_delay));
        }
        if !self.running {
            std::process::exit(0)
        }
    }

    fn redraw_turtles(&self, ui: &mut egui::Ui) {
        for turt in &self.turtles {
            ui.painter().arrow(
                turt.position.as_egui_pos2(),
                (turt.orient * 30.0).as_egui_vec2(),
                //egui::Color32::from_rgb(turt.fillcolor.0, turt.fillcolor.1, turt.fillcolor.2),
                egui::Stroke::new(
                    10.0,
                    egui::Color32::from_rgb(turt.fillcolor.0, turt.fillcolor.1, turt.fillcolor.2),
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
    }

    pub fn run(turtle_app: TurtleApp) -> eframe::Result {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([700.0, 600.0]),
            ..Default::default()
        };

        eframe::run_native(
            &turtle_app.cfg.app_name.clone(),
            options,
            // Box::new(|cc| Ok(Box::new(TurtleApp::new(Config::default(), cc)))),
            Box::new(|_cc| Ok(Box::new(turtle_app))),
        )
    }
}
