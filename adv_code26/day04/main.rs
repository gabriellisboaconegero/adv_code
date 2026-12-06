use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::env;
use std::process;

type InputType = Vec<Vec<char>>;

fn parse_input(filename: &String) -> Result<InputType, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;
    Ok(lines
        .trim()
        .split('\n')
        .into_iter()
        .map(|row| {
            row.chars().collect()
        })
        .collect())
}

fn match_pattern(a: &[char], b: &[char]) -> bool {
    for i in 0..a.len().min(b.len()) {
        if !(match (a[i], b[i]) {
            ('?', _) => true,
            (_, '?') => true,
            (x, y) => x == y,
        }) { return false; }
    }

    true
}

fn get_min_instructions(row: &Vec<char>) -> usize {
    let mut res = 1;
    'label: for inst_size in 1..=row.len() {
        let chun: Vec<_> = row.chunks(inst_size).collect();
        res = inst_size;

        for (i, a) in chun.iter().enumerate() {
            for b in &chun[i + 1..] {
                if !match_pattern(a, b) { continue 'label; }
            }
        }

        break;
    }
    
    res
}

fn part1(input: &InputType) -> i32 {
    input
        .iter()
        .map(|row| get_min_instructions(row))
        .sum::<usize>() as i32
}

fn part2(input: &InputType) -> i32 {
    get_min_instructions(&input.concat()) as i32
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("[ERRO]: {} <input.txt>", args[0]);
        process::exit(1);
    }
    let filename = args[1].clone();

    let input = parse_input(&filename).unwrap();

    // println!("{:?}", input);
    // println!("{:?}", input.len());
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
