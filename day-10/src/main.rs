use std::{
    collections::{HashMap, VecDeque},
    thread::sleep,
    time::Duration,
};

use itertools::Itertools;
use smallvec::SmallVec;

#[allow(dead_code)]
fn plot_region(region: &[&[u8]]) {
    for line in region.iter() {
        for tile in line.iter() {
            print!("{}", *tile as char);
        }
        println!();
    }
    println!();
}

type VecType = SmallVec<[(u8, u8); 16]>;

#[allow(dead_code)]
fn plot_region_with_state(region: &[&[u8]], state: &[(usize, usize)]) {
    for (y, line) in region.iter().enumerate() {
        for (x, &tile) in line.iter().enumerate() {
            if state.iter().contains(&(x, y)) {
                print!("█");
            } else {
                print!("{}", tile as char);
            }
        }
        println!();
    }
    println!();
    sleep(Duration::from_millis(100));
}

fn hamming_to_next_shelter(robot: (usize, usize), shelters: &[(usize, usize)]) -> usize {
    assert!(!shelters.is_empty());
    shelters
        .iter()
        .map(|s| (s.0.abs_diff(robot.0)) + s.1.abs_diff(robot.1))
        .min()
        .expect("min when shelters non-empty")
}

fn main() -> anyhow::Result<()> {
    for (file, input) in [
        ("input", include_str!("../input")),
        ("example", include_str!("../example")),
    ] {
        dbg!(file);

        let regions = input
            .split("\n\n")
            .filter(|r| !r.is_empty())
            .map(|r| r.trim().lines().map(|l| l.as_bytes()).collect_vec());

        let mut part1 = 1u64;
        let mut best_paths = Vec::new();
        for region in regions {
            let best_paths = best_paths.push_mut(Vec::new());
            let mut robots = vec![];

            for (y, line) in region.iter().enumerate() {
                for (x, &tile) in line.iter().enumerate() {
                    if tile == b'@' {
                        robots.push((x, y));
                    }
                }
            }

            let mut visited = HashMap::new();
            let mut todo = VecDeque::new();
            let mut sum = 0;

            for robot in robots {
                visited.clear();
                todo.clear();

                todo.push_front((robot, 1u64, (0usize, 0usize)));
                'outer: while let Some((next, dist, pred)) = todo.pop_front() {
                    visited.insert(next, (dist, pred));

                    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                        let nx = (next.0 as i32 + dx) as usize;
                        let ny = (next.1 as i32 + dy) as usize;
                        if visited.contains_key(&(nx, ny)) {
                            continue;
                        }
                        let neighbor = region[ny][nx];
                        match neighbor {
                            b'#' => {}
                            b'.' | b'@' => {
                                todo.push_back(((nx, ny), dist + 1, next));
                            }
                            b'S' => {
                                let best_path = best_paths.push_mut(Vec::new());
                                best_path.push((nx, ny));
                                let mut cur = next;
                                while cur != (0, 0) {
                                    best_path.push(cur);
                                    cur = visited[&cur].1;
                                }
                                sum += dist;

                                break 'outer;
                            }
                            _ => unreachable!("{}", neighbor as char),
                        }
                    }
                }
            }
            if sum != 0 {
                part1 *= sum;
            }
        }
        dbg!(part1);

        let regions = input
            .split("\n\n")
            .filter(|r| !r.is_empty())
            .map(|r| r.trim().lines().map(|l| l.as_bytes()).collect_vec());
        let mut part2 = 1u64;

        for (r, region) in regions.enumerate() {
            let best_paths = &best_paths[r];
            dbg!(&region.len());
            let mut robots = vec![];
            let mut shelters = vec![];

            for y in 0..region.len() {
                for (x, &tile) in region[y].iter().enumerate().take(region[0].len()) {
                    if tile == b'@' {
                        robots.push((x, y));
                    } else if tile == b'S' {
                        shelters.push((x, y));
                    }
                }
            }

            let mut visited = HashMap::new();
            let mut todo = VecDeque::new();
            let mut sum = 0;
            let mut max_dist = 0;

            visited.insert(
                robots
                    .iter()
                    .map(|&(rx, ry)| (rx as u8, ry as u8))
                    .collect::<VecType>(),
                (),
            );
            todo.push_back((
                0u64,
                robots
                    .iter()
                    .map(|&(rx, ry)| (rx as u8, ry as u8))
                    .collect::<VecType>(),
            ));

            'outer: while let Some((dist, next)) = todo.pop_front() {
                if dist > max_dist {
                    dbg!(max_dist);
                    max_dist = dist;
                }
                //match visited.entry(next.clone()) {
                //std::collections::hash_map::Entry::Occupied(mut occupied_entry) => {
                //if *occupied_entry.get() > dist {
                //occupied_entry.insert(dist);
                //}
                //}
                //std::collections::hash_map::Entry::Vacant(vacant_entry) => {
                //vacant_entry.insert(dist);
                //}
                //}
                //visited.insert(next.clone(), dist);
                //if dist > max_dist {
                //max_dist = dist;
                //dbg!(max_dist);
                //}
                //plot_region_with_state(&region, &next);

                'directions: for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    let mut next_state: VecType = smallvec::smallvec![];
                    let mut deviation = 0;
                    for (i, robot) in next.iter().copied().enumerate() {
                        let best_path = &best_paths[i];
                        let nx = (robot.0 as i32 + dx) as usize;
                        let ny = (robot.1 as i32 + dy) as usize;
                        deviation += best_path
                            .iter()
                            .map(|b| b.0.abs_diff(nx) + b.1.abs_diff(ny))
                            .min()
                            .unwrap();
                        let neighbor = region[ny][nx];
                        let next_pos = match neighbor {
                            b'#' => robot,
                            b'.' | b'@' | b'S' => (nx as u8, ny as u8),
                            _ => unreachable!("{}", neighbor as char),
                        };
                        next_state.push(next_pos);
                    }
                    if next_state
                        .iter()
                        .all(|pos| region[pos.1 as usize][pos.0 as usize] == b'S')
                    {
                        dbg!(dist + 1);
                        sum += dist + 1;
                        break 'outer;
                    }
                    if deviation > 30 {
                        continue 'directions;
                    }
                    match visited.entry(next_state.clone()) {
                        std::collections::hash_map::Entry::Occupied(_) => {}
                        std::collections::hash_map::Entry::Vacant(vacant_entry) => {
                            vacant_entry.insert(());
                            todo.push_back((dist + 1, next_state));
                        }
                    }
                    //match visited.get(&next_state) {
                    //Some(other_dist) if *other_dist <= dist + 1 => {}
                    //Some(_) => {
                    //visited.insert(next_state.clone(), dist + 1);
                    //let heur = dist
                    //+ 1
                    //+ next_state
                    //.iter()
                    //.map(|r| hamming_to_next_shelter(*r, &shelters) as u64)
                    //.sum::<u64>();
                    //todo.push(Reverse((heur, dist + 1, next_state)));
                    //}
                    //None => {
                    //let heur = dist
                    //+ 1
                    //+ next_state
                    //.iter()
                    //.map(|r| hamming_to_next_shelter(*r, &shelters) as u64)
                    //.sum::<u64>();
                    //todo.push(Reverse((heur, dist + 1, next_state)));
                    //}
                    //}
                }
            }
            if sum != 0 {
                part2 *= sum;
            } else {
                assert!(visited.is_empty());
                assert!(!visited.keys().any(|positions| {
                    positions
                        .iter()
                        .all(|p| region[p.1 as usize][p.0 as usize] == b'S')
                }));
                //for v in visited.keys() {
                //plot_region_with_state(&region, v);
                //}
            }
        }
        dbg!(part2);
    }
    // 30240000
    // 30240000
    // 2328480000
    // 1360800000
    //937440000
    //816480000 : 15
    //695520000 : 18
    //695520000 : 22
    //695520000 : 25
    Ok(())
}
