mod day_01;
use day_01::*;

fn main() {
    let input = std::fs::read_to_string("input/day_01.txt").unwrap();
    let ids = parse_id_list(&input);
    let most_common = most_common_values(ids);
    let product: u32 = most_common[0..3].iter().product();
    println!("product: {}", product);
}
