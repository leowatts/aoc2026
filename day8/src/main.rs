use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, Clone)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn parse(buf_read: impl BufRead) -> Input {
    let mut lines = buf_read.lines();
    let seed = lines.next().unwrap().unwrap()[6..].to_owned();
    let start = lines.next().unwrap().unwrap()[16..]
        .to_owned()
        .parse()
        .unwrap();
    let length = lines.next().unwrap().unwrap()[17..]
        .to_owned()
        .parse()
        .unwrap();
    Input {
        seed,
        start,
        length,
    }
}

fn solve(input: Input) -> String {
    let mut acc = input.seed;
    let end = input.start + input.length - 1;
    for i in 0.. {
        let addition = acc[i..(i * 2 + 1)]
            .to_owned()
            // https://stackoverflow.com/questions/27996430/reversing-a-string-in-rust
            .chars()
            .rev()
            .collect::<String>();
        acc += &addition;
        if acc.len() >= end {
            return acc[(input.start - 1)..end].to_owned();
        }
    }
    unreachable!();
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let input = parse(buf_reader);
    println!("{input:?}");
    let solution = solve(input);
    println!("{solution}")
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            solve(Input {
                seed: "abcde".to_owned(),
                start: 60,
                length: 8
            }),
            "dceacbed"
        );
    }
}
