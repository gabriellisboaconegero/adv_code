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

fn part1(input: &InputType) -> i32 {
    let mut res = 0;

    for i in 0..input.len() {
        for j in 0..input[i].len() {
            if input[i][j] == '#' {
                for dx in 1..=i.min(j) {
                    if input[i][j-dx] == '#' &&
                        input[i-dx][j] == '#' &&
                        input[i-dx][j-dx] == '#' {
                            res += 1;
                    }
                }
            }
        }
    }

    res
}

fn part2(input: &InputType) -> i32 {
    let mut res = 0;
    let m = input.len() as i32 - 1;

    for i in 0..input.len() as i32 {
        for j in 0..input[0].len() as i32 {
            if input[i as usize][j as usize] == '#' {
                for di in 0..=i {
                    for dj in 1..=j {
                        let i1 = i - di;
                        let j1 = j - dj;
                        let i2 = i - di - dj;
                        let j2 = j - dj + di;
                        let i3 = i - dj;
                        let j3 = j + di;
                        if 0 <= i1 && j1 <= m &&
                           0 <= i2 && j2 <= m &&
                           0 <= i3 && j3 <= m &&
                           input[i1 as usize][j1 as usize] == '#' &&
                           input[i2 as usize][j2 as usize] == '#' &&
                           input[i3 as usize][j3 as usize] == '#' {
                            res += 1;
                        }
                    }
                }
            }
        }
    }

    res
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
