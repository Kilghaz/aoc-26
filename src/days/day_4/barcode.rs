const COLORS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

pub fn find_pattern_length(barcode: &str) -> usize {
    let barcode_slots: Vec<u8> = barcode.chars().map(slot_mask).collect();

    let mut pattern_length: usize = 0;
    loop {
        pattern_length += 1;

        let chunks: Vec<&[u8]> = barcode_slots.chunks(pattern_length).collect();
        let mut found = true;

        for slot_index in 0..pattern_length {
            let mut slot: u8 = 0;

            chunks
                .iter()
                .for_each(|&slots| slot = slot | slots.get(slot_index).copied().unwrap_or(0));

            if slot.count_ones() > 1 {
                found = false;
                break;
            }
        }

        if found {
            return pattern_length;
        }
    }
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
