use std::{
    fs::read_to_string,
    iter::repeat_with,
    str::FromStr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use smallvec::{SmallVec, ToSmallVec};

mod part2;

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
enum BarcodeColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

struct Barcode {
    value: SmallVec<[Option<BarcodeColor>; 16]>,
}

impl FromStr for Barcode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut value = SmallVec::new();
        for c in s.chars() {
            value.push(Some(match c {
                'r' => BarcodeColor::Red,
                'o' => BarcodeColor::Orange,
                'y' => BarcodeColor::Yellow,
                'g' => BarcodeColor::Green,
                'b' => BarcodeColor::Blue,
                'v' => BarcodeColor::Violet,
                '?' => {
                    value.push(None);
                    continue;
                }
                c => return Err(format!("unknown char '{c}'")),
            }));
        }
        Ok(Self { value })
    }
}

impl Barcode {
    pub fn instructions(&self) -> SmallVec<[BarcodeColor; 16]> {
        fn get_instructions(full: &[BarcodeColor]) -> &[BarcodeColor] {
            for instructions_end_index in 1..full.len() {
                let mut is_valid = true;
                for (j, elem) in full.iter().enumerate() {
                    if full[j % instructions_end_index] != *elem {
                        is_valid = false;
                        break;
                    }
                }
                if is_valid {
                    return &full[0..instructions_end_index];
                }
            }
            full
        }
        // I failed doing base-6 arithmethic sorry
        fn generate_nones(n: usize) -> impl Iterator<Item = Option<SmallVec<[BarcodeColor; 16]>>> {
            let mut last_nones = smallvec::smallvec![BarcodeColor::Violet; n];
            let mut return_none_next = false;
            repeat_with(move || {
                if return_none_next {
                    return None;
                }
                for elem in &mut last_nones {
                    let new_elem = match *elem {
                        BarcodeColor::Red => BarcodeColor::Orange,
                        BarcodeColor::Orange => BarcodeColor::Yellow,
                        BarcodeColor::Yellow => BarcodeColor::Green,
                        BarcodeColor::Green => BarcodeColor::Blue,
                        BarcodeColor::Blue => BarcodeColor::Violet,
                        BarcodeColor::Violet => BarcodeColor::Red,
                    };
                    *elem = new_elem;
                    if new_elem != BarcodeColor::Red {
                        break;
                    }
                }
                if last_nones.iter().all(|elem| *elem == BarcodeColor::Violet) {
                    return_none_next = true;
                }
                Some(last_nones.clone())
            })
        }
        let mut shortest: Option<SmallVec<[BarcodeColor; 16]>> = None;
        let nones = self
            .value
            .iter()
            .fold(0, |acc, elem| if elem.is_none() { acc + 1 } else { acc });
        if nones != 0 {
            let mut nones = generate_nones(nones);
            while let Some(Some(nones)) = nones.next() {
                let mut nones = nones.into_iter();
                let full = {
                    self.value
                        .iter()
                        .map(|elem| {
                            if let Some(elem) = elem {
                                *elem
                            } else {
                                nones.next().unwrap()
                            }
                        })
                        .collect::<SmallVec<[_; 16]>>()
                };
                let instructions = get_instructions(&full);
                if let Some(shortest) = &mut shortest
                    && shortest.len() > instructions.len()
                {
                    *shortest = instructions.to_smallvec();
                } else if shortest.is_none() {
                    shortest = Some(instructions.to_smallvec());
                }
            }
            return shortest.unwrap();
        }
        let full = {
            self.value
                .iter()
                .map(|elem| elem.unwrap())
                .collect::<SmallVec<[_; 16]>>()
        };
        let instructions = get_instructions(&full);
        instructions.to_smallvec()
    }
}

fn main() {
    const NUM_THREADS: usize = 8;
    let input = read_to_string("day-4/input.txt").unwrap();
    let total_lines = input.lines().count();
    let total_number_instructions = Arc::new(AtomicUsize::new(0));
    let lines_per_thread = total_lines / NUM_THREADS;

    let longest_line: Arc<Mutex<SmallVec<[Option<BarcodeColor>; 16]>>> =
        Arc::new(Mutex::new(SmallVec::new()));

    std::thread::scope(|scope| {
        let mut threads = Vec::new();
        for i in 0..NUM_THREADS {
            let lines_for_this_thread: Vec<&str> = if i + 1 == NUM_THREADS {
                input
                    .lines()
                    .skip(i * lines_per_thread)
                    .take(lines_per_thread)
                    .chain(input.lines().skip((i + 1) * lines_per_thread))
                    .collect()
            } else {
                input
                    .lines()
                    .skip(i * lines_per_thread)
                    .take(lines_per_thread)
                    .collect()
            };
            let total_number_instructions = Arc::clone(&total_number_instructions);
            let longest_line = Arc::clone(&longest_line);
            threads.push(scope.spawn(move || {
                for (j, line) in lines_for_this_thread.into_iter().enumerate() {
                    println!("[#{i}] {j}/{lines_per_thread}");
                    let barcode = Barcode::from_str(line).unwrap();
                    let mut longest_line = longest_line.lock().unwrap();
                    if longest_line.len() < barcode.value.len() {
                        (*longest_line).clone_from(&barcode.value);
                    }
                    drop(longest_line);
                    total_number_instructions
                        .fetch_add(barcode.instructions().len(), Ordering::Release);
                }
            }));
        }
        for thread in threads {
            thread.join().unwrap();
        }
    });

    println!("{}", total_number_instructions.load(Ordering::Acquire));
    println!("longest: {:?}", longest_line.lock().unwrap());

    println!("--- PART 2 ---");
    let input = input.lines().collect::<String>();
    part2::run(&Barcode::from_str(&input).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let barcodes = [
            ("?rv", 2),
            ("rgbrgbrgbr", 3),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            ("???????r", 1),
        ];

        for (i, (barcode, expected_instructions_len)) in barcodes.into_iter().enumerate() {
            assert_eq!(
                Barcode::from_str(barcode).unwrap().instructions().len(),
                expected_instructions_len,
                "failed at {i}"
            );
        }
    }
}
