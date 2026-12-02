const N_COLORS: i32 = 6;

pub fn color_index(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color"),
    }
}

pub fn color_program_as_indices(input: &str) -> Vec<i32> {
    input.trim().chars().map(color_index).collect()
}

pub fn count_color_steps(input: &str) -> i32 {
    let mut steps = vec![0];
    steps.append(&mut color_program_as_indices(input));
    steps
        .windows(2)
        .map(|pair| (pair[1] - pair[0] - 1).rem_euclid(N_COLORS) + 1)
        .sum()
}

pub fn solve() {
    let input = std::fs::read_to_string("input/day_02.txt").unwrap();
    let count = count_color_steps(&input);
    println!("robot travels {count} steps");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_as_indices() {
        assert_eq!(
            color_program_as_indices("roygbvvbgyor"),
            [0, 1, 2, 3, 4, 5, 5, 4, 3, 2, 1, 0]
        );
    }

    #[test]
    fn example_01() {
        assert_eq!(count_color_steps("roygbv"), 11);
    }

    #[test]
    fn example_02() {
        assert_eq!(count_color_steps("vbgyor"), 30);
    }

    #[test]
    fn example_03() {
        assert_eq!(count_color_steps("vvvvvv"), 35);
    }
}
