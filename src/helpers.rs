//! Reusable functions for puzzle solutions.

// read_u64s assumes an input with one number per line
pub fn read_u64s(input: &str) -> impl Iterator<Item = u64> + '_ {
    let mut bytes = input.bytes();
    std::iter::from_fn(move || {
        let mut num: u64 = 0;
        for b in &mut bytes {
            match b {
                b'0'..=b'9' => {
                    num = 10 * num + (b - b'0') as u64;
                }
                b'\n' => return Some(num),
                _ => panic!("unsupported character"),
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::read_u64s;

    #[test]
    fn test_read_u64() {
        assert_eq!(read_u64s("123\n").collect::<Vec<u64>>(), [123]);
        assert_eq!(read_u64s("123\n456\n").collect::<Vec<u64>>(), [123, 456]);
        assert_eq!(read_u64s("123\n123\n").collect::<Vec<u64>>(), [123, 123]);
    }
}
