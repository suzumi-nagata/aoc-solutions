use std::collections::HashMap;

use common::read_input;

fn main() {
    part1();
    part2();
}

fn part1() {
    let input = read_input(1).unwrap();

    let input_parsed = input
        .iter()
        .map(|id| i32::from_str_radix(id, 10).unwrap())
        .collect();

    let sorted_by_frequency = sort_most_common_ids(input_parsed);

    let three_ids_multiplied = sorted_by_frequency
        .iter()
        .take(3)
        .fold(1, |acc, &val| acc * val);

    println!(
        "Part 1: most common IDs multiplied {}",
        three_ids_multiplied
    )
}

fn part2() {
    let input = read_input(1).unwrap();

    let input_parsed = input
        .iter()
        .map(|id| i32::from_str_radix(id, 10).unwrap())
        .collect();

    let sorted_by_frequency = sort_most_common_ids(input_parsed);

    let three_ids_multiplied = sorted_by_frequency
        .iter()
        .rev()
        .take(3)
        .fold(1, |acc, &val| acc * val);

    println!(
        "Part 2: least common IDs multiplied {}",
        three_ids_multiplied
    )
}

fn sort_most_common_ids(input: Vec<i32>) -> Vec<i32> {
    let mut id_counter: HashMap<i32, u32> = HashMap::new();

    for id in input {
        id_counter
            .entry(id)
            .and_modify(|val| *val += 1)
            .or_insert(1);
    }

    let mut id_counter_array: Vec<(i32, u32)> = id_counter
        .iter()
        .map(|(&id, &counter)| (id, counter))
        .collect();

    id_counter_array.sort_by(|&a, &b| a.1.cmp(&b.1));

    id_counter_array.iter().rev().map(|(id, _)| *id).collect()
}

#[test]
fn test_example_1() {
    use common::{read_example_input, read_example_output};

    let input = read_example_input(1, 1).unwrap();

    let input_parsed = input
        .iter()
        .map(|id| i32::from_str_radix(id, 10).unwrap())
        .collect();

    let sorted_by_frequency = sort_most_common_ids(input_parsed);

    let three_ids_multiplied = sorted_by_frequency
        .iter()
        .take(3)
        .fold(1, |acc, &val| acc * val);

    let output = read_example_output(1, 1)
        .unwrap()
        .first()
        .map(|result| i32::from_str_radix(result, 10).unwrap())
        .unwrap();

    println!("{three_ids_multiplied}");

    assert_eq!(three_ids_multiplied, output)
}
