use std::ops::{Add, Sub};

#[derive(Ord, Hash, Debug, Copy, Clone, PartialEq, Eq, PartialOrd)]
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

    mod point_directions {
        use super::*;

        #[test]
        fn up_decreases_y() {
            assert_eq!(Point::<i32>::up(), Point { x: 0, y: -1 });
        }

        #[test]
        fn down_increases_y() {
            assert_eq!(Point::<i32>::down(), Point { x: 0, y: 1 });
        }

        #[test]
        fn left_decreases_x() {
            assert_eq!(Point::<i32>::left(), Point { x: -1, y: 0 });
        }

        #[test]
        fn right_increases_x() {
            assert_eq!(Point::<i32>::right(), Point { x: 1, y: 0 });
        }

        #[test]
        fn opposite_directions_cancel_out() {
            let zero = Point { x: 0isize, y: 0 };
            assert_eq!(Point::<isize>::up() + Point::down(), zero);
            assert_eq!(Point::<isize>::left() + Point::right(), zero);
        }

        #[test]
        fn works_for_floats() {
            assert_eq!(Point::<f64>::left(), Point { x: -1.0, y: 0.0 });
        }
    }

    mod point_ops {
        use super::*;

        #[test]
        fn add_adds_componentwise() {
            let a = Point { x: 1, y: 2 };
            let b = Point { x: 10, y: 20 };
            assert_eq!(a + b, Point { x: 11, y: 22 });
        }

        #[test]
        fn sub_subtracts_componentwise() {
            let a = Point { x: 10, y: 20 };
            let b = Point { x: 1, y: 2 };
            assert_eq!(a - b, Point { x: 9, y: 18 });
        }

        #[test]
        fn sub_can_go_negative_for_signed() {
            let a = Point { x: 1, y: 1 };
            let b = Point { x: 3, y: 5 };
            assert_eq!(a - b, Point { x: -2, y: -4 });
        }

        #[test]
        fn add_then_sub_roundtrips() {
            let a = Point { x: 7, y: -3 };
            let b = Point { x: -4, y: 9 };
            assert_eq!((a + b) - b, a);
        }

        #[test]
        fn equality_and_ordering_derive() {
            let a = Point { x: 1, y: 2 };
            assert!(a == Point { x: 1, y: 2 });
            assert!(a != Point { x: 2, y: 1 });
            // lexicographic: x first, then y
            assert!(Point { x: 1, y: 9 } < Point { x: 2, y: 0 });
        }
    }
}
