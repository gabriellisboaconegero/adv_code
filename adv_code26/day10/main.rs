use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::env;
use std::process;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::Hash;
use std::cmp::Reverse;
use std::fmt::Debug;
use std::rc::Rc;

trait Bfs {
    type State: Ord + Hash + Debug;
    
    // Next states from state s
    fn next(&self, s: &Self::State) -> impl Iterator<Item=Self::State>;

    fn bfs<G, C, H>(
        &self,
        ini: Vec<Self::State>,
        goal: G,
        cost: C,
        h: H
    ) -> impl Iterator<Item=(Self::State, i64)>
    where
        G: Fn(&Self::State) -> bool,
        C: Fn(&Self::State, &Self::State) -> i64,
        H: Fn(&Self::State) -> i64
    {
        let mut costs: HashMap<Rc<Self::State>, i64> = HashMap::new();

        // f = g + h
        // Armazenado na bfs: (f, g, state)
        // Fila de prioridade
        let mut q: BinaryHeap<(Reverse<i64>, i64, Rc<Self::State>)> = BinaryHeap::new();

        // Insere source
        for i in ini {
            let i_rc = Rc::new(i);
            costs.insert(Rc::clone(&i_rc), 0);
            q.push((Reverse(h(&i_rc)), 0, i_rc));
        }

        while q.len() > 0 {
            // acc = custo ate v
            if let Some((_, acc, v)) = q.pop() {
                // Se v ja foi explorado
                if acc > costs[&v] { continue; }

                // if the goal is achived
                if goal(&v) {
                    break;
                }

                // Para todos vizinhos de v
                for u in self.next(&v) {
                    // Custo passando por v->u
                    let v_u_cost = cost(&v, &u);
                    let next_cost = acc + v_u_cost;
                    let f_score = next_cost + h(&u);

                    // Se estado u ja existir
                    if let Some(u_cost) = costs.get_mut(&u) {
                        // Se o custo para u passando por v->u for
                        // mais barato que custo anterior para u
                        if *u_cost > next_cost {
                            *u_cost = next_cost;
                            let (u_rc, _) = costs.get_key_value(&u).unwrap();
                            q.push((Reverse(f_score), next_cost, Rc::clone(u_rc)));
                        }
                    } else {
                        // Se estado u ainda nao existir, entao
                        // custo ate u e passando por v->u
                        let u_rc = Rc::new(u);
                        costs.insert(Rc::clone(&u_rc), next_cost);
                        q.push((Reverse(f_score), next_cost, u_rc));
                    }

                }
            }
        }

        drop(q);

        costs
            .into_iter()
            .map(|(s_rc, cost)| (
                    Rc::try_unwrap(s_rc)
                        .unwrap_or_else(|_| unreachable!("A* FAILED")),
                    cost
                )
            )
    }

    fn bfs_last<G, C, H>(
        &self,
        ini: Vec<Self::State>,
        goal: G,
        cost: C,
        h: H
    ) -> (Option<Rc<Self::State>>, i64)
    where
        G: Fn(&Self::State) -> bool,
        C: Fn(&Self::State, &Self::State) -> i64,
        H: Fn(&Self::State) -> i64
    {
        let mut costs: HashMap<Rc<Self::State>, i64> = HashMap::new();
        let mut last_cost: i64 = 0;
        let mut last_state: Option<Rc<Self::State>> = None;

        // f = g + h
        // Armazenado na bfs: (f, g, state)
        // Fila de prioridade
        let mut q: BinaryHeap<(Reverse<i64>, i64, Rc<Self::State>)> = BinaryHeap::new();

        // Insere source
        for i in ini {
            let i_rc = Rc::new(i);
            costs.insert(Rc::clone(&i_rc), 0);
            q.push((Reverse(h(&i_rc)), 0, i_rc));
        }

        while q.len() > 0 {
            // acc = custo ate v
            if let Some((_, acc, v)) = q.pop() {
                // Se v ja foi explorado
                if acc > costs[&v] { continue; }

                last_state = Some(v.clone());
                last_cost = acc;

                // if the goal is achived
                if goal(&v) {
                    break;
                }

                // Para todos vizinhos de v
                for u in self.next(&v) {
                    // Custo passando por v->u
                    let v_u_cost = cost(&v, &u);
                    let next_cost = acc + v_u_cost;
                    let f_score = next_cost + h(&u);

                    // Se estado u ja existir
                    if let Some(u_cost) = costs.get_mut(&u) {
                        // Se o custo para u passando por v->u for
                        // mais barato que custo anterior para u
                        if *u_cost > next_cost {
                            *u_cost = next_cost;
                            let (u_rc, _) = costs.get_key_value(&u).unwrap();
                            q.push((Reverse(f_score), next_cost, Rc::clone(u_rc)));
                        }
                    } else {
                        // Se estado u ainda nao existir, entao
                        // custo ate u e passando por v->u
                        let u_rc = Rc::new(u);
                        costs.insert(Rc::clone(&u_rc), next_cost);
                        q.push((Reverse(f_score), next_cost, u_rc));
                    }

                }
            }
        }

        drop(q);

        (last_state, last_cost)
    }
}

#[derive(Debug, Clone)]
struct Graph<V, E> {
    vertices: Vec<V>,
    indices: HashMap<V, usize>,
    adj: Vec<Vec<(usize, E)>>,
}

impl<V: Eq + Hash + Clone + Debug, E: Clone> Graph<V, E> {
    fn insert_undirected(&mut self, u: V, v: V, e: E) {
        self.insert_directed(u.clone(), v.clone(), e.clone());
        self.insert_directed(v.clone(), u.clone(), e.clone());
    }
}

impl<V: Eq + Hash + Clone + Debug, E> Graph<V, E> {
    fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: HashMap::new(),
            adj: Vec::new(),
        }
    }

    fn insert_directed(&mut self, u: V, v: V, e: E) {
        let uid = self.insert_vert(u);
        let vid = self.insert_vert(v);

        self.adj[uid].push((vid, e));
    }

    fn insert_vert(&mut self, u: V) -> usize {
        if let Some(&uid) = self.indices.get(&u) {
            return uid;
        }

        let id = self.vertices.len();
        self.vertices.push(u.clone());
        self.indices.insert(u,  id);
        self.adj.push(Vec::new());

        id
    }

    fn get_vert(&self, u: &V) -> Option<(&V, usize)> {
        let &uid = self.indices.get(&u)?;

        Some((&self.vertices[uid], uid))
    }

    fn neighbors(&self, u: &V) -> Option<impl Iterator<Item = &V>> {
        let &uid = self.indices.get(u)?;
        
        Some(
            self.adj[uid]
                .iter()
                .map(|&(vid, _)| &self.vertices[vid])
        )
    }

    fn print(&self) {
        self.indices
            .iter()
            .for_each(|(v, &vid)| {
                for &(uid, _) in &self.adj[vid] {
                    println!("{:?} -> {:?}", v, self.vertices[uid]);
                }
            });
    }
}

impl<V: Ord + Eq + Hash + Clone + Debug, E> Bfs for &Graph<V, E> {
    type State = V;

    // Next states from state s
    fn next(&self, s: &Self::State) -> impl Iterator<Item=Self::State> {
        self.neighbors(s).unwrap().map(|x| x.clone())
    }
}

impl<V: Ord + Eq + Hash + Clone + Debug, E> Bfs for Graph<V, E> {
    type State = V;

    // Next states from state s
    fn next(&self, s: &Self::State) -> impl Iterator<Item=Self::State> {
        self.neighbors(s).unwrap().map(|x| x.clone())
    }
}

type Position = (usize, usize);

struct RobotGraph {
    robots: Vec<Position>,
    shelters: Vec<Position>,
    g: Graph<Position, ()>,
}

impl<'a> Bfs for &'a RobotGraph {
    type State = Vec<Position>;

    fn next(&self, s: &Self::State) -> impl Iterator<Item=Self::State> {
        let mut next_steps = Vec::new();
        let dirs: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (di, dj) in dirs {
            let mut next_robots = Vec::new();
            let mut flag = false;
            for robot @ &(ri, rj) in s {
                let ri_new = ((ri as i64) + di) as usize;
                let rj_new = ((rj as i64) + dj) as usize;
                if self.g.next(&robot).any(|p| p == (ri_new, rj_new)) {
                    flag = true;
                    next_robots.push((ri_new, rj_new));
                } else {
                    next_robots.push((ri, rj));
                }
            }

            // Adiciona novo estado se algum robo se moveu
            if flag {
                next_steps.push(next_robots);
            }
        }

        next_steps.into_iter()
    }
}

type InputType = Vec<RobotGraph>;

fn parse_input(filename: &String) -> Result<InputType, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;


    let v: Vec<Vec<Vec<char>>> = lines
        .trim()
        .split("\n\n")
        .into_iter()
        .map(|group| {
            group
                .split("\n")
                .into_iter()
                .map(|line| line.chars().collect())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    
    Ok(v
        .into_iter()
        .map(|group| {
            group
                .iter()
                .enumerate()
                .fold((Vec::new(), Vec::new(), Graph::new()), |(mut r, mut s, mut g), (i, line)| {
                    line
                        .iter()
                        .enumerate()
                        .for_each(|(j, &c)| {
                            if i < group.len()-1 && j < line.len()-1 && c != '#' {
                                if c == '@' { r.push((i, j)); }
                                if c == 'S' { s.push((i, j)); }

                                if group[i][j+1] != '#' {
                                    g.insert_undirected((i, j), (i, j+1), ());
                                }
                                if group[i+1][j] != '#' {
                                    g.insert_undirected((i, j), (i+1, j), ());
                                }
                            }
                        });

                    (r, s, g)
                })
        })
        .map(|(r, s, g)| RobotGraph {
            robots: r,
            shelters: s,
            g: g,
        })
        .collect())
}

fn part1(input: &InputType) -> i64 {
    let mut s = 1;
    for RobotGraph{robots, shelters, g} in input {
        let mut s_ = 0;
        let b = g.bfs(
            robots.clone(),
            |_| false,
            |_, _| 1,
            |_| 0,
        );

        for (c, dist) in b {
            if shelters.contains(&c) {
                s_ += dist;
            }
        }
        s *= s_;
    }
    
    s
}

fn part2(input: &InputType) -> i64 {
    let mut s = 1;
    for rg @ RobotGraph{robots, shelters, g} in input {
        let d_to_shelter = g.bfs(
            shelters.clone(),
            |_| false,
            |_, _| 1,
            |_| 0,
        ).collect::<HashMap<_, _>>();

        let hash_shelters = shelters.iter().collect::<HashSet<_>>();

        let (_, dist) = rg.bfs_last(
            vec![robots.clone()],
            |robots| {
                robots.iter().all(|r| hash_shelters.contains(r))
            },
            |_, _| 1,
            |robots| {
                robots
                    .iter()
                    .map(|r| d_to_shelter[r])
                    .max()
                    .unwrap_or(0)
            },
        );

        s *= dist;
    }
    
    s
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
    println!("Part 2: {:?}", part2(&input));
}
