pub fn calculate_avg_temp(list: &[f32]) -> f32 {
    let mut sum: f32 = 0.0;
    for number in list {
        sum += number;
    }
    sum / list.len() as f32
}

pub fn when_is_spring(temp_list: &[f32]) -> i32 {
    let mut count: usize = 0;
    let mut n: usize = 0; // 45
    let temp_list_len = temp_list.len();
    println!("temp_list:{temp_list:?}");
    while count < 7 && n < temp_list_len {
        if temp_list[n] > 0.0 {
            count += 1;
        } else {
            count = 0;
            println!("Day {} do be cold.", n + 1);
        }
        n += 1;
    }
    // let months = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    // let mut month_idx: usize = 0;
    // let mut month_days: usize = 0;
    if count >= 7 { n as i32 } else { -1 }
}
