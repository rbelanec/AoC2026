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

    // The display shows at most 4 digits: a press that would go above 9999 has no effect.
    let mut seen = vec![false; 10000];
    let mut stack = vec![0];
    seen[0] = true;
    while let Some(value) = stack.pop() {
        for button in &buttons {
            let next = press(value as u64, button) as usize;
            if next <= 9999 && !seen[next] {
                seen[next] = true;
                stack.push(next);
            }
        }
    }

    let numbers = (0..=9999).filter(|&n| seen[n]).collect::<Vec<_>>();

    println!("Numbers: {}", numbers.len());
    println!("Sum: {}", numbers.iter().sum::<usize>());

}
