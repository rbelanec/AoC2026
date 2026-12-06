use std::collections::BTreeSet;

fn press(value: u64, button: &str) -> u64 {
    let b = &button[1..button.len() - 1];
    if b == "oct" {
        format!("{value:o}").parse().unwrap()
    } else if b == "bksp" {
        value / 10
    } else if let Some(a) = b.strip_prefix('*') {
        value * a.parse::<u64>().unwrap()
    } else if let Some(a) = b.strip_prefix('/') {
        value / a.parse::<u64>().unwrap()
    } else if let Some((a, c)) = b.split_once("->") {
        value.to_string().replace(a, c).parse().unwrap()
    } else {
        format!("{value}{b}").parse().unwrap()
    }
}

fn main() {

    let buttons = include_str!("input.txt").split_whitespace().collect::<Vec<_>>();

    let mut numbers = BTreeSet::new();
    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            for k in 0..buttons.len() {
                numbers.insert(press(press(press(0, buttons[i]), buttons[j]), buttons[k]));
            }
        }
    }

    println!("Numbers: {}", numbers.len());
    println!("{:?}", numbers);
    println!("Sum: {}", numbers.iter().sum::<u64>());

}
