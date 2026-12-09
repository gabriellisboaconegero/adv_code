use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::env;
use std::process;
use std::collections::hash_map;
use std::hash::Hash;
use std::collections::BinaryHeap;
use std::cmp::Ordering;
use std::fmt::Debug;
use std::mem::swap;

#[derive(Debug, Eq, PartialEq)]
struct BfsItem<'a, K> {
    d: i32,
    vert: &'a K,
}

impl<'a, K> BfsItem<'a, K> {
    fn new(d: i32, v: &'a K) -> Self {
        BfsItem {
            d: d,
            vert: v
        }
    }
}

impl<'a, K: Eq> Ord for BfsItem<'a, K> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.d.cmp(&self.d)
    }
}

impl<'a, K: Eq> PartialOrd for BfsItem<'a, K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone)]
struct HashGraph<K> {
    hs: hash_map::HashMap<K, Vec<K>>,
}

impl<K: Eq + Hash + Copy + Debug> HashGraph<K> {
    fn new() -> Self {
        Self {
            hs: hash_map::HashMap::new(),
        }
    }

    fn insert(&mut self, u: K, v: K) {
        // insere v->u
        if let Some(l) = self.hs.get_mut(&v) {
            l.push(u);
        } else {
            self.hs.insert(v, vec![u]);
        }

        // insere u->v
        if let Some(l) = self.hs.get_mut(&u) {
            l.push(v);
        } else {
            self.hs.insert(u, vec![v]);
        }
    }

    fn neighbors(&self, u: &K) -> Option<&Vec<K>> {
        self.hs.get(u)
    }

    fn bfs<'a>(&'a self, srcs: &Vec<K>) -> hash_map::HashMap<&'a K, i32> {
        // distancias
        let mut dist = hash_map::HashMap::new();

        // Fila de prioridade
        let mut q: BinaryHeap<BfsItem<K>> = BinaryHeap::new();

        // Insere source
        for src in srcs {
            let v = self.hs.get_key_value(&src).unwrap().0;
            dist.insert(v, 0);
            q.push(BfsItem::new(0, v));
        }

        while q.len() > 0 {
            if let Some(BfsItem{d, vert: v}) = q.pop() {
                let d_v = *dist.get(v).unwrap_or(&i32::MAX);

                // Se v ja foi explorado
                if d > d_v { continue; }

                // Para todos vizinhos de v
                for u in self.neighbors(v).unwrap() {
                    let d_u = *dist.get(u).unwrap_or(&i32::MAX);

                    // Se passar por v->u for mais barato
                    if d_u > d + 1 {
                        dist.insert(u, d + 1);
                        q.push(BfsItem::new(d + 1, u));
                    }
                }
            }
        }

        dist
    }
}

impl<'a, K> IntoIterator for &'a HashGraph<K> {
    type Item = (&'a K, &'a Vec<K>);
    type IntoIter = hash_map::Iter<'a, K, Vec<K>>;

    fn into_iter(self) -> Self::IntoIter {
        self.hs.iter()
    }
}

type InputType = HashGraph<i32>;

fn parse_input(filename: &String) -> Result<InputType, Box<dyn Error>> {
    let mut file = File::open(filename)?;
    let mut lines = String::new();
    file.read_to_string(&mut lines)?;

    let mut g: HashGraph<i32> = HashGraph::new();

    lines
        .trim()
        .split('\n')
        .into_iter()
        .for_each(|x| {
            let s = x.split('-').collect::<Vec<_>>();
            let v = s[0].parse::<i32>().unwrap();
            s[1]
                .split(',')
                .into_iter()
                .for_each(|x| {
                    let u = x.parse::<i32>().unwrap();
                    g.insert(u, v);
                })
        });

    Ok(g)
}

fn part1(input: &InputType) -> i32 {
    let corners = input
        .into_iter()
        .filter(|&(_v, nei)| nei.len() == 2)
        .map(|(&v, _nei)| v)
        .collect::<Vec<_>>();

    let b = input.bfs(&corners);

    *b
        .into_iter()
        .reduce(|x @ (_, du), y @ (_, dv)| if dv > du {y} else {x})
        .unwrap()
        .0

}

// Recebe ad, d e n. retorna (x, y)
// anti_diag = x + y
// diag = (x-y)+n
//
// x + y = ad
// x - y = d - n
//
// x = (ad + (d - n)) / 2
// y = (ad - (d - n)) / 2
//
// Exemplo:
// n = 2
// 0  1  2
// 00 01 02
// 10 11 12
// 20 21 22
fn get_coords(ad: i32, d: i32, n: i32) -> (i32, i32) {
    (
        (ad + (d - n)) / 2,
        (ad - (d - n)) / 2,
    )
}

fn part2(input: &InputType) -> (i32, i32) {
    // let target = 7;
    let target = 2026;

    // let (rx1, ry1) = (11, 20);
    // let (rx2, ry2) = (10, 22);
    let (rx1, ry1) = (47, 30);
    let (rx2, ry2) = (29, 59);

    // Encontra os cantos do quadrado
    let corners = input
        .into_iter()
        .filter(|&(_v, nei)| nei.len() == 2) 
        .collect::<Vec<_>>();

    // Pega um dos cantos e define como 0,0
    let c1 = *corners[0].0;
    // Faz bfs e encontra as ditancias. Como colocamos
    // c1 como 0,0 entao essas serao as anti diagonais
    // dos outros vertices
    let ads = input.bfs(&vec![c1]);

    // Encontra tamanho do quadrado (menos 1).
    // Pega a maior distancia e divide por 2.
    let n = (ads
        .iter()
        .reduce(|x @ (_, du), y @ (_, dv)| if dv > du {y} else {x})
        .unwrap()
        .1) / 2;

    // Escolhe um outro canto do quadrado que nao seja oposto a c1
    // Ou seja, canto que esteja a distancia n
    // definir c2 como 0,n
    let c2 = *corners
        .into_iter()
        .find(|(x, _)| *ads.get(x).unwrap() == n)
        .unwrap()
        .0;
    // Agora que c2 e 0,n, entao distancias ate ele sao diagonal
    // do vertices
    let ds = input.bfs(&vec![c2]);

    // Dados a antidiagonal e diagonal de cada vertice, encontrar suas coordenadas
    let (x1, y1) = get_coords(*ads.get(&1).unwrap(), *ds.get(&1).unwrap(), n);
    let (x2, y2) = get_coords(*ads.get(&2).unwrap(), *ds.get(&2).unwrap(), n);
    let (xt, yt) = get_coords(*ads.get(&target).unwrap(), *ds.get(&target).unwrap(), n);


    // Definir orientação original e tranformação
    // para nova orientação

    // Orientacao nova
    let dx: i32 = x2-x1;
    let dy: i32 = y2-y1;
    // Orientacao original
    let mut rdx: i32 = rx2-rx1;
    let mut rdy: i32 = ry2-ry1;
    // Orientacao nova do target
    let dtx: i32 = xt-x1;
    let dty: i32 = yt-y1;
    // Transformacao para orientacao antiga
    let mut bx: i32 = rx1;
    let mut by: i32 = ry1;
    let sw = dx.abs() != rdx.abs();

    // nao troca x, y
    if sw {
        swap(&mut rdx, &mut rdy);
        swap(&mut bx, &mut by);
    }

    let mut rxt = if (dx > 0) == (rdx > 0) {
        if dtx > 0 {
            bx + dtx.abs()
        } else {
            bx - dtx.abs()
        }
    } else {
        if dtx > 0 {
            bx - dtx.abs()
        } else {
            bx + dtx.abs()
        }
    };

    let mut ryt = if (dy > 0) == (rdy > 0) {
        if dty > 0 {
            by + dty.abs()
        } else {
            by - dty.abs()
        }
    } else {
        if dty > 0 {
            by - dty.abs()
        } else {
            by + dty.abs()
        }
    };

    if sw {
        swap(&mut rxt, &mut ryt);
    }
    
    (rxt, ryt)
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
