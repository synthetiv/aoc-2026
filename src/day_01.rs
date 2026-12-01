use std::collections::HashMap;

pub fn parse_id_list(input: &str) -> Vec<u32> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().parse().unwrap())
        .collect()
}

pub fn most_common_values(ids: Vec<u32>) -> Vec<u32> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        let count = counts.entry(id).or_default();
        *count += 1;
    }
    let mut pairs = counts.iter().collect::<Vec<_>>();
    pairs.sort_by_key(|&(_, &count)| -(count as i32));
    pairs.into_iter().map(|(&id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_01() {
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
        let most_common = most_common_values(ids);
        assert_eq!(most_common[0..3], [57, 43, 76]);
        let product: u32 = most_common[0..3].iter().product();
        assert_eq!(product, 186276);
    }
}
