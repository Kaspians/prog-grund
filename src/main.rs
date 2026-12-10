fn main() {
    println!("Hello, world!");

    // === lab 01 ===
    // edaa8x_labs::lab01::run();

    // === lab 02 ===
    // edaa8x_labs::lab02::run_turtle().unwrap();

    // === lab 03 ===
    // 😢

    // === lab 04 ===
    let dict =
        edaa8x_labs::lab04::file_reader::read_from_file("src/lab04/temperatur_data.csv", 0, 0);
    println!("dict: {dict:?}");
}
