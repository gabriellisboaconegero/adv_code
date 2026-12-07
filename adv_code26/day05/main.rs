use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::env;
use std::process;
use regex::Regex;
use std::mem;
use std::collections::HashSet;

#[derive(Debug, Copy, Clone)]
enum Op {
    Append(i32),
    Mult(i32),
    Div(i32),
    Replace(i32, i32),
    Octal(),
    Backspace(),
}

impl Op {
    fn octal(v: i32) -> i32 {
        let oc = format!("{:o}", v);
        oc.parse().unwrap()
    }

    fn replace(x: &i32, y: &i32, v: i32) -> i32 {
        let s = format!("{}", v);
        let re = Regex::new(format!("{}", x).as_str()).unwrap();
        re.replace_all(s.as_str(), format!("{}", y)).parse().unwrap()
    }

    fn aply(&self, v: i32) -> i32 {
        match self {
            Op::Append(x)       => v * 10 + x,
            Op::Mult(x)         => v * x,
            Op::Div(x)          => v / x,
            Op::Backspace()     => v / 10,
            Op::Octal()         => Op::octal(v),
            Op::Replace(x, y)   => Op::replace(x, y, v),
        }
    }
}

type InputType = Vec<Op>;

fn parse_input(filename: &String) -> Result<InputType, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;

    let re = Regex::new(r"\[(?<r0>\d)->(?<r1>\d)|(?<a>\d)|\*(?<m>\d)|/(?<d>\d)|(?<o>oct)|(?<b>bksp)\]")?;

    let opts: Vec<Op> = lines
        .trim()
        .split(' ')
        .into_iter()
        .map(|inst| {
            match re.captures(inst) {
                Some(cap) => match (
                    cap.name("r0"),
                    cap.name("r1"),
                    cap.name("a"),
                    cap.name("m"),
                    cap.name("d"),
                    cap.name("o"),
                    cap.name("b")
                ) {
                    (Some(x), Some(y), ..) => Op::Replace(x.as_str().parse().unwrap(), y.as_str().parse().unwrap()),
                    (_, _, Some(x), ..) => Op::Append(x.as_str().parse().unwrap()),
                    (_, _, _, Some(x), ..) => Op::Mult(x.as_str().parse().unwrap()),
                    (_, _, _, _, Some(x), ..) => Op::Div(x.as_str().parse().unwrap()),
                    (_, _, _, _, _, Some(_), ..) => Op::Octal(),
                    (_, _, _, _, _, _, Some(_)) => Op::Backspace(),
                    _ => unreachable!()

                },
                _ => unreachable!()
            }
        })
        .collect();

    Ok(opts)
}

fn part1(input: &InputType) -> i32 {
    let mut hs: HashSet<i32> = HashSet::new();
    for o0 in input {
        for o1 in input {
            for o2 in input {
                let v = 0;
                let n = o2.aply(o1.aply(o0.aply(v)));
                // println!("{}: {:?} {:?} {:?}", n, o0, o1, o2);
                hs.insert(n);
            }
        }
    }

    hs
        .into_iter()
        .sum()
}

fn part2(input: &InputType) -> i32 {
    let mut hs: HashSet<i32> = HashSet::new();
    let mut hs_t: HashSet<i32> = HashSet::new();
    hs.insert(0);

    loop {
        for op in input {
            for v in hs.iter().copied() {
                let n = op.aply(v);
                if n.checked_ilog10().unwrap_or(0) + 1 <= 4 {
                    hs_t.insert(op.aply(v));
                }
            }
        } 

        if hs == hs_t {
            break;
        }

        mem::swap(&mut hs, &mut hs_t);
        hs_t.clear();
    }

    hs
        .into_iter()
        .sum()
    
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
