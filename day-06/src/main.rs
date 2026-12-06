use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use regex::Regex;

#[allow(dead_code)]
fn draw_coorindates(inv_coords: &HashMap<(i64, i64), i64>) {
    let itertools::MinMaxResult::MinMax(min_x, max_x) = inv_coords.keys().map(|v| v.0).minmax()
    else {
        todo!();
    };
    let itertools::MinMaxResult::MinMax(min_y, max_y) = inv_coords.keys().map(|v| v.1).minmax()
    else {
        todo!()
    };
    dbg!(min_x, max_x, min_y, max_y);

    for y in -50..50 {
        for x in -50..50 {
            if inv_coords.contains_key(&(x, y)) {
                print!("x");
            } else {
                print!(" ");
            }
        }
        println!();
    }
    println!("----------------------------------------------------------------------------------");
    //sleep(Duration::from_millis(100));
}

fn main() -> anyhow::Result<()> {
    let connection_regex = Regex::new(r"(\d+)-(.*)\n").unwrap();
    //let number_regex = Regex::new(r"(\d+)\n").unwrap();
    for (file, input) in [
        ("input", include_str!("../input")),
        ("example", include_str!("../example")),
    ] {
        dbg!(file);

        let mut connections = HashMap::<i64, HashSet<i64>>::new();

        connection_regex.captures_iter(input).for_each(|c| {
            let origin = c[1].parse::<i64>().unwrap();
            let dests = c[2].split(',').flat_map(|d| d.parse::<i64>());

            for dest in dests {
                connections.entry(origin).or_default().insert(dest);
                connections.entry(dest).or_default().insert(origin);
            }
        });

        let mut distance_to_border = HashMap::new();

        let mut wave_to_add = vec![];

        let mut last_added = None;
        for i in 0..=i64::MAX {
            for (key, connections) in connections.iter() {
                if connections
                    .iter()
                    .filter(|c| !distance_to_border.contains_key(*c))
                    .count()
                    < 4
                    && !distance_to_border.contains_key(key)
                {
                    wave_to_add.push(key);
                }
            }
            for w in wave_to_add.drain(..) {
                distance_to_border.insert(*w, i);
                last_added = Some(*w);
            }
            if distance_to_border.len() == connections.len() {
                break;
            }
        }

        let part1 = last_added.unwrap();
        dbg!(part1);

        let center = part1;

        let mut constraints = HashMap::new();
        let goal_id = if file == "example" {
            constraints.insert(1, (11, 20));
            constraints.insert(2, (10, 22));
            constraints.insert(3, (12, 20));
            7
        } else {
            constraints.insert(1, (47, 30));
            constraints.insert(2, (29, 59));
            constraints.insert(3, (56, 35));
            2026
        };

        'outer: for assingment in [(1, 0), (0, 1), (-1, 0), (0, -1)].iter().permutations(4) {
            let mut coordinates = HashMap::new();
            let mut inv_coordinates = HashMap::new();
            let mut offset_x = None;
            let mut offset_y = None;

            coordinates.insert(center, (0, 0));
            inv_coordinates.insert((0, 0), center);
            let center_neighbors = connections[&center].clone();

            for (n, dir) in center_neighbors.iter().zip(assingment) {
                let mut cur = n;
                coordinates.insert(*cur, (dir.0, dir.1));
                inv_coordinates.insert((dir.0, dir.1), *cur);
                loop {
                    let cur_coord = coordinates[cur];
                    let cur_dis = distance_to_border[cur];
                    let next = connections[cur]
                        .iter()
                        .find(|c| distance_to_border[c] < cur_dis);
                    if let Some(next) = next {
                        coordinates.insert(*next, (cur_coord.0 + dir.0, cur_coord.1 + dir.1));
                        inv_coordinates.insert((cur_coord.0 + dir.0, cur_coord.1 + dir.1), *next);

                        //draw_coorindates(&inv_coordinates);
                        debug_assert!(
                            coordinates.values().count() == coordinates.values().unique().count(),
                            "not unique {coordinates:?}"
                        );
                        cur = next;
                    } else {
                        break;
                    }
                }
            }

            let mut prev = coordinates.len();
            while coordinates.len() < connections.len() {
                for (k, v) in connections.iter() {
                    if coordinates.contains_key(k) {
                        continue;
                    }
                    let neighbors_coordinates = v
                        .iter()
                        .flat_map(|v| coordinates.get(v).copied())
                        .collect_vec();
                    let mut my_coords = match neighbors_coordinates.as_slice() {
                        //[(ax, ay), (bx, by), ..] if *ax == *bx && *ay == by + 2 => vec![(*bx, by + 1)],
                        //[(ax, ay), (bx, by), ..] if *ax == *bx && *ay == by - 2 => vec![(*bx, by - 1)],
                        //[(ax, ay), (bx, by), ..] if *ax == bx + 2 && *ay == *by => vec![(bx + 1, *by)],
                        //[(ax, ay), (bx, by), ..] if *ax == bx - 2 && *ay == *by => vec![(bx - 1, *by)],
                        [(ax, ay), (bx, by), ..] if *ax == bx + 1 && *ay == by + 1 => {
                            vec![(bx + 1, *by), (*bx, *by + 1)]
                        }
                        [(ax, ay), (bx, by), ..] if *ax == bx - 1 && *ay == by + 1 => {
                            vec![(bx - 1, *by), (*bx, *by + 1)]
                        }
                        [(ax, ay), (bx, by), ..] if *ax == bx + 1 && *ay == by - 1 => {
                            vec![(bx + 1, *by), (*bx, *by - 1)]
                        }
                        [(ax, ay), (bx, by), ..] if *ax == bx - 1 && *ay == by - 1 => {
                            vec![(bx - 1, *by), (*bx, *by - 1)]
                        }
                        //unmatched @ [_a, _b, ..] => {
                        //dbg!(&coordinates, k, unmatched);
                        //debug_assert!(
                        //coordinates.values().count() == coordinates.values().unique().count()
                        //);
                        //panic!("{unmatched:?}")
                        //}
                        _ => vec![],
                    };
                    my_coords.retain(|c| !inv_coordinates.contains_key(c));

                    if my_coords.len() == 1 {
                        inv_coordinates.insert(my_coords[0], *k);
                        coordinates.insert(*k, my_coords[0]);

                        if let Some(constraint) = constraints.get(k) {
                            let dx = constraint.0 - my_coords[0].0;
                            let dy = constraint.1 - my_coords[0].1;
                            if let Some(offset_x) = offset_x {
                                if offset_x != dx {
                                    continue 'outer;
                                }
                            } else {
                                offset_x = Some(dx);
                            }
                            if let Some(offset_y) = offset_y {
                                if offset_y != dy {
                                    continue 'outer;
                                }
                            } else {
                                offset_y = Some(dy);
                            }
                        }

                        //draw_coorindates(&inv_coordinates);
                    }
                }
                if prev == coordinates.len() {
                    continue 'outer;
                }

                prev = coordinates.len();
            }
            dbg!(coordinates.len() == connections.len());

            //draw_coorindates(&inv_coordinates);
            debug_assert!(coordinates.values().count() == coordinates.values().unique().count());
            let goal_coord = coordinates[&goal_id];
            let goal_cord = (
                goal_coord.0 + offset_x.unwrap(),
                goal_coord.1 + offset_y.unwrap(),
            );
            dbg!(goal_id);
            dbg!(goal_cord);
        }

        let part2 = 0;
        dbg!(part2);
    }
    Ok(())
}
