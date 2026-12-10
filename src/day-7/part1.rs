use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut actions: HashMap<&str, Action> = HashMap::new();
    for line in input.lines() {
        let (subject, action) = parse_line(line);
        actions.entry(subject).insert_entry(action);
    }
    let (x, y) = compute(&actions, "SHOVEL");

    format!("{},{}", x, y)
}

fn compute(actions: &HashMap<&str, Action>, key: &str) -> (i32, i32) {
    match actions.get(key).unwrap() {
        Action::Position(coords) => *coords,
        Action::Vector(other, (xb, yb)) => {
            let (xa, ya) = compute(&actions, other);
            return (xa + xb, ya + yb);
        }
        Action::Between(a, b) => {
            let (xa, ya) = compute(&actions, a);
            let (xb, yb) = compute(&actions, b);
            return ((xa + xb) / 2, (ya + yb) / 2);
        }
    }
}

enum Action<'a> {
    Position((i32, i32)),
    Vector(&'a str, (i32, i32)),
    Between(&'a str, &'a str),
}

fn parse_line<'a>(line: &'a str) -> (&'a str, Action<'a>) {
    let (subject, right) = line.split_once(" is ").unwrap();
    if right.starts_with("at ") {
        let coords = parse_coords(&right[3..]);
        return (subject, Action::Position(coords));
    } else if right.starts_with("between ") {
        let (a, b) = right[8..].split_once(" and ").unwrap();
        return (subject, Action::Between(a, b));
    } else {
        let (a, b) = right.split_once(" from ").unwrap();
        let coords = parse_coords(&a);
        return (subject, Action::Vector(b, coords));
    }
}

// assumes "num1,num2", num can contain + or -
fn parse_coords(s: &str) -> (i32, i32) {
    let (left, right) = s.split_once(",").unwrap();
    (left.parse::<i32>().unwrap(), right.parse::<i32>().unwrap())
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
