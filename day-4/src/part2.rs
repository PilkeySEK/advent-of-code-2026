use super::{Barcode, BarcodeColor};

fn get_possible_values_at_positions(
    barcode: &Barcode,
    instructions_length: usize,
) -> Vec<Vec<BarcodeColor>> {
    let mut possible_colors = vec![Vec::new(); instructions_length];
    for (i, color) in barcode.value.iter().enumerate() {
        let Some(color) = color else {
            continue;
        };
        let instructions_pos = i % instructions_length;
        if !possible_colors[instructions_pos].contains(color) {
            possible_colors[instructions_pos].push(*color);
        }
    }
    possible_colors
}

pub fn run(barcode: &Barcode) {
    for instructions_length in 1.. {
        let possible_values = get_possible_values_at_positions(barcode, instructions_length);
        let mut is_unique = true;
        for elem in &possible_values {
            if elem.len() > 1 {
                is_unique = false;
                break;
            }
        }
        if is_unique {
            println!(
                "unique at len {instructions_length} (barcode length is {})",
                barcode.value.len()
            );
            break;
        }
    }
}
