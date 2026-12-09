use std::{
    collections::{HashMap, HashSet},
    env,
    fs::File,
    io::{BufRead, BufReader},
};

use ndarray::{Array1, Array2};
use ndarray_linalg::LeastSquaresSvd;
use regex::Regex;

#[derive(Debug, Clone)]
enum LocationInfo {
    Exact {
        id: String,
        pos: [i32; 2],
    },
    Relative {
        to: String,
        from: String,
        pos: [i32; 2],
    },
    Midpoint {
        mid: String,
        left: String,
        right: String,
    },
}

fn parse(buf_read: impl BufRead) -> Vec<LocationInfo> {
    let mut input = Vec::new();
    let exact_re = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
    let relative_re = Regex::new(r"([A-Z]+) is ([\d\+\-]+),([\d\+\-]+) from ([A-Z]+)").unwrap();
    let midpoint_re = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    for line in buf_read.lines() {
        let line = line.unwrap();
        if let Some(re_match) = exact_re.captures(&line) {
            let id = re_match.get(1).unwrap().as_str();
            let x = re_match.get(2).unwrap().as_str().parse().unwrap();
            let y = re_match.get(3).unwrap().as_str().parse().unwrap();
            input.push(LocationInfo::Exact {
                id: id.to_owned(),
                pos: [x, y],
            });
        } else if let Some(re_match) = relative_re.captures(&line) {
            let id = re_match.get(1).unwrap().as_str();
            let x = re_match.get(2).unwrap().as_str().parse().unwrap();
            let y = re_match.get(3).unwrap().as_str().parse().unwrap();
            let other_id = re_match.get(4).unwrap().as_str();
            input.push(LocationInfo::Relative {
                to: id.to_owned(),
                from: other_id.to_owned(),
                pos: [x, y],
            });
        } else if let Some(re_match) = midpoint_re.captures(&line) {
            let id = re_match.get(1).unwrap().as_str();
            let other_id1 = re_match.get(2).unwrap().as_str();
            let other_id2 = re_match.get(3).unwrap().as_str();
            input.push(LocationInfo::Midpoint {
                mid: id.to_owned(),
                left: other_id1.to_owned(),
                right: other_id2.to_owned(),
            });
        }
    }
    input
}

fn solve(input: &[LocationInfo], dimension: usize) -> HashMap<String, i32> {
    let all_ids: Vec<String> = input
        .iter()
        .flat_map(|info| match info {
            LocationInfo::Exact { id, pos: _ } => vec![id],
            LocationInfo::Relative { from, to, pos: _ } => vec![from, to],
            LocationInfo::Midpoint { mid, left, right } => vec![mid, left, right],
        })
        .cloned()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let index_to_id: HashMap<usize, String> = all_ids.iter().cloned().enumerate().collect();
    let id_to_index: HashMap<String, usize> = all_ids
        .into_iter()
        .enumerate()
        .map(|(a, b)| (b, a))
        .collect();

    let mut a: Array2<f64> = Array2::zeros((input.len(), id_to_index.len()));
    let mut b: Array1<f64> = Array1::zeros(input.len());
    for (i, info) in input.iter().enumerate() {
        match info {
            LocationInfo::Exact { id, pos } => {
                let index = id_to_index[id];
                a[[i, index]] = 1f64;
                b[i] = pos[dimension] as f64;
            }
            LocationInfo::Relative { to, from, pos } => {
                let to = id_to_index[to];
                let from = id_to_index[from];
                a[[i, to]] = 1f64;
                a[[i, from]] = -1f64;
                b[i] = pos[dimension] as f64;
            }
            LocationInfo::Midpoint { mid, left, right } => {
                let mid = id_to_index[mid];
                let left = id_to_index[left];
                let right = id_to_index[right];
                a[[i, mid]] = 2f64;
                a[[i, left]] = -1f64;
                a[[i, right]] = -1f64;
            }
        }
    }
    let solution = a.least_squares(&mut b).unwrap().solution;
    solution
        .iter()
        .enumerate()
        .map(|(index, pos)| (index_to_id[&index].clone(), pos.round() as i32))
        .collect()
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let input = parse(buf_reader);
    let solution_x = solve(&input, 0);
    let solution_y = solve(&input, 1);
    let pos_shovel = (
        solution_x.get("SHOVEL").unwrap(),
        solution_y.get("SHOVEL").unwrap(),
    );
    println!("{pos_shovel:?}");
    let pos_x = (solution_x.get("X").unwrap(), solution_y.get("X").unwrap());
    println!("{pos_x:?}")
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        let input = parse(include_str!("test_inputs/part1.txt").as_bytes());
        let solution_x = solve(&input, 0);
        let solution_y = solve(&input, 1);
        assert_eq!(*solution_x.get("SHOVEL").unwrap(), 10185);
        assert_eq!(*solution_y.get("SHOVEL").unwrap(), 13797);
    }
}
