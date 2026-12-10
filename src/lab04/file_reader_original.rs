//! Works how original `./file_reader.py` did
//!
//! > **WARN Slow**

use std::{collections::HashMap, fs::read_to_string};

type Hm = HashMap<String, String>;

/// Why the fuck would you create a dict/hashmap on each line?
pub fn read_csv(file_content: &str, header_line: bool, delimiter: char) -> Result<Vec<Hm>, String> {
    let mut dicts: Vec<HashMap<String, String>> = Vec::new();
    // let delimiters = &[',', ';', '|'][..];
    let mut lines = file_content.lines();
    let first_line = match lines.next() {
        None => return Err("Empty csv file".to_string()),
        Some(l) => l,
    };
    let keys: Vec<String> = if header_line {
        let header_keys: Vec<_> = first_line.split(delimiter).map(str::to_string).collect();
        if header_keys[0].as_str() == first_line {
            return Err("Csv file had no/bad delimiter".to_string());
        }
        header_keys
    } else {
        let mut i_keys: Vec<String> = Vec::new();
        let mut hm: Hm = HashMap::new();
        for (k, v) in first_line.split(delimiter).enumerate() {
            i_keys.push(v.to_string());
            hm.insert(k.to_string(), v.to_string());
        }
        dicts.push(hm);
        i_keys
    };
    for line in lines {
        let mut hm: Hm = HashMap::new();
        for (i, v) in line.split(delimiter).enumerate() {
            hm.insert(keys[i].to_string(), v.to_string());
        }
        dicts.push(hm);
    }
    Ok(dicts)
}

pub struct Date {
    pub year: u8,
    pub month: u8,
    pub day: u8,
}
impl Date {
    pub fn date_from_iso(s: &str) -> Self {
        let mut date_iter = s.split('-');
        let year: u8 = date_iter.next().unwrap().parse().unwrap();
        let month: u8 = date_iter.next().unwrap().parse().unwrap();
        let day: u8 = date_iter.next().unwrap().parse().unwrap();
        Self { year, month, day }
    }
}

/// ```python
/// def read_from_file(filename: str, month: int = 0, day: int = 0) -> list[float]:
///     """
///     read temperature data from the file filename,
///     read temperatures only for the month given as argument for month or alla months if month is 0
///     (if no month given all months are included by default)
///     """
///     result_list = []
///     # open the file and process it
///     with open(filename, "r", newline="") as csv_file:
///         ok = 0
///         # csv module will handle the comma-seperated values
///         for line in csv.DictReader(csv_file):
///             # print( line)  # NOTE:  uncomment if you want to know how the line appears after interpreted by the csv module
///             if day > 0:
///                 # print("hej")
///                 day -= 1
///             else:
///                 # find out if the current line matches the wanted month
///                 if (
///                     month == 0
///                     or datetime.date.fromisoformat(line.get("date") or "").month
///                     == month
///                 ):
///                     result_list.append(float(line.get("temp") or ""))
///     return result_list
/// ```
pub fn read_from_file(filename: &str, month: u8, day: u8) -> Vec<f32> {
    let mut result_list = Vec::new();
    let file_content = read_to_string(filename).unwrap();
    let mut _ok = 0;
    let mut day = day;
    for line in read_csv(&file_content, true, ',').unwrap() {
        // println!("{line:?}");

        if day > 0 {
            day -= 1;
        } else if month == 0
            || Date::date_from_iso(line.get("date").unwrap_or(&String::new())).month == month
        {
            result_list.push(
                line.get("temp")
                    .unwrap_or(&String::new())
                    .parse()
                    .unwrap_or_default(),
            )
        }
    }
    result_list
}
