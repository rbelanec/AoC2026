fn main() {

    let map = include_str!("input.txt").lines().collect::<Vec<_>>();

    let is_point = |x: isize, y: isize| {
        x >= 0 && y >= 0
            && map.get(y as usize).and_then(|l| l.as_bytes().get(x as usize)) == Some(&b'#')
    };

    let points: Vec<(isize, isize)> = map
        .iter()
        .enumerate()
        .flat_map(|(y, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, c)| c == b'#')
                .map(move |(x, _)| (x as isize, y as isize))
        })
        .collect();

    let mut squares = 0;
    for (i, &(x1, y1)) in points.iter().enumerate() {
        for &(x2, y2) in &points[i + 1..] {
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dx > 0 && is_point(x1 - dy, y1 + dx) && is_point(x2 - dy, y2 + dx) {
                squares += 1;
            }
        }
    }

    println!("Squares: {}", squares);

}
