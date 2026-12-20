use std::collections::BTreeSet;
type Clause = BTreeSet<i32>;
fn clause(nums: &[i32]) -> Result<Clause, String> {
    let Some((&0, rest)) = nums.split_last() else {
        return Err("Нет конечного 0".into());
    };
    if rest.iter().any(|&v| v == 0 || v == i32::MIN) {
        return Err("Недопустимый литерал".into());
    }
    Ok(rest.iter().copied().collect())
}
fn check(s: &str) -> Result<bool, String> {
    let mut lines = s.lines().map(str::trim).filter(|l| !l.is_empty());
    let n: usize = lines
        .next()
        .ok_or("Нет заголовка")?
        .parse()
        .map_err(|_| "Неверное число скобок")?;
    let mut db: Vec<Option<Clause>> = vec![None];
    let mut ok = true;
    for line in lines {
        let v: Vec<i32> = line
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|_| "Ожидались числа")?;
        let id = db.len();
        if id <= n {
            db.push(Some(clause(&v)?));
            continue;
        }
        if v.len() < 3 {
            return Err("Нет родителей или резольвенты".into());
        }
        let goal = clause(&v[2..])?;
        let valid = match (db.get(v[0] as usize), db.get(v[1] as usize)) {
            (Some(Some(a)), Some(Some(b))) => a.iter().any(|&p| {
                if !b.contains(&-p) {
                    return false;
                }
                let mut left = a.clone();
                let mut right = b.clone();
                left.remove(&p);
                right.remove(&-p);
                left.extend(right);
                left == goal
            }),
            _ => false,
        };
        println!("{id}: {}", if valid { "OK" } else { "ERROR" });
        ok &= valid;
        db.push(valid.then_some(goal));
    }
    if db.len() <= n {
        return Err("Неполная КНФ".into());
    }
    let empty = matches!(db.last(),Some(Some(c)) if c.is_empty());
    println!("Последний дизъюнкт пуст: {empty}");
    Ok(ok && empty)
}
fn main() -> Result<(), String> {
    if let Some(path) = std::env::args().nth(1) {
        let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        if !check(&s)? {
            return Err("Неверное доказательство".into());
        }
    } else {
        let proof = "4
1 2 0
-1 3 0
-2 3 0
-3 0
2 4 -1 0
3 4 -2 0
1 5 2 0
6 7 0";
        println!("Корректный вывод");
        assert!(check(proof)?);
        println!("Подмена шага 5");
        assert!(!check(&proof.replace("2 4 -1", "2 4 1"))?);
    }
    Ok(())
}
