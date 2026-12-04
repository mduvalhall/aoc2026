use crate::{
    AocResult,
    grid::{Grid, Point},
};

fn parse_input(input: &str) -> Result<Grid<char>, String> {
    let lines: Vec<&str> = input.lines().collect();
    let width = match lines.first() {
        Some(s) => s.len(),
        None => return Err("There should be at least one row".into()),
    };
    let height = if lines.is_empty() {
        return Err("There should be at least one row".into());
    } else {
        lines.len()
    };
    let mut grid = Grid::new(width, height);
    for (y, line) in lines.iter().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                grid.insert(Point::new(x, y), '#');
            } else {
                grid.insert(Point::new(x, y), '.');
            }
        }
    }
    Ok(grid)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Square {
    a: Point,
    b: Point,
    c: Point,
    d: Point,
}

impl Square {
    fn new(a: Point, b: Point, c: Point, d: Point) -> Self {
        Self { a, b, c, d }
    }

    fn rotate(&mut self) {
        self.a.x += 1;
        self.b.y += 1;
        self.c.y -= 1;
        self.d.x -= 1;
    }

    fn shift_left(&mut self) {
        self.a.x += 1;
        self.b.x += 1;
        self.c.x += 1;
        self.d.x += 1;
    }

    fn shift_down(&mut self) {
        self.a.y += 1;
        self.b.y += 1;
        self.c.y += 1;
        self.d.y += 1;
    }
}

impl Grid<char> {
    fn square_out_of_bounds(&self, square: Square) -> bool {
        self.is_out_of_bounds(square.a)
            || self.is_out_of_bounds(square.b)
            || self.is_out_of_bounds(square.c)
            || self.is_out_of_bounds(square.d)
    }

    fn square_is_trees(&self, square: Square) -> bool {
        matches!(
            (
                self.get(square.a),
                self.get(square.b),
                self.get(square.c),
                self.get(square.d),
            ),
            (
                Some(Some('#')),
                Some(Some('#')),
                Some(Some('#')),
                Some(Some('#'))
            )
        )
    }
}

pub fn part1(input: &str) -> AocResult {
    let grid = parse_input(input)?;
    let mut count = 0;
    let mut square_width = 2;
    loop {
        let mut square = Square::new(
            Point::new(0, 0),
            Point::new(square_width - 1, 0),
            Point::new(0, square_width - 1),
            Point::new(square_width - 1, square_width - 1),
        );
        if grid.square_out_of_bounds(square) {
            break;
        }
        for y in 0..(grid.height - (square_width - 1)) {
            for x in 0..(grid.width - (square_width - 1)) {
                square = Square::new(
                    Point::new(x, y),
                    Point::new(x + square_width - 1, y),
                    Point::new(x, y + square_width - 1),
                    Point::new(x + square_width - 1, y + square_width - 1),
                );
                if grid.square_is_trees(square) {
                    count += 1;
                }
            }
        }
        square_width += 1;
    }
    Ok(count.to_string())
}

pub fn part2(input: &str) -> AocResult {
    let grid = parse_input(input)?;
    let mut count = 0;
    let mut square_width = 2;
    loop {
        let square = Square::new(
            Point::new(0, 0),
            Point::new(square_width - 1, 0),
            Point::new(0, square_width - 1),
            Point::new(square_width - 1, square_width - 1),
        );
        if grid.square_out_of_bounds(square) {
            break;
        }
        let mut rotated_square = square;
        let mut square_y = square;
        let mut square_x = square;
        for _ in 0..(square_width - 1) {
            for _ in 0..(grid.height - (square_width - 1)) {
                for _ in 0..(grid.width - (square_width - 1)) {
                    if grid.square_is_trees(square_x) {
                        count += 1;
                    }
                    square_x.shift_left();
                }
                square_y.shift_down();
                square_x = square_y;
            }
            rotated_square.rotate();
            square_y = rotated_square;
            square_x = rotated_square;
        }
        square_width += 1;
    }
    Ok(count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let inputs = [
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];

        for (i, (input, count)) in inputs.iter().enumerate() {
            assert_eq!(part1(input).unwrap(), count.to_string(), "test case: {i}")
        }
    }

    #[test]
    fn test_part2() {
        let inputs = [
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ];

        for (i, (input, count)) in inputs.iter().enumerate() {
            assert_eq!(part2(input).unwrap(), count.to_string(), "test case: {i}")
        }
    }
}
