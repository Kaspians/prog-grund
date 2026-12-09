fn main() -> eframe::Result<()> {
    println!("Hello, world!");

    // === lab 01 ===
    // edaa8x_labs::lab01::run();
    // edaa8x_labs::shared::turtle::TurtleApp::run(Config::default())?;

    // === lab 02 ===
    edaa8x_labs::lab02::run_turtle()?;

    Ok(())
}
