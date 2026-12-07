use std::{
    collections::HashMap,
    env,
    fs::File,
    io::{BufRead, BufReader},
};

use nalgebra::Vector2;
use regex::Regex;

use crate::LocationInfo::Exact;

#[derive(Debug, Clone)]
enum LocationInfo {
    Exact(Vector2<i32>),
    Relative(String, Vector2<i32>),
    Midpoint(String, String),
}

fn parse(buf_read: impl BufRead) -> HashMap<String, LocationInfo> {
    let mut input = HashMap::new();
    let exact_re = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
    let relative_re = Regex::new(r"([A-Z]+) is ([\d\+\-]+),([\d\+\-]+) from ([A-Z]+)").unwrap();
    let midpoint_re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    for line in buf_read.lines() {
        let line = line.unwrap();
        if let Some(re_match) = exact_re.captures(&line) {
            let id = re_match.get(1).unwrap().as_str();
            let x = re_match.get(2).unwrap().as_str().parse().unwrap();
            let y = re_match.get(3).unwrap().as_str().parse().unwrap();
            input.insert(id.to_owned(), LocationInfo::Exact(Vector2::new(x, y)));
        } else if let Some(re_match) = relative_re.captures(&line) {
            let id = re_match.get(1).unwrap().as_str();
            let x = re_match.get(2).unwrap().as_str().parse().unwrap();
            let y = re_match.get(3).unwrap().as_str().parse().unwrap();
            let other_id = re_match.get(4).unwrap().as_str();
            input.insert(
                id.to_owned(),
                LocationInfo::Relative(other_id.to_owned(), Vector2::new(x, y)),
            );
        } else if let Some(re_match) = midpoint_re.captures(&line) {
            let id = re_match.get(1).unwrap().as_str();
            let other_id1 = re_match.get(2).unwrap().as_str();
            let other_id2 = re_match.get(3).unwrap().as_str();
            input.insert(
                id.to_owned(),
                LocationInfo::Midpoint(other_id1.to_owned(), other_id2.to_owned()),
            );
        }
    }
    input
}

fn solve(input: &HashMap<String, LocationInfo>) -> HashMap<String, Vector2<i32>> {
    let mut solution: HashMap<String, Vector2<i32>> = HashMap::new();

    for (id, info) in input.iter() {
        if let Exact(pos) = info {
            solution.insert(id.clone(), *pos);
        }
    }

    for (id, info) in input.iter().cycle() {
        if solution.contains_key("SHOVEL") & (solution.len() == 225) {
            return solution;
        }
        match info {
            Exact(_) => {}
            LocationInfo::Relative(other_id, rel) => {
                if let Some(pos) = solution.get(other_id) {
                    solution.insert(id.clone(), pos + rel);
                }
            }
            LocationInfo::Midpoint(other_id1, other_id2) => {
                if let Some(pos1) = solution.get(other_id1) {
                    if let Some(pos2) = solution.get(other_id2) {
                        solution.insert(id.clone(), (pos1 + pos2) / 2);
                    }
                }
            }
        }
    }
    unreachable!();
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let input = parse(buf_reader);
    let solution = solve(&input);
    let pos_shovel = solution.get("SHOVEL").unwrap();
    println!("{pos_shovel:?}");
    println!("{solution:?}")
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        let input = parse(include_str!("test_inputs/part1.txt").as_bytes());
        let solution = solve(&input);
        assert_eq!(*solution.get("SHOVEL").unwrap(), Vector2::new(10185, 13797));
    }
}
