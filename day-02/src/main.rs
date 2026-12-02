use std::collections::HashMap;

use itertools::Itertools;

#[derive(Eq, Hash, PartialEq, Debug)]
struct State {
    program: [usize; 6],
    pos_modulo: usize,
    first_step: bool,
}

fn get_steps(state: State, waypoints: &[u8], cache: &mut HashMap<State, usize>) -> usize {
    if state.program.iter().all(|p| *p == 0) {
        return 0;
    }

    if let Some(cached) = cache.get(&state) {
        return *cached;
    }

    let mut max = 0;
    for i in 0..state.program.len() {
        if state.program[i] == 0 {
            continue;
        }
        let mut program = state.program;
        if state.first_step {
            program[i] -= 1;

            let instruction = match i {
                0 => b'r',
                1 => b'o',
                2 => b'y',
                3 => b'g',
                4 => b'b',
                5 => b'v',
                _ => unreachable!(),
            };
            let mut pos = state.pos_modulo;

            loop {
                pos += 1;
                if waypoints[pos % waypoints.len()] == instruction {
                    break;
                }
            }
            let next_state = State {
                program,
                pos_modulo: pos % waypoints.len(),
                first_step: false,
            };
            max = max.max((pos - state.pos_modulo) + get_steps(next_state, waypoints, cache));
        } else {
            let factor = program[i];
            program[i] = 0;

            let instruction = match i {
                0 => b'r',
                1 => b'o',
                2 => b'y',
                3 => b'g',
                4 => b'b',
                5 => b'v',
                _ => unreachable!(),
            };
            let mut pos = state.pos_modulo;

            loop {
                pos += 1;
                if waypoints[pos % waypoints.len()] == instruction {
                    break;
                }
            }
            let next_state = State {
                program,
                pos_modulo: pos % waypoints.len(),
                first_step: false,
            };
            max = max.max(
                (pos - state.pos_modulo)
                    + (factor - 1) * waypoints.len()
                    + get_steps(next_state, waypoints, cache),
            );
        }
    }
    cache.insert(state, max);

    max
}

fn main() -> anyhow::Result<()> {
    let input = include_str!("../input").trim();

    let waypoints = "roygbv".as_bytes();
    let mut waypoints_it = waypoints.iter().cycle();
    let mut part1 = 0;

    waypoints_it.next().unwrap();
    for c in input.as_bytes().iter() {
        loop {
            let next = waypoints_it.next().unwrap();
            part1 += 1;
            if c == next {
                break;
            }
        }
    }
    dbg!(part1);

    let program = input
        .as_bytes()
        .iter()
        .map(|c| match c {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        })
        .collect_vec();

    let mut counter = HashMap::<u8, usize>::new();
    for p in program.iter() {
        *counter.entry(*p).or_default() += 1usize;
    }

    let part2 = get_steps(
        State {
            program: [
                counter.get(&0).cloned().unwrap_or_default(),
                counter.get(&1).cloned().unwrap_or_default(),
                counter.get(&2).cloned().unwrap_or_default(),
                counter.get(&3).cloned().unwrap_or_default(),
                counter.get(&4).cloned().unwrap_or_default(),
                counter.get(&5).cloned().unwrap_or_default(),
            ],
            pos_modulo: 0,
            first_step: true,
        },
        waypoints,
        &mut Default::default(),
    );

    dbg!(part2);
    Ok(())
}
