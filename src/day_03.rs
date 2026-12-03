pub fn parse_tree_rows(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().chars().map(|c| c == '#').collect())
        .collect()
}

pub fn count_squares(rows: Vec<Vec<bool>>) -> usize {
    let height = rows.len();
    let ys = 0..(height - 1);
    ys.map(|y| {
        let width = rows[y].len();
        let xs = 0..(width - 1);
        xs.map(|x| {
            let ws = 1..((width - x).min(height - y));
            ws.filter(|w| rows[y][x] && rows[y + w][x] && rows[y][x + w] && rows[y + w][x + w])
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
