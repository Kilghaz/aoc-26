const COLORS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

pub fn find_pattern_length(barcode: &str) -> usize {
    let barcode_slots: Vec<u8> = barcode
        .chars()
        .map(slot_mask)
        .collect();

    let mut pattern_length: usize = 0;
    loop {
        pattern_length += 1;

        let chunks: Vec<&[u8]> = barcode_slots.chunks(pattern_length).collect();
        let mut found = true;

        for slot_index in 0..pattern_length {
            let mut slot: u8 = 0;

            chunks.iter().for_each(|&slots| {
                slot = slot | slots.get(slot_index).copied().unwrap_or(0)
            });

            if slot.count_ones() > 1 {
                found = false;
                break
            }
        }

        if found {
            return pattern_length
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

fn pattern_matches_barcode(barcode: &str, pattern: &str) -> bool {
    let mut printed: String = String::new();

    while printed.len() < barcode.len() {
        printed.push_str(pattern)
    }

    for i in 0..barcode.len() {
        let barcode_char = barcode.chars().nth(i).unwrap();
        if barcode_char == '?' {
            continue;
        }
        let printed_char = printed.chars().nth(i).unwrap();
        if barcode_char != printed_char {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use crate::days::day_4::barcode::{find_pattern_length, pattern_matches_barcode};

    #[test]
    fn matches_barcode_rgb() {
        assert_eq!(pattern_matches_barcode("rgbrgbrgbr", "rgb"), true);
    }

    #[test]
    fn matches_barcode_vrc() {
        assert_eq!(pattern_matches_barcode("?rv", "vrv"), true);
    }

    #[test]
    fn pattern_length_rgb() {
        assert_eq!(find_pattern_length("rgbrgbrgbr"), 3)
    }
}
