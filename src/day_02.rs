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

pub fn count_color_steps(indices: &[i32]) -> i32 {
    let mut steps = vec![0];
    steps.append(&mut Vec::from(indices));
    steps
        .windows(2)
        .map(|pair| (pair[1] - pair[0] - 1).rem_euclid(N_COLORS) + 1)
        .sum()
}

pub fn rearrange_color_steps(indices: &[i32]) -> Vec<i32> {
    let mut indices = Vec::from(indices);
    indices.sort_by_key(|&i| if i > 0 { -i } else { -N_COLORS });
    indices
}

pub fn solve() {
    let input = std::fs::read_to_string("input/day_02.txt").unwrap();

    let indices = color_program_as_indices(&input);
    let count = count_color_steps(&indices);
    println!("robot travels {count} steps with program as is");

    let new_indices = rearrange_color_steps(&indices);
    let new_count = count_color_steps(&new_indices);
    println!("rearranged program takes it {new_count} steps");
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
        assert_eq!(count_color_steps(&color_program_as_indices("roygbv")), 11);
    }

    #[test]
    fn example_02() {
        assert_eq!(count_color_steps(&color_program_as_indices("vbgyor")), 30);
    }

    #[test]
    fn example_03() {
        assert_eq!(count_color_steps(&color_program_as_indices("vvvvvv")), 35);
    }

    #[test]
    fn example_04() {
        let indices = color_program_as_indices("rybryb");
        assert_eq!(rearrange_color_steps(&indices), [0, 0, 4, 4, 2, 2]);
    }

    #[test]
    fn example_05() {
        let indices = color_program_as_indices("vrvbvg");
        let steps = rearrange_color_steps(&indices);
        assert_eq!(steps, [0, 5, 5, 5, 4, 3]);
        assert_eq!(count_color_steps(&steps), 33);
    }

    #[test]
    fn groovy_yoyo_lol() {
        let indices = color_program_as_indices("groovyyoyo");
        let steps = rearrange_color_steps(&indices);
        assert_eq!(count_color_steps(&steps), 55);
    }

    #[test]
    fn example_07() {
        let indices = color_program_as_indices("roygbvroygbvroygbv");
        let steps = rearrange_color_steps(&indices);
        assert_eq!(count_color_steps(&steps), 103);
    }
}
