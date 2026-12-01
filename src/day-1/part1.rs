use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut counts: HashMap<&str, i32> = HashMap::new();

    for line in input.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut vec: Vec<(&str, i32)> = counts.into_iter().collect();
    vec.sort_unstable_by_key(|&(_, v)| -v);

    let result = vec[0].0.parse::<i32>().unwrap()
        * vec[1].0.parse::<i32>().unwrap()
        * vec[2].0.parse::<i32>().unwrap();

    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    #[ignore = "fill in the sample and implement solve first"]
    fn sample() {
        let input = "sample input";
        assert_eq!(solve(input), "expected answer");
    }
}
