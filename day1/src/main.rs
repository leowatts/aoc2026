use hashbag::HashBag;
use std::collections::BTreeSet;
use std::env;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);

    println!("{:?}", solve(buf_reader));
}

fn solve(buf_read: impl BufRead) -> (u32, u32) {
    let sorted_id_counts = buf_read
        .lines()
        .map(|line| line.unwrap().parse::<u32>().unwrap())
        .collect::<HashBag<_>>()
        .drain()
        .map(|(el, count)| (count, el)) // Invert order so that entries get ordered by count in default impl of PartialOrd/Ord for tuple
        .collect::<BTreeSet<_>>();
    let answer1 = sorted_id_counts
        .iter()
        .rev()
        .take(3)
        .map(|(_, el)| el)
        .cloned()
        .reduce(|acc, el| acc * el)
        .unwrap();
    let answer2 = sorted_id_counts
        .iter()
        .take(3)
        .map(|(_, el)| el)
        .cloned()
        .reduce(|acc, el| acc * el)
        .unwrap();

    (answer1, answer2)
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            solve(
                r"57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76 "
                    .replace(" ", "\n")
                    .as_bytes(),
            ),
            (186276, 193050)
        )
    }
}
