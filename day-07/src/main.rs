use std::{collections::HashMap, fs::File, io::Write};

use itertools::Itertools;
use regex::Regex;
use z3::{
    SatResult::Unsat,
    Solver,
    ast::{Bool, Int},
};
//use regex::Regex;

fn check(solver: &Solver) {
    match solver.check() {
        z3::SatResult::Unsat => {
            dbg!(solver.check());
            dbg!(solver.get_assertions());
            panic!();
        }
        z3::SatResult::Unknown => {
            panic!()
        }
        z3::SatResult::Sat => (),
    }
}

fn safe_assert(solver: &Solver, assertion: Bool, backtrack: u32) {
    solver.push();
    solver.assert(&assertion);
    if solver.check() == Unsat {
        println!("didn't add {assertion:?}");
        solver.pop(backtrack).unwrap();
    }
}

fn main() -> anyhow::Result<()> {
    let absolute_regex = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let relative_regex = Regex::new(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)\n").unwrap();
    let between_regex = Regex::new(r"(\w+) is between (\w+) and (\w+)\n").unwrap();

    for (file, input) in [
        ("input", include_str!("../input")),
        //("example", include_str!("../example")),
    ] {
        dbg!(file);
        let mut positions = HashMap::new();
        let mut unresolved_rel = Vec::<(String, i64, i64, String)>::new();
        let mut unresolved_between = Vec::<(String, String, String)>::new();

        for a in absolute_regex.captures_iter(input) {
            let name = a[1].to_string();
            let x = a[2].parse::<i64>()?;
            let y = a[3].parse::<i64>()?;
            positions.insert(name, (x, y));
        }

        for c in relative_regex.captures_iter(input) {
            let name = c[1].to_string();
            let dx = c[2].parse::<i64>()?;
            let dy = c[3].parse::<i64>()?;
            let from = c[4].to_string();

            let from_pos = positions.get(&from);
            if let Some(from_pos) = from_pos {
                positions.insert(name, (from_pos.0 + dx, from_pos.1 + dy));
            } else {
                unresolved_rel.push((name, dx, dy, from));
            }
        }

        for c in between_regex.captures_iter(input) {
            let name = c[1].to_string();
            let a = c[2].to_string();
            let b = c[3].to_string();

            let a_pos = positions.get(&a);
            let b_pos = positions.get(&b);

            if let (Some(a_pos), Some(b_pos)) = (a_pos, b_pos) {
                positions.insert(name, ((a_pos.0 + b_pos.0) / 2, (a_pos.1 + b_pos.1) / 2));
            } else {
                unresolved_between.push((name, a, b));
            }
        }

        let solver = Solver::new();
        let mut file = File::create("./foo.dot")?;
        writeln!(file, "digraph {{")?;
        for (name, (x, y)) in positions.iter() {
            let sx = Int::new_const(format!("{name}_x"));
            solver.assert(sx.eq(*x));
            check(&solver);

            let sy = Int::new_const(format!("{name}_y"));
            solver.assert(sy.eq(*y));
            check(&solver);
            writeln!(file, "{name} [shape=\"box\"]")?;
        }
        for (name, dx, dy, from) in unresolved_rel.iter() {
            let sx = Int::new_const(format!("{name}_x"));
            let from_x = Int::new_const(format!("{from}_x"));
            safe_assert(&solver, sx.eq(from_x + *dx), 1);
            check(&solver);

            let sy = Int::new_const(format!("{name}_y"));
            let from_y = Int::new_const(format!("{from}_y"));
            safe_assert(&solver, sy.eq(from_y + *dy), 2);
            check(&solver);

            writeln!(file, "{from} -> {name}")?;
        }
        for (name, a, b) in unresolved_between.iter() {
            let sx = Int::new_const(format!("{name}_x"));
            let ax = Int::new_const(format!("{a}_x"));
            let bx = Int::new_const(format!("{b}_x"));
            safe_assert(&solver, (sx * 2).eq(ax + bx), 1);
            check(&solver);

            let sy = Int::new_const(format!("{name}_y"));
            let ay = Int::new_const(format!("{a}_y"));
            let by = Int::new_const(format!("{b}_y"));
            safe_assert(&solver, (sy * 2).eq(ay + by), 2);
            writeln!(file, "{a} -> {name} [arrowhead=\"curve\"]")?;
            writeln!(file, "{b} -> {name} [arrowhead=\"curve\"]")?;
        }
        writeln!(file, "}}")?;

        let shovel_x = Int::new_const("SHOVEL_x");
        let shovel_y = Int::new_const("SHOVEL_y");

        let solutions = solver
            .solutions([&shovel_x, &shovel_y], false)
            .take(30)
            .collect_vec();
        dbg!(solutions);

        let solver = Solver::new();

        for (name, (x, y)) in positions.iter() {
            let sx = Int::new_const(format!("{name}_x"));
            solver.assert(sx.eq(*x));
            check(&solver);

            let sy = Int::new_const(format!("{name}_y"));
            solver.assert(sy.eq(*y));
            check(&solver);
        }
        for (name, dx, dy, from) in unresolved_rel.iter() {
            if name == "X" {
                let sx = Int::new_const(format!("{name}_x"));
                let from_x = Int::new_const(format!("{from}_x"));
                safe_assert(&solver, sx.eq(from_x + *dx), 1);
                check(&solver);

                let sy = Int::new_const(format!("{name}_y"));
                let from_y = Int::new_const(format!("{from}_y"));
                safe_assert(&solver, sy.eq(from_y + *dy), 2);
                check(&solver);
            }
        }
        for (name, dx, dy, from) in unresolved_rel.iter() {
            if name == "X" {
                let sx = Int::new_const(format!("{name}_x"));
                let from_x = Int::new_const(format!("{from}_x"));
                safe_assert(&solver, sx.eq(from_x + *dx), 1);
                check(&solver);

                let sy = Int::new_const(format!("{name}_y"));
                let from_y = Int::new_const(format!("{from}_y"));
                safe_assert(&solver, sy.eq(from_y + *dy), 2);
                check(&solver);
            }
        }
        for (name, a, b) in unresolved_between.iter() {
            let sx = Int::new_const(format!("{name}_x"));
            let ax = Int::new_const(format!("{a}_x"));
            let bx = Int::new_const(format!("{b}_x"));
            safe_assert(&solver, (sx * 2).eq(ax + bx), 1);
            check(&solver);

            let sy = Int::new_const(format!("{name}_y"));
            let ay = Int::new_const(format!("{a}_y"));
            let by = Int::new_const(format!("{b}_y"));
            safe_assert(&solver, (sy * 2).eq(ay + by), 2);
        }

        let x_x = Int::new_const("X_x");
        let x_y = Int::new_const("X_y");

        let solutions = solver
            .solutions([&x_x, &x_y], false)
            .take(300)
            .collect_vec();

        for y in -200..200 {
            for x in -200..200 {
                if solutions.iter().find(|s| s[0] == x && s[1] == y).is_some() {
                    print!("X");
                } else {
                    print!(" ");
                }
            }

            println!();
        }
        dbg!(solutions);

        //let mut temp_rel = Vec::new();
        //let mut temp_between = Vec::new();
        //while !unresolved_rel.is_empty() && !unresolved_between.is_empty() {
        //temp_between.clear();
        //temp_rel.clear();

        //for (name, dx, dy, from) in unresolved_rel.drain(..) {
        //let pos = positions.get(&from);
        //if let Some(pos) = pos {
        //positions.insert(name, (pos.0 + dx, pos.1 + dy));
        //} else {
        //temp_rel.push((name, dx, dy, from));
        //}
        //}
        //swap(&mut temp_rel, &mut unresolved_rel);
        //for (name, a, b) in unresolved_between.drain(..) {
        //let pos_a = positions.get(&a);
        //let pos_b = positions.get(&b);
        //let pos_name = positions.get(&name);
        //match (pos_name, pos_a, pos_b) {
        //(None, Some(pos_a), Some(pos_b)) => {
        //positions.insert(name, ((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2));
        //}
        //(Some(pos), Some(pos_a), None) => {
        //positions.insert(b, (2 * pos.0 - pos_a.0, 2 * pos.1 + pos_a.1));
        //}
        //(Some(pos), None, Some(pos_b)) => {
        //positions.insert(b, (2 * pos.0 - pos_b.0, 2 * pos.1 + pos_b.1));
        //}
        //_ => {
        //temp_between.push((name, a, b));
        //}
        //}
        //}
        //swap(&mut temp_between, &mut unresolved_between);
        //}
    }
    Ok(())
}
