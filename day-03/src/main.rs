//use regex::Regex;

use std::collections::{HashMap, HashSet};

use itertools::Itertools;

fn main() -> anyhow::Result<()> {
    for (file, input) in [
        ("input", include_str!("../input")),
        ("example", include_str!("../example")),
    ] {
        dbg!(file);
        let mut part1 = 0;

        let field = input
            .lines()
            .map(|l| l.trim().bytes().map(|b| b == b'#').collect_vec())
            .collect_vec();

        let mut line_map = HashMap::<usize, Vec<usize>>::new();
        let mut positions = HashSet::<(i64, i64)>::new();

        for (y, line) in field.iter().enumerate() {
            for (x, occupied) in line.iter().enumerate() {
                if *occupied {
                    line_map.entry(y).or_default().push(x);
                    positions.insert((x as i64, y as i64));
                }
            }
        }

        for (y, line) in line_map.iter() {
            for (a, b) in line.iter().copied().tuple_combinations() {
                let dy = y + (b - a);
                if let Some(other_line) = line_map.get(&dy)
                    && other_line.binary_search(&a).is_ok()
                    && other_line.binary_search(&b).is_ok()
                {
                    part1 += 1;
                }
            }
        }
        dbg!(part1);

        let mut rects = HashSet::new();
        for (a, b) in positions.iter().tuple_combinations() {
            let ab = (b.0 - a.0, b.1 - a.1);
            let bc = (-ab.1, ab.0);
            let cd = (-bc.1, bc.0);
            //let da = (-cd.1, cd.0);

            let pos0 = a;
            let pos1 = (pos0.0 + ab.0, pos0.1 + ab.1);
            let pos2 = (pos1.0 + bc.0, pos1.1 + bc.1);
            let pos3 = (pos2.0 + cd.0, pos2.1 + cd.1);

            debug_assert!(positions.contains(pos0));
            debug_assert!(positions.contains(&pos1));
            if positions.contains(&pos2) && positions.contains(&pos3) {
                let mut sort = vec![*pos0, pos1, pos2, pos3];
                sort.sort();
                rects.insert(sort);
            }
        }
        let part2 = rects.len();

        dbg!(part2);
    }
    Ok(())
}
