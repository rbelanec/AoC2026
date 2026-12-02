fn main() {

    let waypoints = "roygbv";

    let order = "rvbgyo";

    let mut program: Vec<char> = include_str!("input.txt").lines().next().unwrap().chars().collect();
    program.sort_by_key(|c| order.find(*c).unwrap());

    let mut pos = 0;
    let mut moved = 0;

    for &c in &program {
        let offset = waypoints
            .chars()
            .cycle()
            .skip(pos + 1)
            .take(waypoints.len())
            .position(|w| w == c)
            .unwrap();
        pos = (pos + 1 + offset) % waypoints.len();
        moved += 1 + offset;
    }

    println!("Moved {} steps", moved);

}