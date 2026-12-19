use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::env;
use std::process;
use std::fmt;
use std::collections::VecDeque;

type InputType = Vec<Vec<char>>;

fn parse_input(filename: &String) -> Result<InputType, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;

    Ok(lines
        .trim()
        .split('\n')
        .into_iter()
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>())
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Connection(u8);

impl Connection {
    fn new() -> Self {
        Self(0b0000_0000)
    }

    fn from(t: &Tile) -> Self {
        let mut res = Self::new();
        match t {
            Tile::Horizontal     => {res.set(Dir::Left); res.set(Dir::Right);},
            Tile::Vertical       => {res.set(Dir::Up); res.set(Dir::Down);},
            Tile::TopLeftCorner  => {res.set(Dir::Down); res.set(Dir::Right);},
            Tile::TopRightCorner => {res.set(Dir::Down); res.set(Dir::Left);},
            Tile::BotLeftCorner  => {res.set(Dir::Up); res.set(Dir::Right);},
            Tile::BotRightCorner => {res.set(Dir::Up); res.set(Dir::Left);},
            Tile::Obstruction    => {},
        }

        res
    }

    fn set(&mut self, d: Dir) {
        self.0 |= 1 << (d as u8);
    }

    // fn unset(&mut self, d: Dir) {
    //     self.0 &= !(1 << (d as u8));
    // }

    fn is_set(&self, d: Dir) -> bool {
        (self.0 >> (d as u8) & 1) != 0
    }

    fn connect(&self, c: &Self, d: Dir) -> bool {
        self.is_set(d) == c.is_set(d.opposite())
    }
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Tile {
    Vertical        = 0,
    Horizontal      = 1,
    TopLeftCorner   = 2,
    TopRightCorner  = 3,
    BotLeftCorner   = 4,
    BotRightCorner  = 5,
    Obstruction     = 6,
}

impl Tile {
    fn from(ch: char) -> Self {
        match ch {
            '-' => Self::Horizontal,
            '|' => Self::Vertical,
            'F' => Self::TopLeftCorner,
            '7' => Self::TopRightCorner,
            'L' => Self::BotLeftCorner,
            'J' => Self::BotRightCorner,
            '#' => Self::Obstruction,
            _ => unreachable!(),
        }
    }

    fn from_bit(b: u8) -> Option<Self> {
        match b {
            0 => Some(Self::Vertical),
            1 => Some(Self::Horizontal),
            2 => Some(Self::TopLeftCorner),
            3 => Some(Self::TopRightCorner),
            4 => Some(Self::BotLeftCorner),
            5 => Some(Self::BotRightCorner),
            6 => Some(Self::Obstruction),
            _ => None
        }
    }

    fn connect(&self, t: &Tile, d: Dir) -> bool {
        Connection::from(self).connect(&Connection::from(t), d)
    }

    fn time(&self, i: i64, j: i64) -> i64 {
        let mult = match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::TopLeftCorner => 5,
            Tile::TopRightCorner => 7,
            Tile::BotLeftCorner => 11,
            Tile::BotRightCorner => 13,
            Tile::Obstruction => 0,
        };

        mult * (1 + i + j*1000)
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct PossibleTile(u8);

impl PossibleTile {
    fn new() -> Self {
        Self(0)
    }

    fn new_full() -> Self {
        Self(0b0011_1111)
    }

    fn from(w: Tile) -> Self {
        let mut res = Self::new();
        res.insert(w);

        res
    }

    fn insert(&mut self, w: Tile) {
        self.0 |= 1 << (w as u8);
    }

    fn remove(&mut self, w: Tile) {
        self.0 &= !(1 << (w as u8));
    }

    fn contains(&self, w: Tile) -> bool {
        (self.0 >> (w as u8) & 1) != 0
    }

    fn tiles(&self) -> Vec<Tile> {
        let mut res = Vec::new();
        let mut b = self.0;

        while b != 0 {
            let i = b.trailing_zeros() as u8;
            if let Some(t) = Tile::from_bit(i) {
                res.push(t);
            }

            b &= b - 1;
        }

        res
    }

    fn print(&self) {
        let v = self.tiles();
        if v.len() == 1 {
            print!("{}", match v[0] {
                Tile::Vertical => "|",
                Tile::Horizontal => "-",
                Tile::TopLeftCorner => "F",
                Tile::TopRightCorner => "7",
                Tile::BotLeftCorner => "L",
                Tile::BotRightCorner => "J",
                Tile::Obstruction => "#",
            });
        } else {
            print!(".");
        }
    }
}

impl fmt::Debug for PossibleTile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tiles().fmt(f)
    }
}


#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn apply(&self, (i, j): (i64, i64)) -> (i64, i64) {
        match self {
            Dir::Up => (i-1, j),
            Dir::Down => (i+1, j),
            Dir::Left => (i, j-1),
            Dir::Right => (i, j+1),
        }
    } 

    fn opposite(&self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Debug, Clone)]
struct State(Vec<Vec<PossibleTile>>);

impl State {
    fn new(v: &Vec<Vec<char>>) -> Self {
        let mut state = Vec::new();

        for line in v {
            let mut s: Vec<PossibleTile> = Vec::new();
            for ch in line {
                s.push(match *ch {
                    '.' => PossibleTile::new_full(),
                    w   => PossibleTile::from(Tile::from(w)),
                });

            }
            state.push(s);
        }

        Self(state)
    }

    fn get_tile(&self, (i, j): (i64, i64)) -> PossibleTile {
        if i < 0 || j < 0 {
            return PossibleTile::from(Tile::Obstruction);
        }

        match self.0.get(i as usize) {
            Some(l) => match l.get(j as usize) {
                Some(ps) => *ps,
                None => PossibleTile::from(Tile::Obstruction),
            },
            None => PossibleTile::from(Tile::Obstruction),
        }
    }

    fn propagate(&self, c: &Vec<(i64, i64)>) -> Self {
        // println!("{:?}", self);
        let mut q: VecDeque<((i64, i64), Dir)> = VecDeque::new();
        for &(i, j) in c {
            q.push_back(((i as i64, j as i64), Dir::Up));
            q.push_back(((i as i64, j as i64), Dir::Down));
            q.push_back(((i as i64, j as i64), Dir::Left));
            q.push_back(((i as i64, j as i64), Dir::Right));
        }
        let mut state = self.clone();

        // Itera pela arestas
        while !q.is_empty() {
            if let Some(_a @ ((i, j), dir)) = q.pop_front() {
                // println!("a: {:?}", a);
                // Pega possiveis tiles do vertice
                let a_state = state.get_tile((i, j));
                // Se tiver uma obstruction, nao tem o que fazer, continua para proxima
                if a_state.contains(Tile::Obstruction) { continue; }

                // Pega os possivis tiles do vertice incidente
                let b_state = state.get_tile(dir.apply((i, j)));

                // Novo estado do vertice
                let mut new_state = a_state.clone();

                // println!("states: a={:?} b={:?}", a_state, b_state);

                // Se nao existir como conectar ta a algum tb
                // entao remover ele do dominio
                'a: for ta in a_state.tiles() {
                    // print!("ta={:?} d={:?}", ta, dir);
                    for tb in b_state.tiles() {
                        if ta.connect(&tb, dir) {
                            // println!(" conecta {:?}", tb);
                            continue 'a;
                        }
                    }
                    new_state.remove(ta);
                    // println!(" nao conecta");
                }

                // Se estado mudou, entao reavaliar arestas vizinhas que entram
                // no vertice de saida
                if new_state != a_state {
                    q.push_back((Dir::Up.apply((i, j)), Dir::Down));
                    q.push_back((Dir::Down.apply((i, j)), Dir::Up));
                    q.push_back((Dir::Left.apply((i, j)), Dir::Right));
                    q.push_back((Dir::Right.apply((i, j)), Dir::Left));
                }

                // println!("new_state: {:?}", new_state);

                // Atualiza estado
                state.0[i as usize][j as usize] = new_state;
            }
        }

        state
    }

    fn print(&self) {
        for l in self.0.iter() {
            for pt in l {
                pt.print();
            }
            println!("");
        }
    }

    fn cost(&self) -> i64 {
        let mut s = 0;
        for (i, l) in self.0.iter().enumerate() {
            for (j, pt) in l.iter().enumerate() {
                let v = pt.tiles();
                if v.len() == 1 {
                    s += v[0].time(i as i64, j as i64);
                }
            }
        }

        s
    }

    fn get_not_done_var(&self) -> Option<((i64, i64), PossibleTile)> {
        for (i, l) in self.0.iter().enumerate() {
            for (j, pt) in l.iter().enumerate() {
                if pt.tiles().len() > 1 { return Some(((i as i64, j as i64), *pt)); }
            }
        }

        None
    }
}


fn part1(input: &InputType) -> i64 {
    let mut c: Vec<(i64, i64)> = Vec::new();
    let mut state: State = State::new(input);

    input
        .into_iter()
        .enumerate()
        .for_each(|(i, line)| {
            line
                .into_iter()
                .enumerate()
                .for_each(|(j, _)| c.push((i as i64, j as i64)));
        });

    // Prenche estados iniciais
    // Coloca primeiras arestas, saindo dos quadrados que ja tem tile definido

    state = state.propagate(&c);

    state.print();
    
    state.cost()
}

fn part2(input: &InputType) -> i64 {
    0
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
