use itertools::Itertools;
//use regex::Regex;

fn password_lenght_after_step(seed_len: usize, step: usize) -> usize {
    seed_len + ((step + 1) * step) / 2
}

// if your quadratic solution formula doesn't work 🤷
// or is slower
fn steps_needed(seed_len: usize, max_len: usize) -> usize {
    //let d = (max_len - seed_len) as u128;
    //// Integer equivalent of ceil((sqrt(8d + 1) - 1) / 2)
    //let steps_needed = ((8 * d).isqrt() + 1).div_ceil(2) as usize;

    let mut steps_needed = 1;
    let mut password_len = 0usize;
    while password_len <= max_len {
        steps_needed += 1;
        password_len = password_lenght_after_step(seed_len, steps_needed);
    }
    steps_needed
}

fn main() -> anyhow::Result<()> {
    //let range_regex = Regex::new(r"(\d+)-(\d+)").unwrap();
    //let number_regex = Regex::new(r"(\d+)\n").unwrap();
    for (file, input) in [
        ("input", include_str!("../input")),
        ("example", include_str!("../example")),
    ] {
        dbg!(file);

        let mut lines = input.lines();
        let seed = lines.next().unwrap().split(':').nth(1).unwrap().trim();
        let seed_len = seed.len();
        let start = lines
            .next()
            .unwrap()
            .split(':')
            .nth(1)
            .unwrap()
            .trim()
            .parse::<u64>()?;
        let length = lines
            .next()
            .unwrap()
            .split(':')
            .nth(1)
            .unwrap()
            .trim()
            .parse::<u64>()?;

        dbg!(seed);
        dbg!(start);
        dbg!(length);

        let mut password = seed.as_bytes().to_vec();
        let mut step = 1usize;
        while password.len() < start as usize - 1 + length as usize {
            debug_assert_eq!(password.len(), seed_len + (step * (step - 1)) / 2);

            for j in (step - 1..step - 1 + step).rev() {
                password.push(password[j]);
            }
            for i in 0..step {
                debug_assert_eq!(
                    password[seed_len + (step * (step - 1)) / 2 + i],
                    password[2 * step - 2 - i]
                );
            }

            debug_assert_eq!(password.len(), seed_len + ((step + 1) * step) / 2);

            //dbg!(step);
            //dbg!(password.len());
            //dbg!(str::from_utf8(&password));
            step += 1;
        }

        let part1 =
            str::from_utf8(&password[start as usize - 1..start as usize - 1 + length as usize])
                .unwrap();
        dbg!(part1);

        let start = start as usize + 100000000000000 - 1;
        let end = start + length as usize;
        let mut step = steps_needed(seed_len, end);

        //let d = (end - seed_len as u64) as f64;
        //let steps_needed = ((8.0 * d + 1.0).sqrt() - 0.5).ceil() as usize;

        let mut positions_needed = (start..end).collect_vec();

        let mut max = end - 1;
        while max >= password.len() {
            max = 0;
            for i in 0..step {
                let a = seed_len + (step * (step - 1)) / 2 + i;
                let b = 2 * step - 2 - i;
                debug_assert!(b < a, "{b} < {a}");
                for p in positions_needed.iter_mut() {
                    if *p == a {
                        *p = b;
                    }
                    max = max.max(*p);
                }
            }
            step = steps_needed(seed_len, max);
        }

        let slice = positions_needed.iter().map(|p| password[*p]).collect_vec();
        let part2 = str::from_utf8(&slice).unwrap();
        dbg!(part2);
    }
    Ok(())
}
