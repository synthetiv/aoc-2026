pub fn parse_tree_rows(input: &str) -> Vec<Vec<usize>> {
    input
        .trim()
        .lines()
        .enumerate()
        .map(|(y, l)| {
            l.trim()
                .chars()
                .enumerate()
                .filter_map(|(x, c)| match c {
                    '#' => Some(x),
                    '.' => None,
                    c => panic!("unrecognized character in input: {c}"),
                })
                .collect()
        })
        .collect()
}

pub fn count_squares(rows: Vec<Vec<usize>>) -> usize {
    rows.iter()
        .enumerate()
        .take(rows.len().saturating_sub(1))
        .map(|(y1, row)| {
            row.iter()
                .enumerate()
                .take(row.len().saturating_sub(1))
                .map(|(i, x1)| {
                    row[(i + 1)..]
                        .iter()
                        .filter(|&x2| {
                            let y2 = y1 + (x2 - x1);
                            y2 < rows.len() && rows[y2].contains(x1) && rows[y2].contains(x2)
                        })
                        .count()
                })
                .sum::<usize>()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_square_count(input: &str, count: usize) {
        let rows = parse_tree_rows(input);
        assert_eq!(count_squares(rows), count);
    }

    #[test]
    fn one_square_01() {
        check_square_count(
            "
            #...#
            .....
            .....
            .....
            #...#
            ",
            1,
        );
    }

    #[test]
    fn one_square_02() {
        check_square_count(
            "
            .#..#
            .....
            .....
            .#..#
            .....
            ",
            1,
        );
    }

    #[test]
    fn one_square_03() {
        check_square_count(
            "
            .....
            .....
            .##..
            .##..
            .....
            ",
            1,
        );
    }

    #[test]
    fn one_square_04() {
        check_square_count(
            "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ",
            1,
        );
    }

    #[test]
    fn two_squares_01() {
        check_square_count(
            "
            #..#
            .##.
            .##.
            #..#
            ",
            2,
        );
    }

    #[test]
    fn two_squares_02() {
        check_square_count(
            "
            #...#
            .....
            ..#.#
            .....
            #.#.#
            ",
            2,
        );
    }

    #[test]
    fn two_squares_03() {
        check_square_count(
            "
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
            ",
            2,
        );
    }

    #[test]
    fn two_squares_04() {
        check_square_count(
            "
            .##..
            .##.#
            .....
            #.##.
            ..##.
            ",
            2,
        );
    }

    #[test]
    fn five_squares() {
        check_square_count(
            "
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
            ",
            5,
        );
    }

    #[test]
    fn thirty_squares() {
        check_square_count(
            "
            #####
            #####
            #####
            #####
            #####
            ",
            30,
        );
    }
}
