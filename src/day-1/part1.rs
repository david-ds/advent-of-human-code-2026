use std::collections::HashMap;

use aoc::helpers::read_u64s;

pub fn solve(input: &str) -> String {
    let mut counts: HashMap<u64, i32> = HashMap::new();

    for num in read_u64s(input) {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut vec: Vec<(u64, i32)> = counts.into_iter().collect();
    vec.sort_unstable_by_key(|&(_, v)| -v);

    let result = vec[0].0 * vec[1].0 * vec[2].0;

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
