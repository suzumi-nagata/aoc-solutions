use std::{fmt::format, str::FromStr};

use common::read_input;
use Waypoint::{Blue, Green, Orange, Red, Violet, Yellow};

fn main() {
    part1();
    part2();
}

fn part1() {
    let input = read_input(2).unwrap();

    let program = parse_input(input.first().unwrap().to_owned());

    let mut current_step = Waypoint::Red;
    let mut total_dist = 0;

    for program_step in program {
        total_dist += step_program(&program_step, &mut current_step);
    }

    println!("Part 1: total distance {total_dist}")
}

fn part2() {
    let input = read_input(2).unwrap();

    let mut program = parse_input(input.first().unwrap().to_owned());

    let mut current_step = Waypoint::Red;
    let mut total_dist = 0;

    maximize_distance(&mut program);

    for program_step in program {
        total_dist += step_program(&program_step, &mut current_step);
    }

    println!("Part 2: total distance {total_dist}")
}

#[derive(Debug, Clone, Copy)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl FromStr for Waypoint {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Red),
            "o" => Ok(Orange),
            "y" => Ok(Yellow),
            "g" => Ok(Green),
            "b" => Ok(Blue),
            "v" => Ok(Violet),
            e => Err(format!("Invalid Waypoint string: {e}")),
        }
    }
}

impl From<Waypoint> for i32 {
    fn from(source: Waypoint) -> Self {
        match source {
            Red => 0,
            Orange => 1,
            Yellow => 2,
            Green => 3,
            Blue => 4,
            Violet => 5,
        }
    }
}

impl TryFrom<i32> for Waypoint {
    type Error = String;

    fn try_from(source: i32) -> Result<Self, Self::Error> {
        match source {
            0 => Ok(Red),
            1 => Ok(Orange),
            2 => Ok(Yellow),
            3 => Ok(Green),
            4 => Ok(Blue),
            5 => Ok(Violet),
            e => Err(format!("invalid waypoint value: {e}")),
        }
    }
}

impl Waypoint {
    fn dist_priority(&self) -> u32 {
        match self {
            Red => 0,
            Violet => 1,
            Blue => 2,
            Green => 3,
            Yellow => 4,
            Orange => 5,
        }
    }
}

fn parse_input(input: String) -> Vec<Waypoint> {
    input
        .chars()
        .map(|c| Waypoint::from_str(&c.to_string()).unwrap())
        .collect()
}

fn step_program(program_step: &Waypoint, current_step: &mut Waypoint) -> i32 {
    let current_step_i32 = i32::from(*current_step);
    let program_step_i32 = i32::from(*program_step);

    let raw_distance = program_step_i32 - current_step_i32;

    // if raw_distance is greater than zero, that means we are still
    // inside the same "repetition block", otherwise e need to add a
    // full block step
    let corrected_distance = (raw_distance > 0)
        .then_some(raw_distance)
        .unwrap_or(raw_distance + 6);

    *current_step = Waypoint::try_from((corrected_distance + current_step_i32) % 6).unwrap();
    corrected_distance
}

fn maximize_distance(program: &mut Vec<Waypoint>) {
    program.sort_by_key(|val| val.dist_priority());
}

#[test]
fn test_examples() {
    use common::{read_example_input, read_example_output};

    let ex_nums = [1, 2, 3, 4];

    for ex in ex_nums {
        println!("running example: {ex}");

        let input = read_example_input(2, ex).unwrap();
        let program = parse_input(input.first().unwrap().to_owned());

        let mut current_step = Waypoint::Red;
        let mut total_dist = 0;

        for program_step in program {
            total_dist += step_program(&program_step, &mut current_step);
        }

        let output = read_example_output(2, ex).unwrap();

        let output_distance = i32::from_str(output.first().unwrap()).unwrap();

        assert_eq!(total_dist, output_distance)
    }
}
