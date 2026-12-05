use std::collections::HashSet;

use itertools::{Itertools, repeat_n};
use regex::Regex;

#[derive(Debug, Eq, PartialEq)]
enum Instruction {
    Append(i64),
    Mul(i64),
    Div(i64),
    Replace { from: u8, to: u8 },
    Oct,
    Backspace,
}

impl Instruction {
    fn execute(&self, input: i64) -> anyhow::Result<i64> {
        let check = match self {
            Instruction::Append(a) => format!("{input}{a}").parse()?,
            Instruction::Mul(a) => input * a,
            Instruction::Div(a) => input / a,
            Instruction::Replace { from, to } => format!("{input}")
                .replace(&format!("{from}"), &format!("{to}"))
                .parse()?,
            Instruction::Oct => format!("{input:o}").parse()?,
            Instruction::Backspace => input / 10,
        };
        Ok(if check >= 10_000 { input } else { check })
    }
}

fn main() -> anyhow::Result<()> {
    let append_regex = Regex::new(r"\[(\d+)\]").unwrap();
    let div_regex = Regex::new(r"\[/(\d+)\]").unwrap();
    let mul_regex = Regex::new(r"\[\*(\d+)\]").unwrap();
    let replace_regex = Regex::new(r"\[(\d+)->(\d+)\]").unwrap();
    let bspc_regex = Regex::new(r"\[bksp\]").unwrap();
    let oct_regex = Regex::new(r"\[oct\]").unwrap();

    for (file, input) in [
        ("input", include_str!("../input")),
        ("example", include_str!("../example")),
    ] {
        dbg!(file);

        let mut instructions = Vec::new();
        instructions.extend(
            append_regex
                .captures_iter(input)
                .map(|c| Instruction::Append(c[1].parse().unwrap())),
        );
        instructions.extend(
            mul_regex
                .captures_iter(input)
                .map(|c| Instruction::Mul(c[1].parse().unwrap())),
        );
        instructions.extend(
            div_regex
                .captures_iter(input)
                .map(|c| Instruction::Div(c[1].parse().unwrap())),
        );
        instructions.extend(
            replace_regex
                .captures_iter(input)
                .map(|c| Instruction::Replace {
                    from: c[1].parse().unwrap(),
                    to: c[2].parse().unwrap(),
                }),
        );
        instructions.extend(oct_regex.captures_iter(input).map(|_| Instruction::Oct));
        instructions.extend(
            bspc_regex
                .captures_iter(input)
                .map(|_| Instruction::Backspace),
        );

        let mut numbers = HashSet::new();

        for i in 0..=3 {
            for insts in repeat_n(&instructions, i).multi_cartesian_product() {
                let mut acc = 0;
                for inst in insts.iter() {
                    acc = inst.execute(acc)?;
                }
                //dbg!(insts);
                //dbg!(acc);
                numbers.insert(acc);
            }
        }
        let part1 = numbers.iter().sum::<i64>();
        dbg!(part1);

        let mut numbers = HashSet::new();
        numbers.insert(0i64);
        let mut numbers_to_test = vec![0i64];

        while let Some(test) = numbers_to_test.pop() {
            for inst in instructions.iter() {
                let next = inst.execute(test)?;
                if !numbers.contains(&next) {
                    numbers.insert(next);
                    numbers_to_test.push(next);
                }
            }
        }

        let part2 = numbers.iter().sum::<i64>();
        dbg!(part2);
    }
    Ok(())
}
