use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

use common::read_input;

const DAY_NUMBER: u32 = 5;

fn main() {
    part1();
    part2();
}

fn part1() {
    let input = read_input(DAY_NUMBER).unwrap();

    let instructions = parse_input(input);

    let instructions_size = instructions.len();

    let mut output_sets = HashSet::new();

    for k in 1..=3 {
        let mut indices = vec![0; k];

        loop {
            let new_val = eval_instruction_combination(&instructions, &indices);
            output_sets.insert(new_val);
            if !advance_counter(&mut indices, instructions_size) {
                break;
            };
        }
    }

    let sum: i32 = output_sets.iter().sum();

    println!("Part 1: sum of outputs {sum}")
}

fn part2() {
    let input = read_input(DAY_NUMBER).unwrap();

    let instructions = parse_input(input);

    let mut visited_nodes = HashSet::new();
    let mut search_queue = VecDeque::new();

    visited_nodes.insert(0);
    search_queue.push_back(0);

    while let Some(curr_node) = search_queue.pop_front() {
        for instruction in &instructions {
            if let Some(result) = push_button(&instruction, curr_node) {
                if !visited_nodes.contains(&result) {
                    visited_nodes.insert(result);
                    search_queue.push_back(result);
                }
            }
        }
    }

    let sum: i32 = visited_nodes.iter().sum();

    println!("Part 2: sum of outputs {sum}")
}

#[derive(Debug, Clone)]
enum Instruction {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bksp" => Ok(Self::Backspace),
            "oct" => Ok(Self::Octal),
            cmd if cmd.starts_with("*") => Ok(Self::Multiply(
                i32::from_str(cmd.strip_prefix("*").unwrap()).unwrap(),
            )),
            cmd if cmd.starts_with("/") => Ok(Self::Divide(
                i32::from_str(cmd.strip_prefix("/").unwrap()).unwrap(),
            )),
            cmd if cmd.contains("->") => {
                let (a, b) = cmd.split_once("->").unwrap();
                Ok(Self::Replace(
                    i32::from_str(a).unwrap(),
                    i32::from_str(b).unwrap(),
                ))
            }
            cmd if cmd.parse::<i32>().is_ok() => Ok(Self::Append(i32::from_str(cmd).unwrap())),
            e => Err(format!("invalid instruction: {e}")),
        }
    }
}

impl Instruction {
    pub fn exec(&self, value: i32) -> i32 {
        match self {
            Instruction::Append(new_value) => {
                i32::from_str(&format!("{}{}", value, new_value)).unwrap()
            }
            Instruction::Multiply(new_value) => value * new_value,
            Instruction::Divide(new_value) => value / new_value,
            Instruction::Replace(old_value, new_value) => i32::from_str(
                &value
                    .to_string()
                    .replace(&old_value.to_string(), &new_value.to_string()),
            )
            .unwrap(),
            Instruction::Octal => i32::from_str(&format!("{:o}", value)).unwrap(),
            Instruction::Backspace => value / 10,
        }
    }
}

fn parse_input(input: Vec<String>) -> Vec<Instruction> {
    let line = input.first().unwrap();
    let operations: Vec<&str> = line.split(" ").collect();

    operations
        .iter()
        .map(|&operation| operation.get(1..(operation.len() - 1)).unwrap())
        .map(|operation| Instruction::from_str(operation).unwrap())
        .collect()
}

fn advance_counter(indices: &mut Vec<usize>, digit_limit: usize) -> bool {
    for i in 0..indices.len() {
        indices[i] += 1;
        if indices[i] < digit_limit {
            return true;
        }
        indices[i] = 0;
    }
    false
}

fn eval_instruction_combination(instructions: &[Instruction], indices: &[usize]) -> i32 {
    indices
        .iter()
        .fold(0, |value, &i| instructions[i].exec(value))
}

fn push_button(instruction: &Instruction, value: i32) -> Option<i32> {
    let result = instruction.exec(value);
    (result <= 9999).then_some(result)
}

#[test]
fn test_one() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("oct").unwrap();
    let instruction_3 = Instruction::from_str("bksp").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 1);
}

#[test]
fn test_two() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("/2").unwrap();
    let instruction_3 = Instruction::from_str("/2").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 2);
}

#[test]
fn test_four() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("/2").unwrap();

    let calculated = instruction_2.exec(instruction_1.exec(0));

    assert_eq!(calculated, 4);
}

#[test]
fn test_five() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("oct").unwrap();
    let instruction_3 = Instruction::from_str("/2").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 5);
}

#[test]
fn test_eight() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("*9").unwrap();
    let instruction_3 = Instruction::from_str("bksp").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 8);
}

#[test]
fn test_nine() {
    let instruction_1 = Instruction::from_str("9").unwrap();

    let calculated = instruction_1.exec(0);

    assert_eq!(calculated, 9);
}

#[test]
fn test_eleven() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("oct").unwrap();

    let calculated = instruction_2.exec(instruction_1.exec(0));

    assert_eq!(calculated, 11);
}

#[test]
fn test_thirteen() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("oct").unwrap();
    let instruction_3 = Instruction::from_str("oct").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 13);
}

#[test]
fn test_thirty_six() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("/2").unwrap();
    let instruction_3 = Instruction::from_str("*9").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 36);
}

#[test]
fn test_fourty() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("*9").unwrap();
    let instruction_3 = Instruction::from_str("/2").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 40);
}

#[test]
fn test_fourty_nine() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("9").unwrap();
    let instruction_3 = Instruction::from_str("/2").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 49);
}

#[test]
fn test_eighty_one() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("*9").unwrap();

    let calculated = instruction_2.exec(instruction_1.exec(0));

    assert_eq!(calculated, 81);
}

#[test]
fn test_eighty_nine() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("*9").unwrap();
    let instruction_3 = Instruction::from_str("1->9").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 89);
}

#[test]
fn test_ninety_nine() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("9").unwrap();

    let calculated = instruction_2.exec(instruction_1.exec(0));

    assert_eq!(calculated, 99);
}

#[test]
fn test_hundred_nineteen() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("oct").unwrap();
    let instruction_3 = Instruction::from_str("9").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 119);
}

#[test]
fn test_hundred_twenty_one() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("*9").unwrap();
    let instruction_3 = Instruction::from_str("oct").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 121);
}

#[test]
fn test_hundred_fourty_three() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("9").unwrap();
    let instruction_3 = Instruction::from_str("oct").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 143);
}

#[test]
fn test_seven_hundred_twenty_nine() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("*9").unwrap();
    let instruction_3 = Instruction::from_str("*9").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 729);
}

#[test]
fn test_eight_hundred_nineteen() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("*9").unwrap();
    let instruction_3 = Instruction::from_str("9").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 819);
}

#[test]
fn test_eight_ninety_one() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("9").unwrap();
    let instruction_3 = Instruction::from_str("*9").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 891);
}

#[test]
fn test_nine_hundred_ninety_nine() {
    let instruction_1 = Instruction::from_str("9").unwrap();
    let instruction_2 = Instruction::from_str("9").unwrap();
    let instruction_3 = Instruction::from_str("9").unwrap();

    let calculated = instruction_3.exec(instruction_2.exec(instruction_1.exec(0)));

    assert_eq!(calculated, 999);
}

#[test]
fn test_example_1() {
    use common::{read_example_input, read_example_output};

    let ex_nums = [1];

    for ex in ex_nums {
        println!("======================");
        println!("running example: {ex}");

        let input = read_example_input(DAY_NUMBER, ex).unwrap();

        let instructions = parse_input(input);

        let instructions_size = instructions.len();

        let mut output_sets = HashSet::new();

        for k in 1..=3 {
            let mut indices = vec![0; k];

            loop {
                let new_val = eval_instruction_combination(&instructions, &indices);
                output_sets.insert(new_val);
                if !advance_counter(&mut indices, instructions_size) {
                    break;
                };
            }
        }

        let sum: i32 = output_sets.iter().sum();

        let output = read_example_output(DAY_NUMBER, ex).unwrap();

        let expected_output = i32::from_str(output.first().unwrap()).unwrap();

        assert_eq!(sum, expected_output);

        println!("======================");
    }
}
