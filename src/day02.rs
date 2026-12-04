// const fn means compile time cost when used to initialize a static
const fn make_distances() -> [[u8; 256]; 256] {
    let colors = [b'r', b'o', b'y', b'g', b'b', b'v'];
    let mut dists = [[0; 256]; 256];
    let mut from = 0;
    while from < colors.len() {
        let mut to = 0;
        while to < colors.len() {
            dists[colors[from] as usize][colors[to] as usize] = ((to + 5 - from) % 6 + 1) as u8;
            to += 1;
        }
        from += 1;
    }
    dists
}

// lookup using raw bytes, so I don't have to convert
static DISTANCES: [[u8; 256]; 256] = make_distances();

pub fn part1(input: &[String]) {
    let mut result = 0;
    let mut curr = b'r';

    for next in input[0].bytes() {
        result += DISTANCES[curr as usize][next as usize] as u16;
        curr = next;
    }

    println!("Part 1: {}", result);
}

pub fn part2(input: &[String]) {
    let result = input[0].len() * 6 - 5;
    println!("Part 2: {result}");
}
