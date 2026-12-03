use aoc::utils::point::Point;
use itertools::Itertools;
use std::{collections::HashSet, fs};

const TREE: char = '#';

type Pos = Point<usize>;
type Trees = HashSet<Pos>;

pub fn part1(input_file: &str) -> i64 {
    dbg!(input_file);
    // we build a set of all known tree locations
    let grid = parse(&fs::read_to_string(input_file).expect(""));
    // width and height is given by the most outer trees in either direction
    let (_width, height): (usize, usize) = grid
        .iter()
        .fold((0, 0), |agg, pos| (agg.0.max(pos.x), (agg.1.max(pos.y))));

    let mut rect_count = 0;

    // for each row we will find all trees, their combinations
    // define the possible top left and right corners or potential rects
    // we can skip the last row, because it can't be a top row for a rect
    for y in 0..height {
        // dbg!(&y);
        let row_trees = row(&grid, y);
        // dbg!(&row_trees);
        for (tl, tr) in top_corners(row_trees) {
            // we have the potention top corners, now we need all potential RHS corners,
            // given by all trees on this edge
            // > y means we only look for trees in this col futher down, which implies
            // a bottom right corner
            let col_trees = col(&grid, tr);
            let relevant_col_trees: Vec<_> = col_trees.iter().filter(|pos| pos.y > y).collect();
            for bottom_right_tree in relevant_col_trees {
                // dbg!(&bottom_right_tree);
                let bl_pos = Pos {
                    x: tl,
                    y: bottom_right_tree.y,
                };
                if grid.contains(&bl_pos) && bl_pos.y - y == tr - tl {
                    rect_count += 1;
                }
            }
        }
    }
    rect_count
}

fn top_corners(row_trees: Vec<Point<usize>>) -> Vec<(usize, usize)> {
    row_trees
        .iter()
        .map(|pos| pos.x)
        .sorted()
        .permutations(2)
        .filter_map(|perm| {
            if perm[0] < perm[1] {
                Some((perm[0], perm[1]))
            } else {
                None
            }
        })
        .collect()
}

fn row(grid: &Trees, y: usize) -> Vec<Pos> {
    grid.iter().filter(|pos| pos.y == y).copied().collect()
}

fn col(grid: &Trees, x: usize) -> Vec<Pos> {
    grid.iter().filter(|pos| pos.x == x).copied().collect()
}

fn parse(input: &str) -> Trees {
    let mut positions: HashSet<Pos> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == TREE {
                positions.insert(Pos { x, y });
            }
        }
    }
    positions
}

pub fn part2(input_file: &str) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FILE_ID: AtomicUsize = AtomicUsize::new(0);

    /// part1 takes a file path, so write the map to a unique temp file first.
    fn count_squares(map: &str) -> i64 {
        let id = FILE_ID.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("aoc_day03_{}_{id}.txt", std::process::id()));
        fs::write(&path, map).unwrap();
        let result = part1(path.to_str().unwrap());
        fs::remove_file(&path).unwrap();
        result
    }

    #[test]
    fn parse_collects_tree_positions() {
        let trees = parse("#.\n.#\n");
        assert_eq!(
            trees,
            HashSet::from([Pos { x: 0, y: 0 }, Pos { x: 1, y: 1 }])
        );
    }

    #[test]
    fn one_square_large_corners_only() {
        assert_eq!(count_squares("#...#\n.....\n.....\n.....\n#...#\n"), 1);
    }

    #[test]
    fn one_square_tilted_corners() {
        assert_eq!(count_squares(".#..#\n.....\n.....\n.#..#\n.....\n"), 1);
    }

    #[test]
    fn one_square_small_2x2_block() {
        assert_eq!(count_squares(".....\n.....\n.##..\n.##..\n.....\n"), 1);
    }

    #[test]
    fn one_square_in_dense_map() {
        assert_eq!(count_squares("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 1);
    }

    #[test]
    fn two_squares_4x4() {
        assert_eq!(count_squares("#..#\n.##.\n.##.\n#..#\n"), 2);
    }

    #[test]
    fn two_squares_5x5() {
        assert_eq!(count_squares("#...#\n.....\n..#.#\n.....\n#.#.#\n"), 2);
    }

    #[test]
    fn two_squares_7x7() {
        let map = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n";
        assert_eq!(count_squares(map), 2);
    }

    #[test]
    fn two_squares_5x5_irregular() {
        assert_eq!(count_squares(".##..\n.##.#\n.....\n#.##.\n..##.\n"), 2);
    }

    #[test]
    fn five_squares_four_small_one_large() {
        assert_eq!(count_squares("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n"), 5);
    }

    #[test]
    fn thirty_squares_full_grid() {
        assert_eq!(count_squares("#####\n#####\n#####\n#####\n#####\n"), 30);
    }

    #[test]
    fn no_squares_when_a_corner_is_missing() {
        assert_eq!(count_squares("#...#\n.....\n.....\n.....\n#....\n"), 0);
    }
}
