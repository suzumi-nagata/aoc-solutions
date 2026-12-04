use std::{collections::HashSet, str::FromStr};

use common::read_input;

const DAY_NUMBER: u32 = 3;

fn main() {
    part1();
    part2();
}

fn part1() {
    let input = read_input(DAY_NUMBER).unwrap();

    let map = parse_map(input);

    let (tree_map, coord_set) = generate_aux_structs(map);

    let square_count = count_squares(tree_map, coord_set);

    println!("Part 1: number of squares {square_count}")
}

fn part2() {
    let input = read_input(DAY_NUMBER).unwrap();

    let map = parse_map(input);

    let (_, coord_set) = generate_aux_structs(map);

    let square_count = count_squares_with_rotations(coord_set);

    println!("Part 2: number of squares {square_count}")
}

#[derive(Debug, Clone, Copy)]
enum Field {
    Tree,
    Ground,
}

impl FromStr for Field {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "#" => Ok(Self::Tree),
            "." => Ok(Self::Ground),
            e => Err(format!("invalid field type: {e}")),
        }
    }
}

fn parse_map(raw_input: Vec<String>) -> Vec<Vec<Field>> {
    let mut forest_map = Vec::new();

    for line in raw_input {
        let map_line = line
            .chars()
            .map(|c| Field::from_str(&c.to_string()).unwrap())
            .collect();
        forest_map.push(map_line);
    }

    forest_map
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct Coord {
    x: usize,
    y: usize,
}

fn generate_aux_structs(forest_map: Vec<Vec<Field>>) -> (Vec<Vec<usize>>, HashSet<Coord>) {
    let mut tree_map = Vec::new();
    let mut coord_set = HashSet::new();

    for (y, line) in forest_map.iter().enumerate() {
        let mut tree_line = Vec::new();

        for (x, field) in line.iter().enumerate() {
            match field {
                Field::Tree => {
                    coord_set.insert(Coord { x, y });
                    tree_line.push(x);
                }
                _ => continue,
            }
        }

        tree_map.push(tree_line);
    }

    (tree_map, coord_set)
}

fn count_squares(tree_map: Vec<Vec<usize>>, coord_set: HashSet<Coord>) -> u32 {
    let mut square_counter = 0;

    for (y, line) in tree_map.iter().enumerate() {
        for x_1 in 0..line.len() {
            for x_2 in (x_1 + 1)..line.len() {
                if square_exists(&coord_set, line[x_1], line[x_2], y) {
                    square_counter += 1;
                }
            }
        }
    }

    square_counter
}

fn square_exists(coord_set: &HashSet<Coord>, x_1: usize, x_2: usize, y: usize) -> bool {
    let dist = x_2 - x_1;

    let bottom_left = Coord {
        x: x_1,
        y: y + dist,
    };

    if !coord_set.contains(&bottom_left) {
        return false;
    }

    let bottom_right = Coord {
        x: x_2,
        y: y + dist,
    };

    if !coord_set.contains(&bottom_right) {
        return false;
    }

    true
}

fn count_squares_with_rotations(coord_set: HashSet<Coord>) -> u32 {
    let mut square_counter = 0;

    let coord_list: Vec<Coord> = coord_set.iter().cloned().collect();

    for (i, base_coord) in coord_list.iter().enumerate() {
        for (j, aux_coord_idx) in (0..coord_list.len()).enumerate() {
            if i == j {
                continue;
            }
            let aux_coord = &coord_list[aux_coord_idx];

            // lets only use only coordinates that are on the bottom
            // right of the base one
            //
            // to have an exact one canonical side, one of the
            // boundaries must be strict. Otherwise we would get to
            // count grid aligned squares twice. (e.g.
            //
            // ==== Coord { x: 0, y: 0 }, Coord { x: 4, y: 0 }
            // ==== Coord { x: 4, y: 0 }, Coord { x: 4, y: 4 }
            //
            // are both valid starting points).
            //
            // for tilted squares, that wasn't necessary as it would
            // only have a single canonical side, even if we have both
            // set as >=
            if !(aux_coord.x > base_coord.x && aux_coord.y >= base_coord.y) {
                continue;
            }

            if rotated_square_exists(&base_coord, &aux_coord, &coord_set) {
                square_counter += 1;
            }
        }
    }

    square_counter
}

fn rotated_square_exists(
    base_coord: &Coord,
    aux_coord: &Coord,
    coord_set: &HashSet<Coord>,
) -> bool {
    let diff_x = aux_coord.x - base_coord.x;
    let diff_y = aux_coord.y - base_coord.y;

    let bottom_left = Coord {
        x: (base_coord.x as isize - diff_y as isize) as usize,
        y: (base_coord.y as isize + diff_x as isize) as usize,
    };

    if !coord_set.contains(&bottom_left) {
        return false;
    }

    let bottom_right = Coord {
        x: (aux_coord.x as isize - diff_y as isize) as usize,
        y: (aux_coord.y as isize + diff_x as isize) as usize,
    };

    if !coord_set.contains(&bottom_right) {
        return false;
    }

    true
}

#[test]
fn test_examples() {
    use common::{read_example_input, read_example_output};

    let ex_nums = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    for ex in ex_nums {
        println!("running example: {ex}");

        let input = read_example_input(DAY_NUMBER, ex).unwrap();
        let map = parse_map(input);

        let (tree_map, coord_set) = generate_aux_structs(map);

        let square_count = count_squares(tree_map, coord_set);

        let output = read_example_output(DAY_NUMBER, ex).unwrap();

        let expected_output = u32::from_str(output.first().unwrap()).unwrap();

        assert_eq!(square_count, expected_output)
    }
}

#[test]
fn test_examples_pt2() {
    use common::{read_example_input, read_example_output};

    let ex_nums = [1, 11, 12, 13, 14, 15, 16, 17];

    for ex in ex_nums {
        println!("running example: {ex}");

        let input = read_example_input(DAY_NUMBER, ex).unwrap();
        let map = parse_map(input);

        let (_, coord_set) = generate_aux_structs(map);

        let square_count = count_squares_with_rotations(coord_set);

        let output = read_example_output(DAY_NUMBER, ex).unwrap();

        let expected_output = u32::from_str(output.first().unwrap()).unwrap();

        assert_eq!(square_count, expected_output);

        println!("======================")
    }
}
