use std::str::FromStr;

pub fn solve(input: &str) -> String {
    let mut lines = input.lines();

    let seed = get_parameter(lines.next().unwrap());
    let pwd_start: usize = get_parameter(lines.next().unwrap()).parse().unwrap();
    let pwd_len: usize = get_parameter(lines.next().unwrap()).parse().unwrap();

    let mut s = String::from_str(seed).unwrap();

    let mut n = 1;
    while s.len() < pwd_start + pwd_len {
        for k in 0..n {
            let mut chars = s.chars();
            s.push(chars.nth(2 * (n - 1) - k).unwrap());
        }
        n += 1;
    }
    s[(pwd_start - 1)..(pwd_start - 1 + pwd_len)].to_string()
}

fn get_parameter(line: &str) -> &str {
    let (_, val) = line.split_once(": ").unwrap();
    val
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn sample() {
        let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";
        assert_eq!(solve(input), "dceacbed");
    }
}
