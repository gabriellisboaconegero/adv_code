use std::fs::File;
use std::io::Read;
use std::error::Error;

fn parse_input(filename: &str) -> Result<Vec<i32>, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;
    let mut v = vec![0];

    v.append(&mut lines
        .trim()
        .chars()
        .map(|x| match x {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
             _  => -1
        })
        .collect());

    Ok(v)
}

// 0 1 2 3 4 5 0 1 2 3 4 5
// 0 0 1 2 3 4 5
// 0 5 4 3 2 1 0
// 0 1 4 4 5 4
// v[i+1] - v[i] + 6 * (cur >= next)
fn part1(input: &Vec<i32>) -> i32 {
    input
        .windows(2)
        .map(|w| match w { 
            &[cur, next] => next - cur + (6 * (cur >= next) as i32),
            _ => unreachable!(),
        })
        .sum()
}

fn part2(input: &Vec<i32>) -> i32 {
    let mut v = input.clone();
    v.sort();
    let end = v
        .iter()
        .position(|&x| x != 0)
        .unwrap();
    let sub: &mut [i32] = &mut v[end..];
    sub.sort_by(|a, b| b.cmp(a));

    v
        .windows(2)
        .map(|w| match w { 
            &[cur, next] => next - cur + (6 * (cur >= next) as i32),
            _ => unreachable!(),
        })
        .sum()
}

fn main() {
    let filename = "input.txt";
    let input = parse_input(filename).unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
