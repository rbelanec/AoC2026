fn main() {

    let input = include_str!("input.txt");

    let count_map = input.lines().fold(std::collections::HashMap::new(), |mut acc, line| {
        let id: i32 = line.parse().unwrap();
        *acc.entry(id).or_insert(0) += 1;
        acc
    });

    let mut by_count = count_map.iter().map(|(id, count)| (count, id)).collect::<Vec<_>>();
    by_count.sort_unstable_by(|a, b| b.cmp(a));
    let three_most_common = by_count.into_iter().take(3).collect::<Vec<_>>();

    let multiplication: i32 = three_most_common.iter().map(|(_, id)| **id).product();

    println!("Multiplication: {}", multiplication);

}