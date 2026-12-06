use std::collections::HashSet;

pub fn solve(input: &str) -> String {
    let mut outputs: HashSet<u32> = HashSet::new();
    let fns = parse_input(input);

    let mut to_visit: Vec<u32> = Vec::new();
    to_visit.push(0);
    outputs.insert(0);

    while let Some(num) = to_visit.pop() {
        for button in &fns {
            let res = button(num);
            if outputs.insert(res) {
                to_visit.push(res);
            }
        }
    }

    let sum: u32 = outputs.iter().sum();
    sum.to_string()
}

fn parse_input(input: &str) -> Vec<Box<dyn Fn(u32) -> u32>> {
    let mut fns: Vec<Box<dyn Fn(u32) -> u32>> = Vec::new();
    for button in input.split(' ') {
        if button == "[bksp]" {
            // removes the rightmost digit
            fns.push(Box::new(|acc: u32| acc.div_euclid(10)));
        } else if button == "[oct]" {
            // assumes this is octal representation
            fns.push(Box::new(|acc: u32| {
                let s = format!("{acc:o}");
                let res = s.parse().unwrap();
                if res >= 10000 { acc } else { res }
            }));
        } else if button.starts_with("[*") {
            let val: u32 = (button.bytes().nth(2).unwrap() - b'0') as u32;
            fns.push(Box::new(move |acc: u32| {
                let res = acc * val;
                if res >= 10000 { acc } else { res }
            }));
        } else if button.starts_with("[/") {
            let val: u32 = (button.bytes().nth(2).unwrap() - b'0') as u32;
            fns.push(Box::new(move |acc: u32| acc.div_euclid(val)));
        } else if button.contains("->") {
            let digit_from: u8 = button.as_bytes()[1];
            let digit_to: u8 = button.as_bytes()[4];
            fns.push(Box::new(move |acc: u32| {
                let bytes: Vec<u8> = acc
                    .to_string()
                    .as_bytes()
                    .iter()
                    .map(|&x| if x == digit_from { digit_to } else { x })
                    .collect();
                let s = String::from_utf8(bytes).unwrap();
                s.parse().unwrap()
            }))
        } else if button.len() == 3 {
            let digit: u32 = (button.as_bytes()[1] - b'0') as u32;
            fns.push(Box::new(move |acc: u32| {
                let res = acc * 10 + digit;
                if res >= 10000 { acc } else { res }
            }))
        } else {
            unreachable!()
        }
    }
    fns
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve(input), "35332647");
    }

    #[test]
    fn test_parse_input() {
        let result = parse_input("[3]");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0](1), 13);
        assert_eq!(result[0](0), 3);

        let result = parse_input("[3->5]");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0](303), 505);

        let result = parse_input("[*6]");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0](1), 6);

        let result = parse_input("[oct]");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0](123), 173);
    }
}
