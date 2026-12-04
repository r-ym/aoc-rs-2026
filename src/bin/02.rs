use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let pattern: Vec<char> = "roygbv".chars().collect();
    let mut dist: HashMap<(char, char), usize> = HashMap::new();
    let n = pattern.len();
    for i in 0..n{
        for j in (i+1)..n{
            let d = j-i;
            dist.insert((pattern[i], pattern[j]), d);
            dist.insert((pattern[j], pattern[i]), n-d);

        }
    }
    // println!("{:#?}", dist);

    let mut distance = 0;
    let chars: Vec<char> = input.trim().chars().collect();
    if chars[0] != 'r'{
        distance += dist[&('r', chars[0])]
    } else {
        distance += 6
    }
    for pair in chars.windows(2) { 
        if pair[0]==pair[1]{
            distance+=6;
            continue;
        }
        let ft = (pair[0], pair[1]);
        // println!("{:?}", ft);
        distance += dist[&ft];
    }
    // println!("{:#?}", dist);
    return Some(distance as u64);

}

pub fn part_two(input: &str) -> Option<u64> {
    let chars: Vec<char> = input.trim().chars().collect();
    
    let mut dist: HashMap<(char, char), usize> = HashMap::new();
    let pattern: Vec<char> = "roygbv".chars().collect();
    let n = pattern.len();
    for i in 0..n{
        for j in (i+1)..n{
            let d = j-i;
            dist.insert((pattern[i], pattern[j]), d);
            dist.insert((pattern[j], pattern[i]), n-d);

        }
    }
    let mut count = HashMap::new();
    for c in chars.iter(){
        *count.entry(c).or_insert(0)+=1;
    }
    let mut prev = pattern[0];
    let mut tot = 0;
    // println!("{:#?}", count);
    for step in 0..n{
        let c = pattern[(n - step) % n];
        println!("{:#?}", c);
        if count.contains_key(&c){
            if prev != c{
                tot += dist[&(prev, c)];
                println!("{:#?}", tot);
            } else {
                tot += 6;
            }
            tot += 6*(count[&c]-1);
            prev = c;
            println!("{:#?}", tot);
        }


    }
    return Some(tot as u64)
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
        assert_eq!(result.unwrap(), 33);
    }
}
