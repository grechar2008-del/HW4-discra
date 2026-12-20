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

// x0..x3 = 1..4. Сдвиги реализованы проводами и константой 0.
// XOR(x,x) содержит две нетавтологические скобки, XOR(0,x) задаёт равенство.
fn miter(fixed: bool) -> Cnf {
    let mut f = Cnf::new();
    for x in 1..=4 {
        let d = x + 4;
        if x < 4 {
            f.extend([vec![x, -d], vec![-x, -d]]);
        } else if fixed {
            f.push(vec![-d]);
        } else {
            f.extend([vec![x, -d], vec![-x, d]]);
        }
    }
    for (a, b, t) in [(5, 6, 9), (7, 8, 10), (9, 10, 11)] {
        f.extend([vec![-a, t], vec![-b, t], vec![a, b, -t]]);
    }
    f.push(vec![11]);
    f
}
fn main() {
    let flag = |name: &str| std::env::args().any(|a| a == name);
    if flag("--dimacs") {
        print!("{}", dimacs(11, &miter(flag("--fixed"))));
        return;
    }
    for fixed in [false, true] {
        let mut f = miter(fixed);
        println!("fixed={fixed}: 11 variables, {} clauses", f.len());
        let mut models = vec![];
        while let Some(a) = solve(11, &f) {
            let x = (0..4).fold(0, |v, i| v | (((a[i + 1] > 0) as usize) << i));
            println!("SAT x={x:04b}");
            models.push(x);
            f.push((1..=4).map(|i| -i * a[i as usize] as i32).collect());
        }
        models.sort();
        let expected: Vec<usize> = (0..16)
            .filter(|&x| (((x << 1) & 15) >> 1) != (if fixed { x & 7 } else { x }))
            .collect();
        assert_eq!(models, expected);
        println!("UNSAT after blocking {} models", models.len());
    }
}
