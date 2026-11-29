use std::fmt::Debug;
use std::ops::{Add, Sub};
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

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd)]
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

pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

#[derive(Debug, PartialEq)]
pub enum GridErrors {
    PositionOutOfBounds,
}

impl<T: Copy> Grid<T> {
    pub fn from_dense_vec(data: Vec<T>, width: usize) -> Self {
        let height = data.len() / width;
        assert_eq!(data.len(), width * height);
        Grid {
            width,
            height,
            data,
        }
    }

    pub fn at(&self, point: Point<isize>) -> Option<T> {
        if let Some(index) = self.index_from_point(&point) {
            self.data.get(index).copied()
        } else {
            None
        }
    }

    pub fn set(&mut self, point: Point<isize>, val: T) -> Result<(), GridErrors> {
        if let Some(index) = self.index_from_point(&point) {
            self.data[index] = val;
            Ok(())
        } else {
            Err(GridErrors::PositionOutOfBounds)
        }
    }

    pub fn neighbours_4(&self, p: Point<isize>) -> impl Iterator<Item = (Point<isize>, Option<T>)> {
        [Point::up(), Point::right(), Point::down(), Point::left()]
            .into_iter()
            .map(move |direction| (p + direction, self.at(p + direction)))
    }

    pub fn neighbours_8(&self, p: Point<isize>) -> impl Iterator<Item = (Point<isize>, Option<T>)> {
        [
            Point::up(),
            Point::up() + Point::right(),
            Point::right(),
            Point::down() + Point::right(),
            Point::down(),
            Point::down() + Point::left(),
            Point::left(),
            Point::up() + Point::left(),
        ]
        .into_iter()
        .map(move |direction| (p + direction, self.at(p + direction)))
    }

    fn index_from_point(&self, point: &Point<isize>) -> Option<usize> {
        if point.x < 0
            || point.y < 0
            || point.x >= self.width as isize
            || point.y >= self.height as isize
        {
            Option::None
        } else {
            Some(point.y as usize * self.width + point.x as usize)
        }
    }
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

    mod grid {
        use super::*;

        // 1 2 3
        // 4 5 6
        // 7 8 9
        fn grid_3x3() -> Grid<i32> {
            Grid::from_dense_vec((1..=9).collect(), 3)
        }

        fn p(x: isize, y: isize) -> Point<isize> {
            Point { x, y }
        }

        #[test]
        fn from_dense_vec_derives_height() {
            let g = Grid::from_dense_vec(vec![0; 12], 4);
            assert_eq!((g.width, g.height), (4, 3));
        }

        #[test]
        #[should_panic]
        fn from_dense_vec_panics_on_ragged_data() {
            Grid::from_dense_vec(vec![1, 2, 3, 4, 5], 2);
        }

        #[test]
        fn at_reads_row_major() {
            let g = grid_3x3();
            assert_eq!(g.at(p(0, 0)), Some(1));
            assert_eq!(g.at(p(2, 0)), Some(3));
            assert_eq!(g.at(p(0, 1)), Some(4));
            assert_eq!(g.at(p(2, 2)), Some(9));
        }

        #[test]
        fn at_is_none_out_of_bounds() {
            let g = grid_3x3();
            assert_eq!(g.at(p(-1, 0)), None);
            assert_eq!(g.at(p(0, -1)), None);
            assert_eq!(g.at(p(3, 0)), None);
            assert_eq!(g.at(p(0, 3)), None);
        }

        #[test]
        fn at_respects_width_on_non_square_grid() {
            // 2 wide, 3 tall: x = 2 must not wrap onto the next row
            let g = Grid::from_dense_vec(vec![1, 2, 3, 4, 5, 6], 2);
            assert_eq!(g.at(p(2, 0)), None);
            assert_eq!(g.at(p(1, 2)), Some(6));
            assert_eq!(g.at(p(0, 3)), None);
        }

        #[test]
        fn set_overwrites_the_value_at_a_point() {
            let mut g = grid_3x3();
            assert_eq!(g.set(p(1, 1), 50), Ok(()));
            assert_eq!(g.at(p(1, 1)), Some(50));
        }

        #[test]
        fn set_only_changes_the_targeted_cell() {
            let mut g = grid_3x3();
            g.set(p(2, 0), 0).ok();
            let all: Vec<_> = (0..3)
                .flat_map(|y| (0..3).map(move |x| (x, y)))
                .map(|(x, y)| g.at(p(x, y)))
                .collect();
            assert_eq!(all, [1, 2, 0, 4, 5, 6, 7, 8, 9].map(Some));
        }

        #[test]
        fn set_is_row_major_on_non_square_grid() {
            let mut g = Grid::from_dense_vec(vec![0; 6], 2);
            g.set(p(1, 2), 7).ok();
            assert_eq!(g.data, [0, 0, 0, 0, 0, 7]);
        }

        #[test]
        fn set_reaches_all_four_corners() {
            let mut g = grid_3x3();
            for corner in [p(0, 0), p(2, 0), p(0, 2), p(2, 2)] {
                assert_eq!(g.set(corner, -1), Ok(()));
                assert_eq!(g.at(corner), Some(-1));
            }
        }

        #[test]
        fn set_out_of_bounds_returns_error() {
            let mut g = grid_3x3();
            for outside in [p(-1, 0), p(0, -1), p(3, 0), p(0, 3)] {
                assert_eq!(g.set(outside, 99), Err(GridErrors::PositionOutOfBounds));
            }
        }

        #[test]
        fn set_out_of_bounds_leaves_grid_unchanged() {
            let mut g = grid_3x3();
            g.set(p(3, 0), 99).ok();
            g.set(p(-1, 0), 99).ok();
            assert_eq!(g.data, (1..=9).collect::<Vec<_>>());
        }

        #[test]
        fn set_does_not_wrap_onto_the_next_row() {
            // 2 wide: x = 2 would hit index 2 (row 1, x = 0) if width were ignored
            let mut g = Grid::from_dense_vec(vec![1, 2, 3, 4, 5, 6], 2);
            assert_eq!(g.set(p(2, 0), 99), Err(GridErrors::PositionOutOfBounds));
            assert_eq!(g.at(p(0, 1)), Some(3));
        }

        // Drops the positions so tests can focus on the cell values.
        fn values(
            neighbours: impl Iterator<Item = (Point<isize>, Option<i32>)>,
        ) -> Vec<Option<i32>> {
            neighbours.map(|(_, value)| value).collect()
        }

        #[test]
        fn neighbours_4_in_the_middle() {
            // order: up, right, down, left
            assert_eq!(
                values(grid_3x3().neighbours_4(p(1, 1))),
                [Some(2), Some(6), Some(8), Some(4)]
            );
        }

        #[test]
        fn neighbours_4_returns_neighbour_positions() {
            let positions: Vec<_> = grid_3x3()
                .neighbours_4(p(1, 1))
                .map(|(point, _)| point)
                .collect();
            assert_eq!(positions, [p(1, 0), p(2, 1), p(1, 2), p(0, 1)]);
        }

        #[test]
        fn neighbours_4_at_corner_has_none_off_grid() {
            assert_eq!(
                values(grid_3x3().neighbours_4(p(0, 0))),
                [None, Some(2), Some(4), None]
            );
            assert_eq!(
                values(grid_3x3().neighbours_4(p(2, 2))),
                [Some(6), None, None, Some(8)]
            );
        }

        #[test]
        fn neighbours_4_keeps_off_grid_positions() {
            // off-grid neighbours still yield their position, with a None value
            let first = grid_3x3().neighbours_4(p(0, 0)).next();
            assert_eq!(first, Some((p(0, -1), None)));
        }

        #[test]
        fn neighbours_4_from_outside_grid() {
            // point just outside still sees the adjacent in-grid cell
            assert_eq!(
                values(grid_3x3().neighbours_4(p(-1, 0))),
                [None, Some(1), None, None]
            );
        }

        #[test]
        fn neighbours_8_in_the_middle() {
            // order: up, up-right, right, down-right, down, down-left, left, up-left
            assert_eq!(
                values(grid_3x3().neighbours_8(p(1, 1))),
                [
                    Some(2),
                    Some(3),
                    Some(6),
                    Some(9),
                    Some(8),
                    Some(7),
                    Some(4),
                    Some(1)
                ]
            );
        }

        #[test]
        fn neighbours_8_returns_neighbour_positions() {
            let positions: Vec<_> = grid_3x3()
                .neighbours_8(p(1, 1))
                .map(|(point, _)| point)
                .collect();
            assert_eq!(
                positions,
                [
                    p(1, 0),
                    p(2, 0),
                    p(2, 1),
                    p(2, 2),
                    p(1, 2),
                    p(0, 2),
                    p(0, 1),
                    p(0, 0)
                ]
            );
        }

        #[test]
        fn neighbours_8_at_top_left_corner() {
            assert_eq!(
                values(grid_3x3().neighbours_8(p(0, 0))),
                [None, None, Some(2), Some(5), Some(4), None, None, None]
            );
        }

        #[test]
        fn neighbours_8_at_bottom_right_corner() {
            assert_eq!(
                values(grid_3x3().neighbours_8(p(2, 2))),
                [Some(6), None, None, None, None, None, Some(8), Some(5)]
            );
        }

        #[test]
        fn neighbours_on_single_cell_grid_are_all_none() {
            let g = Grid::from_dense_vec(vec![42], 1);
            assert_eq!(values(g.neighbours_4(p(0, 0))), [None; 4]);
            assert_eq!(values(g.neighbours_8(p(0, 0))), [None; 8]);
        }
    }
}
