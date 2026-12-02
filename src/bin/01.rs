use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counter = HashMap::new();
    let mut count: usize = 0;
    for line in input.lines() {
        count += 1;
        let n: i32 = line.parse().ok()?; // returns None if a line isn't a number
        *counter.entry(n).or_insert(0usize)+=1;
    }
    let mut matrix: Vec<Vec<i32>> = vec![Vec::new(); count+1];
    // println!("{:#?}", counter);\
    let mut max = 0;
    for (k, v) in &counter {
        matrix[*v].push(*k);
        max = max.max(*v);
    }

    let mut prod = 1;
    let mut taken = 0;
    'outer: for bucket in matrix[..=max].iter().rev() {
        for &n in bucket {
            prod *= n as u64;
            taken += 1;
            if taken == 3 {
                break 'outer;
            }
        }
    }
    // first bucket visited is non-empty
    return Some(prod);
}


pub fn part_two(input: &str) -> Option<u64> {
    let mut counter = HashMap::new();
    let mut count: usize = 0;
    for line in input.lines() {
        count += 1;
        let n: i32 = line.parse().ok()?; // returns None if a line isn't a number
        *counter.entry(n).or_insert(0usize)+=1;
    }
    let mut matrix: Vec<Vec<i32>> = vec![Vec::new(); count];
    // println!("{:#?}", counter);\
    let mut min = count ;
    for (k, v) in &counter {
        matrix[*v-1].push(*k);
        min = min.min(*v-1);
    }
    // println!("{}", count);
    // println!("{:?}", matrix);
    // println!("{:?}", matrix[min]);
    // println!("{:?}", matrix);
    let mut prod = 1;
    let mut taken = 0;
    'outer: for bucket in matrix[min..].iter() {
        // println!("{:?}", bucket);
        for &n in bucket {
            // println!("{:?}", taken);
            prod *= n as u64;
            taken += 1;
            if taken == 3 {
                break 'outer;
            }
        }
    }
    // first bucket visited is non-empty
    return Some(prod);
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
