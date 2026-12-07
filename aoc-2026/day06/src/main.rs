use std::collections::{HashMap, HashSet};

use common::read_input;

const DAY_NUMBER: u32 = 6;

fn main() {
    part1();
    part2();
}

fn part1() {
    let input = read_input(DAY_NUMBER).unwrap();

    let conn_map = parse_input(input);
    let wire_grid = generate_grid(&conn_map);

    let middle = wire_grid.len() / 2;

    println!("Part 1: middle id {}", wire_grid[middle][middle])
}

fn part2() {
    let input = read_input(DAY_NUMBER).unwrap();

    let coord_1 = (47, 30);
    let coord_2 = (29, 59);
    let coord_3 = (56, 35);

    let target_id = 2026;

    let conn_map = parse_input(input);
    let mut wire_grid = generate_grid(&conn_map);

    for flipped in [false, true] {
        // clone to have a clean copy on each iteration
        let mut grid = wire_grid.clone();
        if flipped {
            grid = flip_grid_vertical(grid);
        }

        for _ in 0..4 {
            if grid_matches_ref(&grid, coord_1, coord_2, coord_3) {
                // found a proper rotation + flip
                wire_grid = grid.clone();
            }
            grid = rotate_grid(grid);
        }
    }

    let real_coord_1 = find_coord_by_id(&wire_grid, 1).unwrap();
    let (diff_x, diff_y) = (coord_1.0 - real_coord_1.0, coord_1.1 - real_coord_1.1);

    let real_coord_target = find_coord_by_id(&wire_grid, target_id).unwrap();
    let (adjusted_x_target, adjusted_y_target) =
        (real_coord_target.0 + diff_x, real_coord_target.1 + diff_y);

    println!(
        "Part 2: sum of outputs {},{}",
        adjusted_x_target, adjusted_y_target
    )
}

fn parse_input(input: Vec<String>) -> HashMap<i32, HashSet<i32>> {
    let mut nodes_connections = HashMap::new();

    for line in input {
        let (origin, targets) = line.split_once("-").unwrap();

        let origin = i32::from_str_radix(origin, 10).unwrap();

        let target_list: Vec<i32> = targets
            .split(",")
            .map(|val| i32::from_str_radix(val, 10).unwrap())
            .collect();

        // forward connection
        let connections: &mut HashSet<i32> = nodes_connections.entry(origin).or_default();
        target_list.iter().for_each(|&neighbor| {
            connections.insert(neighbor);
        });

        // reverse direction connection
        target_list.iter().for_each(|&neighbor| {
            let neighbor_conn: &mut HashSet<i32> = nodes_connections.entry(neighbor).or_default();
            neighbor_conn.insert(origin);
        });
    }

    nodes_connections
}

fn generate_grid(nodes_connections: &HashMap<i32, HashSet<i32>>) -> Vec<Vec<i32>> {
    // corners
    let nodes_with_two_conns: HashMap<i32, HashSet<i32>> = nodes_connections
        .clone()
        .into_iter()
        .filter(|(_, conns)| conns.len() == 2)
        .collect();

    // edges
    let nodes_with_three_conns: HashMap<i32, HashSet<i32>> = nodes_connections
        .clone()
        .into_iter()
        .filter(|(_, conns)| conns.len() == 3)
        .collect();

    let mut visited_nodes = HashSet::new();

    let (&first_node, node_conns) = nodes_with_two_conns.iter().next().unwrap();

    let first_conn = node_conns.iter().next().unwrap().clone();

    // start with a corner up until we find another corner
    visited_nodes.insert(first_node);
    visited_nodes.insert(first_conn);
    let mut line = vec![first_node, first_conn];

    let mut curr_node_connections = nodes_with_three_conns.get(&first_conn).unwrap();

    loop {
        let next_edge = find_next_edge(
            line.last().cloned().unwrap(),
            curr_node_connections,
            &visited_nodes,
            &nodes_with_three_conns,
            &nodes_with_two_conns,
        );

        line.push(next_edge);
        visited_nodes.insert(next_edge);

        // found a corner
        if nodes_with_two_conns.contains_key(&next_edge) {
            break;
        }

        curr_node_connections = nodes_with_three_conns.get(&next_edge).unwrap();
    }

    // the problem description says that the wires make a square, so
    // the line len is equal to the height
    let side_len = line.len();

    let mut wire_map = Vec::new();
    wire_map.push(line);

    // iterate over each line
    for _ in 1..side_len {
        let previous_line = wire_map.last().unwrap().clone();
        let mut curr_line = Vec::new();

        // first node on line
        let first_node_prev_line = previous_line.first().unwrap();
        let first_node_curr_line = nodes_connections
            .get(first_node_prev_line)
            .map(|conns| {
                conns
                    .iter()
                    .filter(|neighbor| !visited_nodes.contains(neighbor))
                    .next()
                    .unwrap()
            })
            .unwrap()
            .clone();

        visited_nodes.insert(first_node_curr_line);
        curr_line.push(first_node_curr_line);

        for &top_node in previous_line.get(1..).unwrap() {
            let left_node = curr_line.last().unwrap().clone();
            let next_node =
                find_next_node_in_line(left_node, top_node, &visited_nodes, nodes_connections);

            curr_line.push(next_node);
            visited_nodes.insert(next_node);
        }

        wire_map.push(curr_line);
    }

    wire_map
}

fn find_next_edge(
    curr_node: i32,
    curr_node_conns: &HashSet<i32>,
    visited_nodes: &HashSet<i32>,
    candidates_edges: &HashMap<i32, HashSet<i32>>,
    candidates_corners: &HashMap<i32, HashSet<i32>>,
) -> i32 {
    // edge nodes has 3 connections, one visited, on internal and the
    // next one.
    curr_node_conns
        .iter()
        .cloned()
        .filter(|neighbor| !visited_nodes.contains(neighbor))
        .find(|neighbor| {
            candidates_edges.contains_key(neighbor) || candidates_corners.contains_key(neighbor)
        })
        .unwrap()
}

fn find_next_node_in_line(
    left_node: i32,
    top_node: i32,
    visited_nodes: &HashSet<i32>,
    nodes_connections: &HashMap<i32, HashSet<i32>>,
) -> i32 {
    *nodes_connections
        .iter()
        .filter(|(node, _)| !visited_nodes.contains(*node))
        .filter(|(_, neighbors)| neighbors.contains(&left_node) && neighbors.contains(&top_node))
        .map(|(node, _)| node)
        .next()
        .unwrap()
}

fn print_grid(wire_grid: &Vec<Vec<i32>>) {
    for line in wire_grid {
        for c in line {
            match c {
                val @ (1 | 2 | 3) => print!("{val}"),
                _ => print!("."),
            }
        }
        println!()
    }
}

fn rotate_grid(original: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut rotated_grid = Vec::new();

    for i in 0..original.len() {
        let line = original
            .iter()
            .rev()
            .map(|original_line| original_line[i])
            .collect();

        rotated_grid.push(line);
    }

    rotated_grid
}

fn flip_grid_vertical(original: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    original.into_iter().rev().collect()
}

fn grid_matches_ref(
    grid: &Vec<Vec<i32>>,
    expected_coord_1: (i32, i32),
    expected_coord_2: (i32, i32),
    expected_coord_3: (i32, i32),
) -> bool {
    let real_coord_1 = find_coord_by_id(grid, 1).unwrap();
    let (diff_x, diff_y) = (
        expected_coord_1.0 - real_coord_1.0,
        expected_coord_1.1 - real_coord_1.1,
    );

    let real_coord_2 = find_coord_by_id(grid, 2).unwrap();
    let (adjusted_x_2, adjusted_y_2) = (real_coord_2.0 + diff_x, real_coord_2.1 + diff_y);

    let real_coord_3 = find_coord_by_id(grid, 3).unwrap();
    let (adjusted_x_3, adjusted_y_3) = (real_coord_3.0 + diff_x, real_coord_3.1 + diff_y);

    adjusted_x_2 == expected_coord_2.0
        && adjusted_y_2 == expected_coord_2.1
        && adjusted_x_3 == expected_coord_3.0
        && adjusted_y_3 == expected_coord_3.1
}

fn find_coord_by_id(grid: &Vec<Vec<i32>>, id: i32) -> Option<(i32, i32)> {
    for (y, line) in grid.iter().enumerate() {
        for (x, &val) in line.iter().enumerate() {
            if val == id {
                return Some((x as i32, y as i32));
            }
        }
    }
    None
}

#[test]
fn test_example() {
    use common::{read_example_input, read_example_output};

    let ex_nums = [1];

    for ex in ex_nums {
        println!("======================");
        println!("running example: {ex}");

        let input = read_example_input(DAY_NUMBER, ex).unwrap();

        let conn_map = parse_input(input);
        let wire_grid = generate_grid(&conn_map);

        let len = wire_grid.len();

        println!("======================");
    }
}
