mod day_01;
use day_01::*;

fn main() {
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
