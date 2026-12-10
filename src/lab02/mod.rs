use std::process::exit;

use crate::shared::{
    turtle::{Config, Turtle, TurtleApp},
    vector::Vec2,
};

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
    let cfg = Config {
        step_delay: 100,
        ..Config::default()
    };
    let mut turtle_app = TurtleApp::new(&cfg);
    let turt_a = turtle_app.new_turtle(&Config {
        position: Vec2(100.0, 100.0),
        ..cfg
    });
    turtle_app.push(
        |turt: &mut Turtle, count: &mut usize| {
            turt.forward(2.0 + *count as f32);
            for _ in 0..10 {
                turt.pen_down = true;
                turt.forward(2.0 as f32);
                turt.pen_down = false;
                turt.forward(2.0 as f32);
                turt.right(3.0 + *count as f32);
            }
            *count += 1;
            if *count > 1_000_usize { false } else { true }
        },
        &turt_a,
    );
    TurtleApp::run(turtle_app)?;
    Ok(())
}
