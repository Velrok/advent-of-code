use std::fmt::Debug;
use std::str::FromStr;

pub fn parse_numbers<T: FromStr>(input: &str) -> Vec<T>
where
    T::Err: Debug,
{
    input
        .split_ascii_whitespace()
        .map(|s| s.parse().expect("Can't parse as number!"))
        .collect::<Vec<T>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    mod parse_numbers {
        use super::*;

        #[test]
        fn parses_whitespace_separated_numbers() {
            let parsed: Vec<i32> = parse_numbers("1 2 3");
            assert_eq!(parsed, vec![1, 2, 3]);
        }

        #[test]
        fn parses_newline_separated_numbers() {
            let parsed: Vec<i32> = parse_numbers("10\n20\n30\n");
            assert_eq!(parsed, vec![10, 20, 30]);
        }

        #[test]
        fn parses_negative_numbers() {
            let parsed: Vec<i64> = parse_numbers("-5 0 7");
            assert_eq!(parsed, vec![-5, 0, 7]);
        }

        #[test]
        fn parses_empty_input_to_empty_vec() {
            let parsed: Vec<i32> = parse_numbers("");
            assert!(parsed.is_empty());
        }

        #[test]
        #[should_panic(expected = "Can't parse as number!")]
        fn panics_on_invalid_input() {
            let _: Vec<i32> = parse_numbers("1 x 3");
        }

        #[test]
        fn parses_mixed_separators() {
            let parsed: Vec<i32> = parse_numbers("1\t2\r\n3  4\n");
            assert_eq!(parsed, vec![1, 2, 3, 4]);
        }

        #[test]
        fn parses_u64() {
            let parsed: Vec<u64> = parse_numbers("18446744073709551615 0");
            assert_eq!(parsed, vec![u64::MAX, 0]);
        }

        #[test]
        fn parses_f64() {
            let parsed: Vec<f64> = parse_numbers("1.5 -2.25");
            assert_eq!(parsed, vec![1.5, -2.25]);
        }
    }
}
