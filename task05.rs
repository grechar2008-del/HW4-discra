type Cnf = Vec<Vec<i32>>;

fn dpll(f: &Cnf, mut a: Vec<i8>) -> Option<Vec<i8>> {
    'prop: loop {
        let mut branch = None;
        for c in f {
            let mut unknown = 0;
            let mut last = 0;
            for &l in c {
                let value = a[l.unsigned_abs() as usize] * l.signum() as i8;
                if value == 1 {
                    unknown = usize::MAX;
                    break;
                }
                if value == 0 {
                    unknown += 1;
                    last = l;
                }
            }
            if unknown == 0 {
                return None;
            }
            if unknown == 1 {
                a[last.unsigned_abs() as usize] = last.signum() as i8;
                continue 'prop;
            }
            if unknown != usize::MAX {
                branch = Some(last.unsigned_abs() as usize);
            }
        }
        if let Some(i) = branch {
            a[i] = 1;
            if let Some(model) = dpll(f, a.clone()) {
                return Some(model);
            }
            a[i] = -1;
        } else {
            for x in &mut a[1..] {
                if *x == 0 {
                    *x = -1
                }
            }
            return Some(a);
        }
    }
}
fn solve(n: usize, f: &Cnf) -> Option<Vec<i8>> {
    let a = dpll(f, vec![0; n + 1])?;
    assert!(f.iter().all(|c| c
        .iter()
        .any(|&l| a[l.unsigned_abs() as usize] == l.signum() as i8)));
    Some(a)
}
fn dimacs(n: usize, f: &Cnf) -> String {
    let mut s = format!("p cnf {n} {}\n", f.len());
    for c in f {
        for l in c {
            s.push_str(&format!("{l} "));
        }
        s.push_str("0\n");
    }
    s
}

const CLUES: [(i32, u32); 9] = [
    (6, 3),
    (7, 1),
    (8, 1),
    (10, 1),
    (11, 0),
    (12, 0),
    (14, 1),
    (15, 0),
    (16, 0),
];
fn neighbors(i: i32) -> Vec<i32> {
    (1..=16)
        .filter(|&j| {
            j != i
                && ((j - 1) / 4 - (i - 1) / 4).abs() <= 1
                && ((j - 1) % 4 - (i - 1) % 4).abs() <= 1
        })
        .collect()
}
fn encode(changed: bool, mask: usize) -> Cnf {
    let mut f = Cnf::new();
    for (r, &(i, k)) in CLUES.iter().enumerate() {
        f.push(vec![-i]);
        if mask >> r & 1 == 0 {
            continue;
        }
        let k = if changed && i == 10 { 0 } else { k };
        let v = neighbors(i);
        for bits in 1usize..(1 << v.len()) {
            let size = bits.count_ones();
            for (len, sign) in [(k + 1, -1), (v.len() as u32 - k + 1, 1)] {
                if size == len {
                    f.push(
                        v.iter()
                            .enumerate()
                            .filter(|(j, _)| bits >> j & 1 == 1)
                            .map(|(_, x)| sign * x)
                            .collect(),
                    );
                }
            }
        }
    }
    f
}
fn main() {
    let flag = |name: &str| std::env::args().any(|s| s == name);
    if flag("--dimacs") {
        print!("{}", dimacs(16, &encode(flag("--changed"), 511)));
        return;
    }
    let mut f = encode(false, 511);
    println!("{} clauses", f.len());
    let a = solve(16, &f).expect("SAT");
    println!(
        "SAT: {:?}",
        (1..=16).filter(|&i| a[i] == 1).collect::<Vec<_>>()
    );
    for (i, k) in CLUES {
        let got = neighbors(i).iter().filter(|&&j| a[j as usize] == 1).count();
        println!("{i}: {got}");
        assert_eq!(got, k as usize);
    }
    f.push((1..=16).map(|i| -i * a[i as usize] as i32).collect());
    assert!(solve(16, &f).is_none());
    println!("Blocked model: UNSAT");
    let unsat: Vec<_> = (0..512)
        .map(|m| solve(16, &encode(true, m)).is_none())
        .collect();
    assert!(unsat[511]);
    println!("Changed: UNSAT");
    for m in 1..512 {
        if unsat[m] && (0..9).all(|j| m >> j & 1 == 0 || !unsat[m ^ (1 << j)]) {
            println!(
                "MUS {:?}",
                (0..9)
                    .filter(|j| m >> j & 1 == 1)
                    .map(|j| CLUES[j].0)
                    .collect::<Vec<_>>()
            );
        }
    }
}
