pub fn solve(input: &str) -> String {
    let mut lines = input.lines();

    let seed = get_parameter(lines.next().unwrap());
    let seed_len = seed.len() as u64;
    let chars: Vec<char> = seed.chars().collect();
    let pwd_start: u64 =
        100000000000000u64 + get_parameter(lines.next().unwrap()).parse::<u64>().unwrap();
    let pwd_len: u64 = get_parameter(lines.next().unwrap()).parse().unwrap();

    let mut resp = String::with_capacity(pwd_len as usize);
    for idx in pwd_start - 1..pwd_start + pwd_len - 1 {
        let mut cur = idx;
        while cur >= seed_len {
            let round = compute_rounds(cur, seed_len);
            let k = cur - (seed_len + round * (round - 1) / 2);
            cur = 2 * (round - 1) - k;
        }
        resp.push(chars[cur as usize]);
    }
    resp
}

fn get_parameter(line: &str) -> &str {
    let (_, val) = line.split_once(": ").unwrap();
    val
}

fn compute_rounds(target_index: u64, initial_length: u64) -> u64 {
    if target_index < initial_length {
        return 0;
    }
    // lower-bound: it's higher than sqrt(2*(desired_length - initial_length))
    let mut n = ((2.0 * (target_index - initial_length) as f64).sqrt()).floor() as u64;
    while initial_length + n * (n + 1) / 2 <= target_index {
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";
        assert_eq!(solve(input), "edebcaac");
    }

    #[test]
    fn test_compute_rounds() {
        assert_eq!(compute_rounds(5, 5), 1);
        for k in 11..=14 {
            assert_eq!(compute_rounds(k, 5), 4);
        }
    }
}
