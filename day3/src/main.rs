use std::env;
use std::fmt::Display;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

#[derive(Debug, Clone)]
struct Input {
    points: Vec<(usize, usize)>,
    map: Vec<Vec<bool>>,
    height: usize,
}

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

fn parse(buf_read: impl BufRead) -> Input {
    let mut points = Vec::new();
    let map = buf_read
        .lines()
        .enumerate()
        .map(|(y, line)| {
            line.unwrap()
                .bytes()
                .enumerate()
                .map(|(x, c)| match c {
                    b'.' => false,
                    b'#' => {
                        // Unfortunately this breaks the nice pure functional style but it's the best I can think of
                        points.push((x, y));
                        true
                    }
                    _ => panic!(),
                })
                .collect::<Vec<bool>>()
        })
        .collect::<Vec<_>>();
    let height = map.len();
    let width = map[0].len();
    assert!(map.iter().all(|x| x.len() == width));
    Input {
        points,
        map,
        height,
    }
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let arr = parse(buf_reader);

    println!("{}", solve(arr));
}

fn solve(
    Input {
        points,
        map,
        height,
    }: Input,
) -> Solution {
    let mut total = 0;
    let mut total_on_grid = 0;
    for p1 in 0..points.len() {
        for p2 in 0..p1 {
            let (x1, y1) = points[p1];
            let (x2, y2) = points[p2];
            let side_y = y1 - y2;
            if (x1 > x2) & (x2 >= side_y) & (x1 >= side_y) {
                let side_x = x1 - x2;
                if (height - y1 > side_x) & (height - y2 > side_x) {
                    let x3 = x1 - side_y;
                    let y3 = y1 + side_x;
                    let x4 = x2 - side_y;
                    let y4 = y2 + side_x;
                    if map[y3][x3] & map[y4][x4] {
                        total += 1;
                        if side_y == 0 {
                            total_on_grid += 1;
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
