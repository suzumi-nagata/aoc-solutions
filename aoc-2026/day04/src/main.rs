use std::{collections::HashSet, slice::Windows, str::FromStr};

use common::read_input;

const DAY_NUMBER: u32 = 4;

fn main() {
    part1();
    part2();
}

fn part1() {
    let input = read_input(DAY_NUMBER).unwrap();

    let instruction_count: usize = input
        .iter()
        .map(|barcode| count_barcode_window_size(&barcode))
        .sum();

    println!("Part 1: number of instructions {instruction_count}")
}

fn part2() {
    let input = read_input(DAY_NUMBER).unwrap();

    let big_barcode = input.join("");

    let instruction_count = count_barcode_window_size(&big_barcode);

    println!("Part 2: number of instructions {instruction_count}")
}

fn count_barcode_window_size(barcode: &str) -> usize {
    let mut min_window_size = 1;
    let char_array: Vec<char> = barcode.chars().collect();

    let max_len = char_array.len();

    for win_size in 1..=max_len {
        let split_array: Vec<&[char]> = char_array.chunks(win_size).collect();

        let mut all_windows_are_equal = true;

        for i in 0..win_size {
            let element_array: Vec<&char> = split_array
                .iter()
                .filter_map(|&chunk| chunk.get(i))
                .collect();

            let element_array_without_wildcards: Vec<&char> = element_array
                .into_iter()
                .filter(|&&element| element != '?')
                .collect();

            // all wildcards is considered a valid element
            if element_array_without_wildcards.is_empty() {
                continue;
            }

            let first_char = element_array_without_wildcards.first().unwrap().to_owned();

            if !element_array_without_wildcards
                .iter()
                .all(|&val| first_char == val)
            {
                all_windows_are_equal = false;
                break;
            }
        }

        if all_windows_are_equal {
            min_window_size = win_size;
            break;
        }
    }

    min_window_size
}

#[test]
fn test_examples() {
    use common::{read_example_input, read_example_output};

    let ex_nums = [1, 2, 3, 4, 5, 6];

    for ex in ex_nums {
        println!("======================");
        println!("running example: {ex}");

        let input = read_example_input(DAY_NUMBER, ex).unwrap();

        let barcode = input.first().unwrap();

        let min_window_size = count_barcode_window_size(&barcode);

        let output = read_example_output(DAY_NUMBER, ex).unwrap();

        let expected_output = usize::from_str(output.first().unwrap()).unwrap();

        assert_eq!(min_window_size, expected_output);

        println!("{min_window_size}, {expected_output}");
        println!("======================");
    }
}
