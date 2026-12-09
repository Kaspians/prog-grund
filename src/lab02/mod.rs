use crate::shared::turtle::{Config, Turtle, TurtleApp};

impl Turtle {
    /// More "synchronous" looping
    ///
    /// NOTE: This is probably most like how python's turtle was like.
    pub fn turtle_step(&mut self, count: u64) {
        self.pen_down = true;
        // turt.left(30.0 as f32);
        self.forward(40.0 + count as f32);
        self.right(30.0 + count as f32);
        println!("Hello {count}")
    }
}

pub fn run_turtle() -> eframe::Result<()> {
    TurtleApp::run(Config::default())?;
    Ok(())
}
