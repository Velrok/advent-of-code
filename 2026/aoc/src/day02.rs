// The waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
// We have a fixed track of
// r -> o -> y -> g -> b -> v -> loop
// 0 -> 1 -> 2 -> 3 -> 4 -> 5 -> loop
//
// idea modulo math
// p_c .. current position
// p_t .. target position
// given:
// p_c = g = 3
// p_t = g = 3
// p_t - p_c = 0 -> special case (can't stand still) -> 6 steps

type Pos = i8;

fn steps(start: Pos, dest: Pos) -> i8 {
    let diff = dest - start;
    if diff <= 0 { 6 + diff } else { diff }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_simply_move_forward_without_wrap_around() {
        assert_eq!(steps(3, 4), 1);
    }

    #[test]
    fn steps_wrap_round_backwards() {
        assert_eq!(steps(3, 2), 5);
    }

    #[test]
    fn steps_wrap_around_full_circle() {
        assert_eq!(steps(3, 3), 6);
    }
}
