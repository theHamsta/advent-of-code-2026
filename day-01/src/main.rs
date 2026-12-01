use std::collections::HashMap;

use itertools::Itertools;

fn main() -> anyhow::Result<()> {
    let input = include_str!("../input");

    let mut counter: HashMap<u64, u64> = HashMap::new();

    for l in input.lines().flat_map(|l| l.parse::<u64>()) {
        *counter.entry(l).or_default() += 1;
    }

    let part1 = counter
        .iter()
        .sorted_unstable_by_key(|&(_k, &v)| v)
        .rev()
        .take(3)
        .map(|(k, _v)| k)
        .product::<u64>();
    dbg!(part1);

    let part2 = counter
        .iter()
        .sorted_unstable_by_key(|&(_k, &v)| v)
        .take(3)
        .map(|(k, _v)| k)
        .product::<u64>();
    dbg!(part2);

    Ok(())
}
