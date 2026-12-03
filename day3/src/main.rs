use std::cmp::min;
use std::env;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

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

    println!("{:?}", solve1(arr.clone()));

    println!("{:?}", solve2(arr));
}

fn solve1(arr: Vec<Vec<bool>>) -> u32 {
    let height = arr.len();
    let width = arr[0].len();
    assert!(arr.iter().all(|x| x.len() == width));

    let mut total = 0;

    for y1 in 0..height {
        for x1 in 0..width {
            for side in 1..min(width - x1, height - y1) {
                let x2 = x1 + side;
                let y2 = y1 + side;
                if arr[y1][x1] & arr[y1][x2] & arr[y2][x1] & arr[y2][x2] {
                    total += 1;
                }
            }
        }
    }
    total
}

fn solve2(arr: Vec<Vec<bool>>) -> u32 {
    let height = arr.len();
    let width = arr[0].len();
    assert!(arr.iter().all(|x| x.len() == width));

    let mut total = 0;

    for y1 in 0..height {
        for x1 in 0..width {
            for side_x in 1..min(width - x1, height - y1) {
                for side_y in 0..min(height - y1, x1 + 1) {
                    let x2 = x1 + side_x;
                    let y2 = y1 + side_y;
                    let x3 = x1 - side_y;
                    let y3 = y1 + side_x;
                    let x4 = x2 - side_y;
                    let y4 = y2 + side_x;
                    if (x3 < width) & (y3 < height) & (x4 < width) & (y4 < height) {
                        if arr[y1][x1] & arr[y2][x2] & arr[y3][x3] & arr[y4][x4] {
                            total += 1;
                        }
                    }
                }
            }
        }
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            solve1(parse(
                "#...# ..... ..... ..... #...# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
        assert_eq!(
            solve1(parse(
                ".#..# ..... ..... .#..# ..... "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
        assert_eq!(
            solve1(parse(
                "..... ..... .##.. .##.. ..... "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
        assert_eq!(
            solve1(parse(
                "#.### .##.# ##.## .#.#. .##.# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            solve1(parse("#..# .##. .##. #..# ".replace(" ", "\n").as_bytes())),
            2
        );
        assert_eq!(
            solve1(parse(
                "#...# ..... ..#.# ..... #.#.# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            2
        );
        assert_eq!(
            solve1(parse(
                "#...#.. ....... ..#...# ....... #...#.. ....... ..#...# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            2
        );
        assert_eq!(
            solve1(parse(
                ".##.. .##.# ..... #.##. ..##. "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            2
        );
    }

    #[test]
    fn test3() {
        assert_eq!(
            solve1(parse(
                "#.#.# ..... #.#.# ..... #.#.# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            5
        );
        assert_eq!(
            solve1(parse(
                "##### ##### ##### ##### ##### "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            30
        );
    }

    #[test]
    fn test4() {
        assert_eq!(
            solve2(parse(
                "#...# ..... ..... ..... #...# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
        assert_eq!(
            solve2(parse(
                ".#... ....# ..... #.... ...#. "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
        assert_eq!(
            solve2(parse(
                "..#.. ..... #...# ..... ..#.. "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
        assert_eq!(
            solve2(parse(
                "....#.. ....... #...... ....... ......# ....... ..#.... "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            1
        );
    }

    #[test]
    fn test5() {
        assert_eq!(
            solve2(parse(
                "#..#..# ....... ....... #..#..# ....... ....... #..#..# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            6
        );
        assert_eq!(
            solve2(parse(
                "..#.... ....#.. .#....# ...#... #....#. ..#.... ....#.. "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            6
        );
    }

    #[test]
    fn test6() {
        assert_eq!(
            solve2(parse(
                "#.### .##.# ##.## .#.#. .##.# "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            5
        );
        assert_eq!(
            solve2(parse(
                "####### ####### ####### ####### ####### ####### ####### "
                    .replace(" ", "\n")
                    .as_bytes()
            )),
            196
        );
    }
}
