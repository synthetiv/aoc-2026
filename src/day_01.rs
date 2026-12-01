use std::collections::HashMap;

pub fn parse_id_list(input: &str) -> Vec<u32> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().parse().unwrap())
        .collect()
}

pub fn least_to_most_common_values(ids: Vec<u32>) -> Vec<u32> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        let count = counts.entry(id).or_default();
        *count += 1;
    }
    let mut pairs = counts.iter().collect::<Vec<_>>();
    pairs.sort_by_key(|&(_, &count)| count);
    pairs.into_iter().map(|(&id, _)| id).collect()
}

pub fn solve() {
    let input = std::fs::read_to_string("input/day_01.txt").unwrap();
    let ids = parse_id_list(&input);
    let values = least_to_most_common_values(ids);

    let most_common = values.last_chunk::<3>().unwrap();
    let product: u32 = most_common.iter().product();
    println!("product of MOST common: {}", product);

    let least_common = values.first_chunk::<3>().unwrap();
    let product: u32 = least_common.iter().product();
    println!("product of LEAST common: {}", product);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_values() -> Vec<u32> {
        let input = "57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76";
        let ids = parse_id_list(input);
        least_to_most_common_values(ids)
    }

    #[test]
    fn example_01() {
        let values = example_values();
        let most_common = values.last_chunk::<3>().unwrap();
        assert_eq!(most_common, &[76, 43, 57]);
        let product: u32 = most_common.iter().product();
        assert_eq!(product, 186276);
    }

    #[test]
    fn example_02() {
        let values = example_values();
        let least_common = values.first_chunk::<3>().unwrap();
        assert_eq!(least_common, &[55, 45, 78]);
        let product: u32 = least_common.iter().product();
        assert_eq!(product, 193050);
    }
}
