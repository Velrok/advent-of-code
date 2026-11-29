use std::fmt::Debug;
use std::ops::{Add, Mul, Sub};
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

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

impl<T: From<i8>> Point<T> {
    pub fn up() -> Self {
        Point {
            x: T::from(0),
            y: T::from(-1),
        }
    }

    pub fn down() -> Self {
        Point {
            x: T::from(0),
            y: T::from(1),
        }
    }

    pub fn left() -> Self {
        Point {
            x: T::from(-1),
            y: T::from(0),
        }
    }

    pub fn right() -> Self {
        Point {
            x: T::from(1),
            y: T::from(0),
        }
    }
}

impl<T: Add<Output = T>> Add for Point<T> {
    type Output = Point<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: Sub<Output = T>> Sub for Point<T> {
    type Output = Point<T>;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

macro_rules! impl_dist_manhattan {
    // we pattern match, ' => ' is a literal here
    // $point_t is the var name and ty is its type
    // with ty being rust for type so we expect a type for $point_t
    // $out_t is the same so its Type => Type
    ($point_t:ty => $out_t:ty) => {
        // this is then just substitution
        impl Point<$point_t> {
            pub fn dist_manhattan(&self, rhs: Self) -> $out_t {
                // we do this macro thing because abs_diff isn't a trait
                // so we can't trait bind the impl
                // but this allows us to write the same function multiple times
                self.x.abs_diff(rhs.x) + self.y.abs_diff(rhs.y)
            }
        }
    };
}

// all the types what implement abs_diff and we may care about for AoC
impl_dist_manhattan!(usize => usize);
impl_dist_manhattan!(isize => usize);
impl_dist_manhattan!(i8 => u8);
impl_dist_manhattan!(u8 => u8);
impl_dist_manhattan!(i16 => u16);
impl_dist_manhattan!(u16 => u16);
impl_dist_manhattan!(i32 => u32);
impl_dist_manhattan!(u32 => u32);
impl_dist_manhattan!(i64 => u64);
impl_dist_manhattan!(u64 => u64);
impl_dist_manhattan!(i128 => u128);
impl_dist_manhattan!(u128 => u128);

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

    mod dist_manhattan {
        use super::*;

        #[test]
        fn is_zero_for_identical_points() {
            let p = Point { x: 3i32, y: 4 };
            assert_eq!(p.dist_manhattan(p), 0);
        }

        #[test]
        fn sums_x_and_y_differences() {
            let a = Point { x: 1i32, y: 2 };
            let b = Point { x: 4, y: 6 };
            assert_eq!(a.dist_manhattan(b), 7);
        }

        #[test]
        fn is_symmetric() {
            let a = Point { x: -2i32, y: 5 };
            let b = Point { x: 3, y: -1 };
            assert_eq!(a.dist_manhattan(b), b.dist_manhattan(a));
        }

        #[test]
        fn handles_points_across_the_origin() {
            let a = Point { x: -3i32, y: -4 };
            let b = Point { x: 3, y: 4 };
            assert_eq!(a.dist_manhattan(b), 14);
        }

        #[test]
        fn handles_unsigned_without_underflow() {
            let a = Point { x: 2usize, y: 9 };
            let b = Point { x: 10usize, y: 1 };
            assert_eq!(a.dist_manhattan(b), 16);
        }

        #[test]
        fn returns_unsigned_for_signed_extremes() {
            let a = Point { x: i32::MIN, y: 0 };
            let b = Point { x: i32::MAX, y: 0 };
            assert_eq!(a.dist_manhattan(b), u32::MAX);
        }
    }
}
