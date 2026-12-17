advent_of_code::solution!(5);
use itertools::Itertools;

// fn app(inp: Vec<usize>, op: usize) -> Option<Vec<usize>> {
//     return None;
// }

// fn mult(inp: Vec<usize>, op: usize) -> Option<Vec<usize>> {
//     return None;
// }

// fn oct(inp: Vec<usize>, op: usize) -> Option<Vec<usize>> {
//     return None;
// }

// fn div(inp: Vec<usize>, op: usize) -> Option<Vec<usize>> {
//     return None;
// }

// fn trans(inp: Vec<usize>, op: usize) -> Option<Vec<usize>> {
//     return None;
// }

// fn bksp(inp: Vec<usize>, op: usize) -> Option<Vec<usize>> {
//     return None;
// }
#[derive(Debug)]
enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(t: &str) -> Button {
        match t {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ if t.starts_with('*') => Button::Mul(t[1..].parse().unwrap()),
            _ if t.starts_with('/') => Button::Div(t[1..].parse().unwrap()),
            _ => match t.split_once("->") {
                Some((a, b)) => Button::Replace(a.to_string(), b.to_string()),
                None => Button::Append(t.to_string()),
            },
        }
    }
    fn apply(&self, v: u64) -> u64 {
        match self {
            Button::Append(a) => format!("{v}{a}").parse().unwrap(),
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace(a, b) => v.to_string().replace(a, b).parse().unwrap(),
            Button::Oct => format!("{v:o}").parse().unwrap(),
            Button::Bksp => v / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut t = 0;
    let buttons: Vec<Button> = input
        .trim()
        .split_whitespace()
        .map(|t| t.trim_matches(['[', ']']))
        .map(Button::parse)
        .collect();
    let all_combos: Vec<Vec<&Button>> = (1..=3)
        .rev()
        .flat_map(|k| buttons.iter().combinations(k))
        .collect();

    for combo in all_combos {
        let mut start = 0;
        println!("{:?}", combo);
        for op in combo {
            start = op.apply(start);
        }
        println!("{}", start);
        t += start;
    }
    return Some(t);
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
