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

fn reduce_index(n: usize, l0: usize) -> usize {
    if n < l0 {
        panic!("Cannot reduce");
    }
    let n_prime = n - l0;
    let b = -1f64;
    let c = -2f64 * n_prime as f64;
    let r_dec = (-b + f64::sqrt(b * b - 4f64 * c)) / 2f64;
    let r = r_dec.floor() as usize;
    let i = n_prime - r * (r - 1) / 2;
    assert!(i < r);
    let new = r * 2 - 2 - i;
    assert!(new < n);
    new
}

fn solve(input: Input) -> String {
    let seed_chars = input.seed.chars().collect::<Vec<_>>();
    let mut final_password = String::new();
    for i in (input.start - 1)..(input.start + input.length - 1) {
        let mut n = i;
        while n >= input.seed.len() {
            n = reduce_index(n, input.seed.len());
        }
        final_password += &seed_chars[n].to_string();
    }
    final_password
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let input = parse(buf_reader);
    println!("{input:?}");
    let solution1 = solve(input.clone());
    println!("{solution1}");
    let input2 = Input {
        seed: input.seed,
        start: input.start + 100000000000000,
        length: input.length,
    };
    let solution2 = solve(input2);
    println!("{solution2}");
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
