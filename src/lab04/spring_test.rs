#[cfg(test)]
mod tests {
    use crate::lab04::weather_functions::when_is_spring;

    #[test]
    fn empty_list() {
        let temp_list: [f32; 0] = [];
        let spring_index = when_is_spring(&temp_list);
        assert_eq!(
            spring_index, -1,
            "Expected -1 to be returned for empty list"
        );
    }

    #[test]
    fn zeroes_list() {
        let temp_list = [0.0; 365];
        let spring_index = when_is_spring(&temp_list);
        assert_eq!(
            spring_index, -1,
            "Only values larger than zero should be counted"
        );
    }

    #[test]
    fn reset_at_zero() {
        let temp_list: Vec<f32> = (0..15).map(|i| i as f32).collect();
        let spring_index = when_is_spring(&temp_list);

        assert_eq!(
            spring_index, 8,
            "All variables should be reset when the temperature is at or below 0 degrees C"
        );
    }

    #[test]
    fn reset_at_negative() {
        let mut temp_list: Vec<f32> = (0..15).map(|i| i as f32).collect();
        temp_list[7] = -1.0;
        let spring_index = when_is_spring(&temp_list);

        assert_eq!(
            spring_index, 15,
            "All variables should be reset when the temperature is at or below 0 degrees C"
        )
    }
}
