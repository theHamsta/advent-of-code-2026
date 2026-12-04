//use regex::Regex;

use itertools::Itertools;

const INSTRUCTIONS: [u8; 6] = *b"roygbv";

fn find_solution(barcode: &str) -> anyhow::Result<usize> {
    let mut instruction = vec![];
    (1usize..barcode.len() + 1)
        .find(|&cycle_len| {
            instruction.clear();
            instruction.resize(cycle_len, b'?');
            let mut j = 0;
            for b in barcode.as_bytes().iter() {
                if *b == b'?' {
                    j += 1;
                    if j == cycle_len {
                        j = 0;
                    }
                    continue;
                }
                let inst_char = unsafe { instruction.get_unchecked_mut(j) };
                if *inst_char == b'?' {
                    *inst_char = *b;
                }
                if *inst_char != *b {
                    return false;
                }
                j += 1;
                if j == cycle_len {
                    j = 0;
                }
            }
            true
        })
        .ok_or_else(|| anyhow::anyhow!("Did not find a solution for {barcode:?}"))
}

#[allow(dead_code)]
fn find_solution_naive(barcode: &str) -> anyhow::Result<usize> {
    (1usize..barcode.len() + 1)
        .find(|&i| {
            for instruction in itertools::repeat_n(INSTRUCTIONS, i).multi_cartesian_product() {
                if instruction
                    .iter()
                    .cycle()
                    .take(barcode.len())
                    .zip(barcode.as_bytes().iter())
                    .all(|(i, b)| *i == *b || *b == b'?')
                {
                    return true;
                }
            }
            false
        })
        .ok_or_else(|| anyhow::anyhow!("Did not find a solution for {barcode:?}"))
}

fn main() -> anyhow::Result<()> {
    for (file, input) in [
        ("example", include_str!("../example")),
        ("input", include_str!("../input")),
    ] {
        dbg!(file);
        let mut part1 = 0;

        for barcode in input.lines().filter(|l| !l.is_empty()).map(|l| l.trim()) {
            let minimum = find_solution(barcode)?;
            part1 += minimum;
        }

        dbg!(part1);

        let part2 = find_solution(&input.replace("\n", ""))?;
        dbg!(part2);
    }
    Ok(())
}
