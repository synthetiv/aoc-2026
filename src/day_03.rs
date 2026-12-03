pub fn parse_tree_rows(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().chars().map(|c| c == '#').collect())
        .collect()
}

pub fn count_squares(rows: Vec<Vec<bool>>) -> usize {
    rows[0..(rows.len() - 1)]
        .iter()
        .enumerate()
        .map(|(y1, row)| {
            row[0..(row.len() - 1)]
                .iter()
                .enumerate()
                .filter(|&(_, &tree)| tree)
                .map(|(x1, _)| {
                    ((x1 + 1)..row.len())
                        .filter(|&x2| {
                            let y2 = y1 + (x2 - x1);
                            y2 < rows.len() && row[x2] && rows[y2][x1] && rows[y2][x2]
                        })
                        .count()
                })
                .sum::<usize>()
        })
        .sum()
}

pub fn solve() {
    let input = std::fs::read_to_string("input/day_03.txt").unwrap();
    let rows = parse_tree_rows(&input);
    let squares = count_squares(rows);
    println!("{squares} squares found");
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
