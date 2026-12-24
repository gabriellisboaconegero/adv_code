use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::env;
use std::process;
use std::collections::HashMap;

#[derive(Debug)]
enum Condition {
    None,
    Greater(i64),
    Less(i64)
}

#[derive(Debug)]
enum Operation {
    Add(i64),
    Sub(i64)
}

#[derive(Hash, PartialEq, Eq, Debug)]
struct Range {
    lo: i64,
    hi: i64,
}

impl Range {
    fn new(a: i64, b: i64) -> Self {
        Self{
            lo: a.min(b),
            hi: a.max(b)
        }
    }

    fn apply_operation(&self, op: &Operation) -> Self {
        match op {
            &Operation::Add(v) => Self::new(self.lo.saturating_add(v), self.hi.saturating_add(v)),
            &Operation::Sub(v) => Self::new(v.saturating_sub(self.hi), v.saturating_sub(self.lo)),
        }
    }

    fn contains(&self, v: i64) -> bool {
        v >= self.lo && v <= self.hi
    }
}

#[derive(Debug)]
struct Instruction((Operation, Condition));

impl Instruction {
    fn aply(&self, acc: i64) -> i64 {
        match (&self.0.1, &self.0.0) {
            // acc_1 = acc_0 + v
            (Condition::None, Operation::Add(v)) => acc + v,
            // acc_1 = v - acc_0
            (Condition::None, Operation::Sub(v)) => v - acc,
            (&Condition::Greater(c), Operation::Add(v)) => if acc > c {acc + v} else {acc},
            (&Condition::Greater(c), Operation::Sub(v)) => if acc > c {v - acc} else {acc},
            (&Condition::Less(c), Operation::Add(v)) => if acc < c {acc + v} else {acc},
            (&Condition::Less(c), Operation::Sub(v)) => if acc < c {v - acc} else {acc},
        }
    }

    fn apply_range(&self, ranges: &HashMap<Range, i64>) -> HashMap<Range, i64> {
        let mut res = HashMap::new();

        match (&self.0.1, &self.0.0) {
            (Condition::None, op) => ranges.iter().for_each(|(r, &old_count)| {
                *res
                    .entry(r.apply_operation(op))
                    .or_insert(0) += old_count;
            }),
            (&Condition::Greater(c), op) => ranges.iter().for_each(|(r, &old_count)| {
                if r.lo <= c {
                    *res
                        .entry(Range::new(r.lo, r.hi.min(c)))
                        .or_insert(0) += old_count;
                }
                if r.hi > c {
                    *res
                        .entry(Range::new(r.lo.max(c+1), r.hi).apply_operation(op))
                        .or_insert(0) += old_count;

                }
            }),
            (&Condition::Less(c), op) => ranges.iter().for_each(|(r, &old_count)| {
                if r.hi >= c {
                    *res
                        .entry(Range::new(r.lo.max(c), r.hi))
                        .or_insert(0) += old_count;
                }
                if r.lo < c {
                    *res
                        .entry(Range::new(r.lo, r.hi.min(c-1)).apply_operation(op))
                        .or_insert(0) += old_count;

                }
           }),
        }

        res
    }
}

type InputType = Vec<Instruction>;

fn parse_input(filename: &String) -> Result<InputType, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;

    let v = lines
        .trim()
        .split("\n")
        .into_iter()
        .map(|inst| {
            let a = inst.split(" ").collect::<Vec<_>>();

            // Tem condition
            let cond = if a.len() > 5 {
                let cond_n = a[8].parse::<i64>().unwrap();
                if a[7] == ">" {
                    Condition::Greater(cond_n)
                } else {
                    Condition::Less(cond_n)
                }
            } else {
                Condition::None
            };

            // Instrucao de Add
            let op = if a[2] == "acc" {
                Operation::Add(a[4].parse::<i64>().unwrap())
            // Instrucao de Sub
            } else {
                Operation::Sub(a[2].parse::<i64>().unwrap())
            };


            Instruction((op, cond))
        })
        .collect::<Vec<_>>();

    Ok(v)
}

fn part1(input: &InputType) -> i64 {
    input
        .iter()
        .fold(2026, |acc, inst| inst.aply(acc))
}

fn part2(input: &InputType) -> i64 {
    let mut h = HashMap::new();
    h.insert(Range::new(i64::MIN, i64::MAX), 1);
    let r = input
        .iter()
        .fold(h, |acc, inst| {
            // println!("{:?}", acc);
            inst.apply_range(&acc)
        })
        .into_iter()
        .fold(0, |acc, (r, c)| acc + if r.contains(2026) {c} else {0});

    r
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
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}
