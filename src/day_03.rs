pub fn parse_tree_rows(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().chars().map(|c| c == '#').collect())
        .collect()
}

pub fn count_squares(rows: &[Vec<bool>]) -> usize {
    let height = rows.len();
    let ys = 0..(height - 1);
    ys.map(|y| {
        let width = rows[y].len();
        let xs = 0..(width - 1);
        xs.filter_map(|x| {
            if !rows[y][x] {
                return None;
            }
            let ws = 1..((width - x).min(height - y));
            let count = ws
                .filter(|w| rows[y + w][x] && rows[y][x + w] && rows[y + w][x + w])
                .count();
            Some(count)
        })
        .sum::<usize>()
    })
    .sum()
}

pub fn count_rotated_squares(rows: &[Vec<bool>]) -> usize {
    let height = rows.len();
    let ys = 0..(height - 1);
    ys.map(|y| {
        let width = rows[y].len();
        let xs = 0..(width - 1);
        xs.filter_map(|x| {
            if !rows[y][x] {
                return None;
            }
            let ws = 1..((width - x).min(height - y));
            let counts = ws.map(|w| {
                let rs = 0..((x + 1).min(height - y - w));
                rs.filter(|r| {
                    rows[y + w][x - r] && rows[y + r][x + w] && rows[y + w + r][x + w - r]
                })
                .count()
            });
            Some(counts.sum::<usize>())
        })
        .sum::<usize>()
    })
    .sum()
}

pub fn solve() {
    let input = std::fs::read_to_string("input/day_03.txt").unwrap();
    let rows = parse_tree_rows(&input);

    let squares = count_squares(&rows);
    println!("{squares} squares found");

    let rotated_squares = count_rotated_squares(&rows);
    println!("{rotated_squares} squares found including rotations");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_square_count(input: &str, count: usize) {
        let rows = parse_tree_rows(input);
        assert_eq!(count_squares(&rows), count);
    }

    fn check_rotated_square_count(input: &str, count: usize) {
        let rows = parse_tree_rows(input);
        assert_eq!(count_rotated_squares(&rows), count);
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

    #[test]
    fn one_rotated_square_01() {
        check_rotated_square_count(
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
    fn one_rotated_square_02() {
        check_rotated_square_count(
            // x1 = 1, y1 = 0, x2 = 4, y2 = 3, rotation = 1
            // points are (x1, y1), (x2, y1 + rotation), (x2 - rotation, y2 + rotation), (x1 - rotation, y2)
            "
            .#..x
            ....#
            .....
            #x..x
            ...#.
            ",
            1,
        );
    }

    #[test]
    fn one_rotated_square_03() {
        check_rotated_square_count(
            "
            ..#.x
            .....
            #.x.#
            .....
            ..#..
            ",
            1,
        );
    }

    #[test]
    fn one_rotated_square_04() {
        check_rotated_square_count(
            "
            ....#.x
            .......
            #...x.x
            .......
            ......#
            .......
            ..#....
            ",
            1,
        );
    }

    #[test]
    fn six_rotated_squares_01() {
        check_rotated_square_count(
            "
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
            ",
            6,
        );
    }

    #[test]
    fn six_rotated_squares_02() {
        check_rotated_square_count(
            "
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
            ",
            6,
        );
    }

    #[test]
    fn five_rotated_squares() {
        check_rotated_square_count(
            "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            ",
            5,
        );
    }

    #[test]
    fn lots_of_rotated_squares() {
        check_rotated_square_count(
            "
            #######
            #######
            #######
            #######
            #######
            #######
            #######
            ",
            196,
        );
    }
}
