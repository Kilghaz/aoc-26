const COLORS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

pub fn find_pattern_length(barcode: &str) -> usize {
    let barcode_slots: Vec<u8> = barcode.chars().map(slot_mask).collect();

    (1..).find(|&pattern_length| {
        (0..pattern_length).all(|slot_index| {
            return barcode_slots.iter()
                .skip(slot_index)
                .step_by(pattern_length)
                .fold(0, |p, c| p | c)
                .count_ones()
                > 1;
        })
    }).unwrap()
}

fn slot_mask(slot: char) -> u8 {
    COLORS
        .iter()
        .position(|&x| x == slot)
        .map(|i| 1u8 << i)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use crate::days::day_4::barcode::find_pattern_length;

    #[test]
    fn pattern_length_rgb() {
        assert_eq!(find_pattern_length("rgbrgbrgbr"), 3)
    }
}
