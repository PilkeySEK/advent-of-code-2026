use std::{
    collections::HashMap,
    fs::read_to_string,
    iter::{repeat_n, repeat_with},
};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn parse_colors(str: &str) -> Vec<WaypointColor> {
    str.chars()
        .map(|c| match c {
            'r' => WaypointColor::Red,
            'o' => WaypointColor::Orange,
            'y' => WaypointColor::Yellow,
            'g' => WaypointColor::Green,
            'b' => WaypointColor::Blue,
            'v' => WaypointColor::Violet,
            c => panic!("unknown char '{c}'"),
        })
        .collect()
}

fn waypoint_iterator() -> impl Iterator<Item = WaypointColor> {
    let mut current_item = WaypointColor::Red;
    repeat_with(move || {
        let returned_item = current_item;
        current_item = match current_item {
            WaypointColor::Red => WaypointColor::Orange,
            WaypointColor::Orange => WaypointColor::Yellow,
            WaypointColor::Yellow => WaypointColor::Green,
            WaypointColor::Green => WaypointColor::Blue,
            WaypointColor::Blue => WaypointColor::Violet,
            WaypointColor::Violet => WaypointColor::Red,
        };
        returned_item
    })
}

struct Robot {
    program: Vec<WaypointColor>,
    distance_traveled: usize,
}

impl Robot {
    pub fn new(program: Vec<WaypointColor>) -> Self {
        Self {
            program,
            distance_traveled: 0,
        }
    }

    pub fn run(&mut self) {
        let mut waypoints = waypoint_iterator();
        // skip initial red
        waypoints.next();
        let mut program = self.program.iter();
        while let Some(next_waypoint) = program.next() {
            loop {
                self.distance_traveled += 1;
                if waypoints.next().unwrap() == *next_waypoint {
                    break;
                }
            }
        }
    }

    pub fn distance_traveled(&self) -> usize {
        self.distance_traveled
    }
}

fn measure_distance_traveled(program: &str) -> usize {
    let program = parse_colors(program.trim());
    let mut robot = Robot::new(program);
    robot.run();
    robot.distance_traveled()
}

fn rearrange_instructions(program: Vec<WaypointColor>) -> Vec<WaypointColor> {
    let mut instructions = HashMap::new();
    for color in program {
        *instructions.entry(color).or_insert(0) += 1;
    }
    let mut vec = Vec::new();
    if let Some(n) = instructions.remove(&WaypointColor::Red) {
        vec.append(&mut repeat_n(WaypointColor::Red, n).collect());
    }
    if let Some(n) = instructions.remove(&WaypointColor::Violet) {
        vec.append(&mut repeat_n(WaypointColor::Violet, n).collect());
    }
    if let Some(n) = instructions.remove(&WaypointColor::Blue) {
        vec.append(&mut repeat_n(WaypointColor::Blue, n).collect());
    }
    if let Some(n) = instructions.remove(&WaypointColor::Green) {
        vec.append(&mut repeat_n(WaypointColor::Green, n).collect());
    }
    if let Some(n) = instructions.remove(&WaypointColor::Yellow) {
        vec.append(&mut repeat_n(WaypointColor::Yellow, n).collect());
    }
    if let Some(n) = instructions.remove(&WaypointColor::Orange) {
        vec.append(&mut repeat_n(WaypointColor::Orange, n).collect());
    }
    vec
}

fn main() {
    let input = read_to_string("day-2/input.txt").unwrap();
    println!(
        "distance of initial program: {}",
        measure_distance_traveled(&input)
    );
    let rearranged = rearrange_instructions(parse_colors(&input));
    let mut robot = Robot::new(rearranged);
    robot.run();
    println!(
        "distance of rearranged program: {}",
        robot.distance_traveled()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program_to_string(program: Vec<WaypointColor>) -> String {
        program
            .into_iter()
            .map(|color| match color {
                WaypointColor::Red => 'r',
                WaypointColor::Orange => 'o',
                WaypointColor::Yellow => 'y',
                WaypointColor::Green => 'g',
                WaypointColor::Blue => 'b',
                WaypointColor::Violet => 'v',
            })
            .collect()
    }

    #[test]
    fn examples_1() {
        assert_eq!(measure_distance_traveled("obbvb"), 16);
        assert_eq!(measure_distance_traveled("roygbv"), 11);
        assert_eq!(measure_distance_traveled("vbgyor"), 30);
        assert_eq!(measure_distance_traveled("vvvvvv"), 35);
    }

    #[test]
    fn examples_2() {
        assert_eq!(
            program_to_string(rearrange_instructions(parse_colors("vrvbvg"))),
            "rvvvbg"
        );
        // some others but the code worked so i didnt bother
    }
}
