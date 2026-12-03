use std::cmp::min;
use std::env;
use std::fmt::Display;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

#[derive(Debug, Copy, Clone)]
struct Solution {
    part_1: u32,
    part_2: u32,
}

impl Display for Solution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "Part 1: {}\nPart 2: {}", self.part_1, self.part_2)
    }
}

fn parse(buf_read: impl BufRead) -> Vec<Vec<bool>> {
    buf_read
        .lines()
        .map(|line| {
            line.unwrap()
                .bytes()
                .map(|c| match c {
                    b'.' => false,
                    b'#' => true,
                    _ => panic!(),
                })
                .collect()
        })
        .collect()
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let arr = parse(buf_reader);

    println!("{}", solve(arr));
}

fn solve(arr: Vec<Vec<bool>>) -> Solution {
    let height = arr.len();
    let width = arr[0].len();
    assert!(arr.iter().all(|x| x.len() == width));

    let mut total = 0;
    let mut total_on_grid = 0;

    for y1 in 0..height {
        for x1 in 0..width {
            if arr[y1][x1] {
                for side_x in 1..min(width - x1, height - y1) {
                    for side_y in 0..min(height - y1, x1 + 1) {
                        let x2 = x1 + side_x;
                        let y2 = y1 + side_y;
                        let x3 = x1 - side_y;
                        let y3 = y1 + side_x;
                        let x4 = x2 - side_y;
                        let y4 = y2 + side_x;
                        if (x4 < width) & (y4 < height) {
                            if arr[y2][x2] & arr[y3][x3] & arr[y4][x4] {
                                total += 1;
                                if side_y == 0 {
                                    total_on_grid += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Solution {
        part_1: total_on_grid,
        part_2: total,
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            solve(parse(
                "#...# ..... ..... ..... #...# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            1
        );
        assert_eq!(
            solve(parse(
                ".#..# ..... ..... .#..# ..... "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            1
        );
        assert_eq!(
            solve(parse(
                "..... ..... .##.. .##.. ..... "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            1
        );
        assert_eq!(
            solve(parse(
                "#.### .##.# ##.## .#.#. .##.# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            1
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            solve(parse("#..# .##. .##. #..# ".replace(" ", "\n").as_bytes())).part_1,
            2
        );
        assert_eq!(
            solve(parse(
                "#...# ..... ..#.# ..... #.#.# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            2
        );
        assert_eq!(
            solve(parse(
                "#...#.. ....... ..#...# ....... #...#.. ....... ..#...# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            2
        );
        assert_eq!(
            solve(parse(
                ".##.. .##.# ..... #.##. ..##. "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            2
        );
    }

    #[test]
    fn test3() {
        assert_eq!(
            solve(parse(
                "#.#.# ..... #.#.# ..... #.#.# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            5
        );
        assert_eq!(
            solve(parse(
                "##### ##### ##### ##### ##### "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_1,
            30
        );
    }

    #[test]
    fn test4() {
        assert_eq!(
            solve(parse(
                "#...# ..... ..... ..... #...# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            1
        );
        assert_eq!(
            solve(parse(
                ".#... ....# ..... #.... ...#. "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            1
        );
        assert_eq!(
            solve(parse(
                "..#.. ..... #...# ..... ..#.. "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            1
        );
        assert_eq!(
            solve(parse(
                "....#.. ....... #...... ....... ......# ....... ..#.... "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            1
        );
    }

    #[test]
    fn test5() {
        assert_eq!(
            solve(parse(
                "#..#..# ....... ....... #..#..# ....... ....... #..#..# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            6
        );
        assert_eq!(
            solve(parse(
                "..#.... ....#.. .#....# ...#... #....#. ..#.... ....#.. "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            6
        );
    }

    #[test]
    fn test6() {
        assert_eq!(
            solve(parse(
                "#.### .##.# ##.## .#.#. .##.# "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            5
        );
        assert_eq!(
            solve(parse(
                "####### ####### ####### ####### ####### ####### ####### "
                    .replace(" ", "\n")
                    .as_bytes()
            ))
            .part_2,
            196
        );
    }
}
