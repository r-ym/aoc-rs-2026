use std::{
    collections::{HashMap, HashSet},
    ptr::hash,
};

advent_of_code::solution!(3);

fn create_pair(l: usize, r: usize) -> Option<((usize, usize), (usize, usize))> {
    return Some(((1, 1), (1, 1)));
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut t = 0;
    let mut hash_check: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (y, line) in input.lines().enumerate() {
        let mut seen: Vec<usize> = Vec::new();
        let mut need: HashMap<usize, u64> = HashMap::new();
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                if let Some(n) = need.get(&x) {
                    t += n;
                }

                if let Some(keys) = hash_check.get(&(y, x)) {
                    for &k in keys {
                        *need.entry(k).or_insert(0) += 1;
                    }
                }

                for s in seen.iter() {
                    let d = x - s;
                    hash_check.entry((y + d, *s)).or_default().push(x);
                }
                seen.push(x);
            }
        }
    }
    return Some(t);
}

fn return_quadrant_iterator(past_grid: Vec<(usize, usize)>, y: usize, x: usize, part_left: bool) {}

fn in_grid(r: isize, c: isize, m: usize, n: usize) -> Option<(usize, usize)> {
    (r >= 0 && c >= 0 && (r as usize) < m && (c as usize) < n).then_some((r as usize, c as usize))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut t: u64 = 0;
    // let mut hash_check: HashMap<(usize, usize), HashMap<(usize, usize), (usize, usize)>> =
    // HashMap::new();
    let grid: Vec<&str> = input.lines().collect();
    let (m, n) = (grid.len(), grid[0].len());
    let mut past_seen: Vec<(usize, usize)> = Vec::new();
    let mut pre_need: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
    let mut need: HashMap<(usize, usize), u64> = HashMap::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != '#' {
                continue;
            }
            let cur = (y, x);
            if let Some(n) = need.get(&cur) {
                t += n;
            }

            if let Some(keys) = pre_need.remove(&cur) {
                for k in keys {
                    *need.entry(k).or_insert(0) += 1;
                }
            }

            // for s in seen.iter() {
            //     let d = x - s;
            //     pre_need.entry((y + d, *s)).or_default().push((y + d, x));
            // }

            for &(py, px) in &past_seen {
                let (dy, dx) = (y as isize - py as isize, x as isize - px as isize);
                // or slice a row range, see below
                for (rx, ry) in [(dy, -dx), (-dy, dx)] {
                    let Some(c1) = in_grid(py as isize + ry, px as isize + rx, m, n) else {
                        continue;
                    };
                    let Some(c2) = in_grid(y as isize + ry, x as isize + rx, m, n) else {
                        continue;
                    };
                    if c1 <= cur || c2 <= cur {
                        continue;
                    }
                    let (first, second) = if c1 < c2 { (c1, c2) } else { (c2, c1) };
                    pre_need.entry(first).or_default().push(second);
                }
            }
            past_seen.push(cur);
        }
        // past_seen.extend(seen.iter().map(|&c| (y, c)))
    }
    return Some(t);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
