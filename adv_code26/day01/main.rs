use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::collections::HashMap;

fn parse_input(filename: &str) -> Result<Vec<i32>, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;
    Ok(lines
        .trim()
        .split('\n')
        .into_iter()
        .map(|x| x.parse::<i32>().unwrap())
        .collect())
}

fn get_hash_map(input: &Vec<i32>) -> HashMap<i32, i32> {
    let mut hm = HashMap::new();

    input
        .iter()
        .for_each(|x| { hm
            .entry(*x)
            .and_modify(|c| *c += 1)
            .or_insert(0);
        });

    hm
}

fn part1(input: &Vec<i32>) -> i32 {
    let hm = get_hash_map(input);

    let mut v: Vec<_> = hm
        .into_iter()
        .collect();
    v.sort_by(|(_, v0), (_, v1)| v1.cmp(v0));

    v
        .iter()
        .take(3)
        .map(|&(k, _)| k)
        .product()
}

fn part2(input: &Vec<i32>) -> i32 {
    let hm = get_hash_map(input);

    let mut v: Vec<_> = hm
        .into_iter()
        .collect();
    v.sort_by(|(_, v0), (_, v1)| v0.cmp(v1));

    v
        .iter()
        .take(3)
        .map(|&(k, _)| k)
        .product()
}

fn main() {
    let filename = "input.txt";
    let input = parse_input(filename).unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
