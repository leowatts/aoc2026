use std::env;
use std::fmt::Display;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;
use std::iter::repeat_n;

#[derive(Debug, Clone)]
struct Barcode {
    colors: Vec<Option<u8>>,
}

#[derive(Debug, Clone, Copy)]
struct Solution {
    part_1: u32,
    part_2: u32,
}

impl Display for Solution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "Part 1: {}\nPart 2: {}", self.part_1, self.part_2)
    }
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);

    println!("{}", solve(parse(buf_reader)));
}

fn parse(buf_read: impl BufRead) -> Vec<Barcode> {
    buf_read
        .lines()
        .map(|line| Barcode {
            colors: line
                .unwrap()
                .bytes()
                .map(|b| match b {
                    b'r' => Some(0),
                    b'o' => Some(1),
                    b'y' => Some(2),
                    b'g' => Some(3),
                    b'b' => Some(4),
                    b'v' => Some(5),
                    b'?' => None,
                    _ => panic!(),
                })
                .collect(),
        })
        .collect()
}

fn solve(codes: Vec<Barcode>) -> Solution {
    let part_1 = codes.iter().map(|code| required_len(code) as u32).sum();
    let mega_code = Barcode {
        colors: codes
            .into_iter()
            .map(|code| code.colors)
            .flatten()
            .collect(),
    };
    Solution {
        part_1,
        part_2: required_len(&mega_code) as u32,
    }
}

fn required_len(Barcode { colors }: &Barcode) -> usize {
    for candidate_len in 1..colors.len() {
        let mut candidate: Vec<Option<u8>> = repeat_n(None, candidate_len).collect();
        let mut success_flag = true;
        for i in 0..colors.len() {
            if let Some(color) = colors[i] {
                if let Some(other) = candidate[i % candidate_len] {
                    if color != other {
                        success_flag = false;
                        break;
                    }
                } else {
                    candidate[i % candidate_len] = Some(color);
                }
            }
        }
        if success_flag {
            return candidate_len;
        }
    }
    colors.len()
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            solve(parse(include_str!("test_inputs/part1.txt").as_bytes())).part_1,
            16
        )
    }

    #[test]
    fn test2() {
        assert_eq!(
            solve(parse(include_str!("test_inputs/part2.txt").as_bytes())).part_2,
            16
        )
    }
}
