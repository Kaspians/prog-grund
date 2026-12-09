use crate::shared::turtle::TurtleApp;

pub mod gui;
pub mod my_random;
pub mod turtle;
pub mod vector;

impl TurtleApp {
    pub fn run_ui(&mut self, _ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // if ui.button("Forward").clicked() {
        //     for (i, turt) in &mut self.turtles.iter_mut().enumerate() {
        //         turt.forward(40.0 + i as f32);
        //     }
        // }
        // if ui.button("Turn Left").clicked() {
        //     for (i, turt) in &mut self.turtles.iter_mut().enumerate() {
        //         turt.left(30.0 + i as f32);
        //     }
        // }
        // if ui.button("Turn Right").clicked() {
        //     for (i, turt) in &mut self.turtles.iter_mut().enumerate() {
        //         turt.right(30.0 + i as f32);
        //     }
        // }
        // if ui.button("Pen Up").clicked() {
        //     for turt in &mut self.turtles {
        //         turt.pen_down = false;
        //     }
        // }
        // if ui.button("Pen Down").clicked() {
        //     for turt in &mut self.turtles {
        //         turt.pen_down = true;
        //     }
        // }
        // if ui.button("new turtle").clicked() {
        //     let t: Turtle = Turtle::new(Config {
        //         position: Vec2(100.0, 100.0),
        //         ..Default::default()
        //     });
        //     self.turtles.push(t);
        // }
    }
}
