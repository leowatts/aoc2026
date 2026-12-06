use std::{
    collections::{HashMap, HashSet},
    env,
    fs::File,
    io::{BufRead, BufReader},
    iter::repeat_n,
};

use num::integer::Roots;

#[derive(Debug, Clone)]
struct Input {
    connections: HashMap<usize, HashSet<usize>>,
    width: usize,
}

fn insert_connection(connections: &mut HashMap<usize, HashSet<usize>>, a: usize, b: usize) {
    connections.entry(a).or_default().insert(b);
    connections.entry(b).or_default().insert(a);
}

fn parse(buf_read: impl BufRead) -> Input {
    let mut connections = HashMap::new();
    for line in buf_read.lines() {
        let line = line.unwrap();
        let (p1, p2) = line.split_once("-").unwrap();
        let from_usize = p1.parse().unwrap();
        let tos = p2.split(",");
        for to in tos {
            let to_usize = to.parse().unwrap();
            insert_connection(&mut connections, from_usize, to_usize);
        }
    }
    let width = connections.len().sqrt();

    // Check that there is a square number of IDs
    assert_eq!(width * width, connections.len());
    Input { connections, width }
}

fn solve(input: &Input) -> Vec<usize> {
    // Always use a corner as a start position
    let start_id = *input
        .connections
        .iter()
        .filter(|(_, conns)| conns.len() == 2)
        .map(|(id, _)| id)
        .next()
        .unwrap();

    // Use a flattened board representation
    let mut board: Vec<Option<usize>> = repeat_n(None, input.connections.len()).collect();

    board[0] = Some(start_id);

    let mut on_board = HashSet::new();

    assert!(solve_rec(&input, &mut board, &mut on_board, 1));

    board.into_iter().map(|x| x.unwrap()).collect()
}

fn solve_rec(
    input: &Input,
    board: &mut Vec<Option<usize>>,
    on_board: &mut HashSet<usize>,
    target_idx: usize,
) -> bool {
    let (target_x, target_y) = to_xy(target_idx, input.width);
    let has_left = target_x != 0;
    let has_up = target_y != 0;
    let mut candidates = match (has_left, has_up) {
        (true, true) => input
            .connections
            .get(&board[target_idx - 1].unwrap())
            .unwrap()
            .intersection(
                &input
                    .connections
                    .get(&board[target_idx - input.width].unwrap())
                    .unwrap(),
            )
            .cloned()
            .collect(),
        (true, false) => input
            .connections
            .get(&board[target_idx - 1].unwrap())
            .unwrap()
            .clone(),
        (false, true) => input
            .connections
            .get(&board[target_idx - input.width].unwrap())
            .unwrap()
            .clone(),
        (false, false) => panic!("Cannot solve_rec on top left corner"),
    };
    candidates.retain(|c| !on_board.contains(c));
    for candidate in candidates {
        board[target_idx] = Some(candidate);
        on_board.insert(candidate);
        // Iterate in a diagonal pattern
        // If board is 3x3 then indexes are:
        // 012
        // 345
        // 678
        // We should visit in order:
        // 1,3,2,4,6,5,7,8
        if (target_x == input.width - 1) & (target_y == input.width - 1) {
            return true;
        }
        let new_idx = if target_y == input.width - 1 {
            (target_x + 2) * input.width - 1
        } else if target_x == 0 {
            target_y + 1
        } else {
            target_idx + (input.width - 1)
        };

        if solve_rec(input, board, on_board, new_idx) {
            return true;
        }
        on_board.remove(&candidate);
    }
    return false;
}

fn get_midpoint_of_board(board: &[usize], width: usize) -> usize {
    let halfway = width / 2;
    board[halfway * width + halfway]
}

fn to_xy(coord: usize, width: usize) -> (usize, usize) {
    (coord % width, coord / width)
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let input = parse(buf_reader);
    let solution = solve(&input);

    let midpoint_id = get_midpoint_of_board(&solution, input.width);
    println!("{midpoint_id}");

    let p1 = to_xy(solution.iter().position(|x| *x == 1).unwrap(), input.width);
    let p2 = to_xy(solution.iter().position(|x| *x == 2).unwrap(), input.width);
    let p3 = to_xy(solution.iter().position(|x| *x == 3).unwrap(), input.width);
    let p2026 = to_xy(
        solution.iter().position(|x| *x == 2026).unwrap(),
        input.width,
    );
    println!(
        "Time to solve on paper! Coords:\np1: {p1:?}\np2: {p2:?}\np3: {p3:?}\np2026: {p2026:?}"
    )
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        let input = parse(include_str!("test_inputs/part1.txt").as_bytes());
        assert_eq!(get_midpoint_of_board(&solve(&input), input.width), 6)
    }
}
