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

    println!("{:?}", solve1(buf_reader));

    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);

    println!("{:?}", solve2(buf_reader));
}

fn solve1(buf_read: impl BufRead) -> u32 {
    let (_, distance) = buf_read
        .bytes()
        .filter_map(|b| match b.unwrap() {
            b'r' => Some(0),
            b'o' => Some(1),
            b'y' => Some(2),
            b'g' => Some(3),
            b'b' => Some(4),
            b'v' => Some(5),
            _ => None,
        })
        .fold((0, 0), |(current_pos, distance), instr| {
            let added_distance = if current_pos >= instr { 6 } else { 0 } + instr - current_pos;
            (instr, distance + added_distance)
        });
    distance
}

fn solve2(buf_read: impl BufRead) -> u32 {
    let (_, distance) = buf_read
        .bytes()
        .filter_map(|b| match b.unwrap() {
            b'o' => Some(0),
            b'y' => Some(1),
            b'g' => Some(2),
            b'b' => Some(3),
            b'v' => Some(4),
            b'r' => Some(5), // We can reorder the cycle so that red is last. This way, the optimal order is just descending order.
            _ => None,
        })
        .collect::<HashBag<u32>>()
        .into_iter()
        .collect::<BTreeSet<(u32, usize)>>()
        .into_iter()
        .rev()
        .fold((5, 0), |(current_pos, distance), (instr, count)| {
            assert!(current_pos >= instr);
            let added_distance = 6 + instr - current_pos + 6 * ((count as u32) - 1);
            (instr, distance + added_distance)
        });
    distance
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(solve1("roygbv".as_bytes()), 11);
        assert_eq!(solve1("vbgyor".as_bytes()), 30);
        assert_eq!(solve1("vvvvvv".as_bytes()), 35);
    }

    #[test]
    fn test2() {
        assert_eq!(solve2("vrvbvg".as_bytes()), 33);
        assert_eq!(solve2("groovyyoyo".as_bytes()), 55);
        assert_eq!(solve2("roygbvroygbvroygbv".as_bytes()), 103);
    }
}
