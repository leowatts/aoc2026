use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::{BufReader, Read};

#[derive(Debug, Copy, Clone)]
enum Button {
    Const(u32),
    Mult(u32),
    Div(u32),
    Repl(u32, u32),
    Oct,
}

fn apply_button(button: &Button, value: u32) -> u32 {
    let new_value = match button {
        Button::Const(other) => value * 10 + other,
        Button::Mult(other) => value * other,
        Button::Div(other) => value / other,
        Button::Repl(other_target, other_replacement) => {
            // Need a special case for if screen shows zero
            if (value == 0) & (*other_target == 0) {
                return *other_replacement;
            }
            let mut old_value = value;
            let mut new_value = 0;
            let mut mult = 1;
            while old_value != 0 {
                let digit = old_value % 10;
                new_value += mult
                    * if digit == *other_target {
                        *other_replacement
                    } else {
                        digit
                    };
                mult *= 10;
                old_value /= 10;
            }
            new_value
        }
        Button::Oct => {
            let mut old_value = value;
            let mut new_value = 0;
            let mut mult = 1;
            while old_value != 0 {
                let digit = old_value % 8;
                new_value += mult * digit;
                mult *= 10;
                old_value /= 8;
            }
            new_value
        }
    };
    // Limit display to 4 digits
    if new_value < 10000 { new_value } else { value }
}

#[derive(Debug, Copy, Clone)]
enum Operation {
    Const,
    Mult,
    Div,
    Repl(u32),
}

#[derive(Debug, Copy, Clone)]
enum ParsingState {
    Initial,
    Start,
    Op(Operation, u32),
    IntoRepl(u32),
    Oct,
    Bksp,
}

/// Parse a string of bytes into a vector of buttons. This function is overly lenient, accepting many invalid strings. e.g. `"[o asdf\n]"` is a valid `[oct]` button.
fn parse(bytes: impl IntoIterator<Item = u8>) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut state = ParsingState::Initial;
    for b in bytes {
        state = match (state, b) {
            (ParsingState::Initial, b'[') => ParsingState::Start,
            (ParsingState::Start, b'*') => ParsingState::Op(Operation::Mult, 0),
            (ParsingState::Start, b'/') => ParsingState::Op(Operation::Div, 0),
            (ParsingState::Start, b'o') => ParsingState::Oct,
            (ParsingState::Start, b'b') => ParsingState::Bksp,
            (ParsingState::Start, d @ b'0'..=b'9') => {
                ParsingState::Op(Operation::Const, (d - b'0') as u32)
            }
            (ParsingState::Op(op, current), d @ b'0'..=b'9') => {
                ParsingState::Op(op, current * 10 + ((d - b'0') as u32))
            }
            (ParsingState::Op(Operation::Const, current), b'-') => ParsingState::IntoRepl(current),
            (ParsingState::IntoRepl(current), b'>') => {
                ParsingState::Op(Operation::Repl(current), 0)
            }
            (ParsingState::Oct, b'a'..=b'z') => ParsingState::Oct,
            (ParsingState::Bksp, b'a'..=b'z') => ParsingState::Bksp,
            (ParsingState::Op(op, current), b']') => {
                buttons.push(match op {
                    Operation::Const => Button::Const(current),
                    Operation::Mult => Button::Mult(current),
                    Operation::Div => Button::Div(current),
                    Operation::Repl(from) => Button::Repl(from, current),
                });
                ParsingState::Initial
            }
            (ParsingState::Oct, b']') => {
                buttons.push(Button::Oct);
                ParsingState::Initial
            }
            (ParsingState::Bksp, b']') => {
                buttons.push(Button::Div(10));
                ParsingState::Initial
            }
            (state, b' ' | b'\n') => state,
            (state, b) => panic!("Failed to process {b} at state {state:?}"),
        };
    }
    buttons
}

fn solve(buttons: Vec<Button>) -> Vec<u32> {
    let mut reachable = HashSet::new();
    let mut round_totals = Vec::new();
    reachable.insert(0);
    loop {
        let new_total: u32 = reachable.iter().sum();
        if let Some(last_total) = round_totals.last() {
            if new_total == *last_total {
                break;
            }
        }
        round_totals.push(new_total);
        let prev_reachable: Vec<u32> = reachable.iter().cloned().collect();
        for num in prev_reachable {
            for button in buttons.iter() {
                reachable.insert(apply_button(button, num));
            }
        }
    }
    round_totals
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let file = File::open(&args[1]).unwrap();
    let buf_reader = BufReader::new(file);
    let round_totals = solve(parse(buf_reader.bytes().map(|b| b.unwrap())));
    for (i, total) in round_totals.iter().enumerate() {
        println!("Round {i}: {total}");
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn unit_const() {
        assert_eq!(apply_button(&Button::Const(3), 0), 3);
        assert_eq!(apply_button(&Button::Const(3), 3), 33);
    }

    #[test]
    fn unit_mult() {
        assert_eq!(apply_button(&Button::Mult(11), 0), 0);
        assert_eq!(apply_button(&Button::Mult(11), 123), 1353);
    }

    #[test]
    fn unit_div() {
        assert_eq!(apply_button(&Button::Div(7), 118), 16);
        assert_eq!(apply_button(&Button::Div(7), 16), 2);
    }

    #[test]
    fn unit_repl() {
        assert_eq!(apply_button(&Button::Repl(1, 8), 101), 808);
        assert_eq!(apply_button(&Button::Repl(0, 8), 0), 8);
        assert_eq!(apply_button(&Button::Repl(1, 8), 234), 234);
    }

    #[test]
    fn unit_oct() {
        assert_eq!(apply_button(&Button::Oct, 123), 173);
        assert_eq!(apply_button(&Button::Oct, 173), 255);

        assert_eq!(apply_button(&Button::Oct, 0), 0);
    }

    #[test]
    fn unit_bksp() {
        // We parse bksp as a Div(10)
        assert_eq!(apply_button(&Button::Div(10), 26), 2);
        assert_eq!(apply_button(&Button::Div(10), 2), 0);

        assert_eq!(apply_button(&Button::Div(10), 0), 0);
    }

    #[test]
    fn test1() {
        let test_solution = solve(parse("[9] [*9] [/2] [1->9] [oct] [bksp]".bytes()));
        assert_eq!(test_solution[3], 4268);
        assert_eq!(*test_solution.last().unwrap(), 35332647);
    }
}
