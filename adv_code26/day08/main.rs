use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::env;
use std::process;
use std::cmp::{Ord, Ordering};
use std::fmt::Debug;

// upper bound
fn bfs<F, Q: Ord + Debug>(a_: i64, b_: i64, q: Q, f: F) -> i64
where
    F: Fn(i64) -> Q
{
    let mut a = a_;
    let mut b = b_;
    let mut m = a+(b-a)/2;

    // search: 6
    // lowerB:   v
    // 0 1 2 3 4 5 6 7 8 9
    // upperB:         ^
    // 1 2 3 4 5 6 6 6 7 8
    while b >= a {
        // println!("(a, b) = {:?}, f(m) = {:?}, q = {:?}", (a, b), f(m), q);
        match f(m).cmp(&q) {
            // Upper bound
            // Ordering::Less | Ordering::Equal => {
            //     a = m + 1;
            // },
            // Ordering::Greater => {
            //     b = m - 1;
            // },

            // Lower bound
            Ordering::Less => {
                a = m + 1;
            },
            Ordering::Greater | Ordering::Equal => {
                b = m - 1;
            },
        }

        m = a+(b-a)/2;
    }

    a
}

type InputType = (Vec<char>, i64, i64);

fn parse_input(filename: &String) -> Result<InputType, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;

    let [seed, start, length, ..] = lines
        .trim()
        .split('\n')
        .into_iter()
        .map(|x| x.split(": ").collect::<Vec<_>>()[1])
        .collect::<Vec<_>>()[..] else {unreachable!();};

    Ok((
            seed.chars().collect(),
            start.parse::<i64>()?,
            length.parse::<i64>()?
    ))
}

fn func(x: i64, seed_len: i64) -> i64 {
    seed_len + (x * (x + 1)) / 2
}

fn resolve(seed: &Vec<char>, start: i64, length: i64) -> String {
    let seed_len = seed.len() as i64;
    let mut res: Vec<char> = Vec::new();
    let limit = 100000000;

    for i in start..start+length {
        let mut q = i;
        let mut v = bfs(0, limit, q, |x| func(x, seed_len));
        while v > 0 {
            // println!("{} {} {}", v, q, v+func(v, seed_len)-q);
            q = v+func(v, seed_len)-q;
            v = bfs(0, limit, q, |x| func(x, seed_len));
        }
        // println!("{} {} {}", v, q, v+func(v, seed_len)-q);

        res.push(seed[(q-1) as usize]);
        // println!("{}", seed[(q-1) as usize]);

    }

    res.iter().collect()

}

fn part1(input: &InputType) -> String {
    let (seed, start, length) = input;
    resolve(seed, *start, *length)
}

fn part2(input: &InputType) -> String {
    let (seed, start, length) = input;
    resolve(seed, *start+100000000000000, *length)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("[ERRO]: {} <input.txt>", args[0]);
        process::exit(1);
    }
    let filename = args[1].clone();

    let input = parse_input(&filename).unwrap();

    println!("{:?}", input);
    // println!("{:?}", input.len());
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}
