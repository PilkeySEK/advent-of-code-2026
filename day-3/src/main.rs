use std::{fs::read_to_string, str::FromStr};

struct Map {
    pub width: usize,
    pub height: usize,
    elements: Vec<bool>,
}

impl FromStr for Map {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines = s.lines().collect::<Vec<_>>();
        let height = lines.len();
        let width = if let Some(line) = lines.first() {
            line.trim().len()
        } else {
            return Err("0 Lines".to_string());
        };
        let elements = lines
            .into_iter()
            .map(|line| {
                line.trim()
                    .chars()
                    .map(|c| match c {
                        '.' => Ok(false),
                        '#' => Ok(true),
                        c => Err(format!("Unsupported char '{c}'")),
                    })
                    .collect::<Result<Vec<bool>, String>>()
            })
            .collect::<Result<Vec<Vec<bool>>, String>>()?
            .into_iter()
            .flatten()
            .collect::<Vec<bool>>();
        Ok(Self {
            width,
            height,
            elements,
        })
    }
}

impl Map {
    pub fn get_element(&self, x: usize, y: usize) -> Option<bool> {
        if x >= self.width || y >= self.height {
            None
        } else {
            let index = y * self.width + x;
            self.elements.get(index).copied()
        }
    }
}

fn count_squares_not_rotated(map: &Map) -> usize {
    let mut square_count = 0;
    for y in 0..map.height {
        for x in 0..(map.width - 1) {
            if map.get_element(x, y).unwrap() {
                for x2 in (x + 1)..map.width {
                    if map.get_element(x2, y).unwrap() {
                        let square_side_length = x2 - x;
                        if let Some(true) = map.get_element(x, y + square_side_length)
                            && let Some(true) = map.get_element(x2, y + square_side_length)
                        {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }

    square_count
}

fn count_squares_rotated(map: &Map) -> usize {
    fn find_possible_second_top_corners(
        map: &Map,
        first_x: usize,
        first_y: usize,
    ) -> Vec<(usize, usize)> {
        let mut vec = Vec::new();
        for x in (first_x + 1)..map.width {
            for y in first_y..map.height {
                if map.get_element(x, y).unwrap() {
                    vec.push((x, y));
                }
            }
        }
        vec
    }

    let mut square_count = 0;
    for y in 0..map.height {
        for x in 0..(map.width - 1) {
            if map.get_element(x, y).unwrap() {
                let second_top_corners = find_possible_second_top_corners(map, x, y);
                for (x2, y2) in second_top_corners {
                    let x_distance = x2 - x;
                    let y_distance = y2 - y;
                    assert_eq!(map.get_element(x + x_distance, y + y_distance), Some(true));
                    // By using `wrapping_sub`, the number will just get very big if the coordinates are out of bounds, so it works.
                    if let Some(true) = map.get_element(x.wrapping_sub(y_distance), y + x_distance)
                        && let Some(true) =
                            map.get_element(x2.wrapping_sub(y_distance), y2 + x_distance)
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

fn main() {
    let input = read_to_string("day-3/input.txt").unwrap();
    let map = Map::from_str(&input).unwrap();
    println!("unrotated squares: {}", count_squares_not_rotated(&map));
    println!("all squares: {}", count_squares_rotated(&map));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_from_str() {
        let map = Map::from_str(
            r#"##.
.##
..."#,
        )
        .unwrap();
        assert_eq!(map.width, 3);
        assert_eq!(map.height, 3);
        assert_eq!(
            map.elements,
            vec![true, true, false, false, true, true, false, false, false]
        );
        assert!(map.get_element(1, 1).unwrap());
        assert!(!map.get_element(2, 2).unwrap());
        assert!(!map.get_element(0, 2).unwrap());
        assert!(map.get_element(3, 2).is_none());
    }

    #[test]
    fn examples_unrotated() {
        let maps = [
            (
                r#"#...#
.....
.....
.....
#...#"#,
                1,
            ),
            (
                r#".#..#
.....
.....
.#..#
....."#,
                1,
            ),
            (
                r#".....
.....
.##..
.##..
....."#,
                1,
            ),
            (
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
                1,
            ),
            (
                r#"#..#
.##.
.##.
#..#"#,
                2,
            ),
            (
                r#"#...#
.....
..#.#
.....
#.#.#"#,
                2,
            ),
            (
                r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
                2,
            ),
            (
                r#".##..
.##.#
.....
#.##.
..##."#,
                2,
            ),
            (
                r#"#.#.#
.....
#.#.#
.....
#.#.#"#,
                5,
            ),
            (
                r#"#####
#####
#####
#####
#####"#,
                30,
            ),
        ];

        for (i, (map, expected_n_squares)) in maps.into_iter().enumerate() {
            let map = Map::from_str(map).unwrap();
            assert_eq!(
                count_squares_not_rotated(&map),
                expected_n_squares,
                "error at {i}"
            );
        }
    }

    #[test]
    fn examples_rotated() {
        let maps = [
            (
                r#"#...#
.....
.....
.....
#...#"#,
                1,
            ),
            (
                r#".#...
....#
.....
#....
...#."#,
                1,
            ),
            (
                r#"..#..
.....
#...#
.....
..#.."#,
                1,
            ),
            (
                r#"....#..
.......
#......
.......
......#
.......
..#...."#,
                1,
            ),
            (
                r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#,
                6,
            ),
            (
                r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#,
                6,
            ),
            (
                r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
                5,
            ),
            (
                r#"#######
#######
#######
#######
#######
#######
#######"#,
                196,
            ),
        ];

        for (i, (map, expected_n_squares)) in maps.into_iter().enumerate() {
            let map = Map::from_str(map).unwrap();
            assert_eq!(
                count_squares_rotated(&map),
                expected_n_squares,
                "error at {i}"
            );
        }
    }
}
