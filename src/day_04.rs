#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

pub fn parse_barcode(input: &str) -> Vec<Option<Color>> {
    input
        .chars()
        .map(|c| match c {
            '?' => None,
            'r' => Some(Color::R),
            'o' => Some(Color::O),
            'y' => Some(Color::Y),
            'g' => Some(Color::G),
            'b' => Some(Color::B),
            'v' => Some(Color::V),
            c => panic!("unexpected character {c} in barcode string"),
        })
        .collect()
}

pub fn find_barcode_pattern_length(barcode: Vec<Option<Color>>) -> usize {
    let barcode_len = barcode.len();
    (1..=barcode_len)
        .find(|pattern_len| {
            barcode.iter().enumerate().all(|(i, &color)| {
                (1..=(barcode_len / pattern_len)).all(|rep| {
                    let offset_color = *barcode.get(i + pattern_len * rep).unwrap_or(&None);
                    match (color, offset_color) {
                        (_, None) | (None, _) => true,
                        (l, r) => l == r,
                    }
                })
            })
        })
        .unwrap_or(barcode_len)
}

pub fn solve() {
    let input = std::fs::read_to_string("input/day_04.txt").unwrap();
    let total_instructions = input
        .trim()
        .lines()
        .map(|l| find_barcode_pattern_length(parse_barcode(l)))
        .sum::<usize>();
    println!("total instructions needed for all (short) barcodes: {total_instructions}");

    let very_long_barcode = input.trim().lines().collect::<Vec<_>>().join("");
    let very_long_pattern_length = find_barcode_pattern_length(parse_barcode(&very_long_barcode));
    println!("{very_long_pattern_length} instructions needed for the big barcode");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        let bc = parse_barcode("o??v???y");
        assert_eq!(
            bc,
            [
                Some(Color::O),
                None,
                None,
                Some(Color::V),
                None,
                None,
                None,
                Some(Color::Y)
            ]
        );
    }

    #[test]
    fn example_01() {
        let bc = parse_barcode("rgbrgbrgbr");
        assert_eq!(find_barcode_pattern_length(bc), 3);
    }

    #[test]
    fn example_02() {
        let bc = parse_barcode("?rv");
        assert_eq!(find_barcode_pattern_length(bc), 2);
    }

    #[test]
    fn example_03() {
        let bc = parse_barcode("o??v???y");
        assert_eq!(find_barcode_pattern_length(bc), 5);
    }

    #[test]
    fn example_04() {
        let bc = parse_barcode("??bg?v??");
        assert_eq!(find_barcode_pattern_length(bc), 4);
    }

    #[test]
    fn example_05() {
        let bc = parse_barcode("??b?????");
        assert_eq!(find_barcode_pattern_length(bc), 1);
    }

    #[test]
    fn example_06() {
        let bc = parse_barcode("???");
        assert_eq!(find_barcode_pattern_length(bc), 1);
    }
}
