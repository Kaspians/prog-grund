use std::io::{self, Write};

use crate::lab04::{
    file_reader,
    weather_functions::{calculate_avg_temp, when_is_spring},
};

const CSV_PATH: &str = "src/lab04/temperatur_data.csv";

fn get_input(prompt: &str) -> io::Result<u8> {
    print!("{prompt}\n> ",);
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().parse::<u8>().unwrap())
}

pub fn run() -> io::Result<()> {
    let inp = get_input(&format!(
        "Vad vill du göra? Tryck\n\t{}\n\t{}\n\t{}",
        "1 för medeltemperatur", "2 för vårens ankomst", "3 för min och max"
    ))
    .unwrap();
    match inp {
        1 => {
            let month =
                get_input("Vilken månad vill du beräkna medeltemperatur för? Ange månadsnummer:")
                    .unwrap();
            let temp_list = file_reader::read_from_file(CSV_PATH, month, 0);
            println!(
                "Medeltemperatur var: {} grader under månaden",
                calculate_avg_temp(&temp_list)
            );
        }
        2 => {
            println!("Letar efter våren...");
            let temp_list = file_reader::read_from_file(CSV_PATH, 0, 0);
            println!("Vår kom dag: {}", when_is_spring(&temp_list));
        }
        3 => {
            let month =
                get_input("Vilken månad vill du ha min/max för? Ange månadsnummer:").unwrap();
            let temp_list = file_reader::read_from_file(CSV_PATH, month, 0);
            println!(
                "Max: {}",
                temp_list.iter().copied().max_by(f32::total_cmp).unwrap()
            );
            println!(
                "Min: {}",
                temp_list.iter().copied().min_by(f32::total_cmp).unwrap()
            );
        }
        _ => println!("Did you read the instructions?"),
    }

    Ok(())
}
