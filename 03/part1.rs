fn main() {

    let map = include_str!("input.txt").lines().collect::<Vec<_>>();

    let height = map.len();
    let width = map.iter().map(|l| l.len()).max().unwrap_or(0);
    let is_point = |x: usize, y: usize| y < height && map[y].as_bytes().get(x) == Some(&b'#');

    let mut rows = vec![Vec::new(); height];
    let mut cols = vec![Vec::new(); width];
    for (y, line) in map.iter().enumerate() {
        for (x, c) in line.bytes().enumerate() {
            if c == b'#' {
                rows[y].push(x);
                cols[x].push(y);
            }
        }
    }

    let mut squares = 0;
    for (y, xs) in rows.iter().enumerate() {
        for &x in xs {
            if cols[x].len() <= xs.len() {
                for &y2 in cols[x].iter().filter(|&&y2| y2 > y) {
                    let s = y2 - y;
                    if is_point(x + s, y) && is_point(x + s, y2) {
                        squares += 1;
                    }
                }
            } else {
                for &x2 in xs.iter().filter(|&&x2| x2 > x) {
                    let s = x2 - x;
                    if is_point(x, y + s) && is_point(x2, y + s) {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("Squares: {}", squares);

}
