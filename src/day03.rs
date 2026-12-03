use std::{collections::HashSet, io::IntoInnerError};

use crate::{
    AocResult,
    grid::{Grid, Point},
};

fn parse_input(input: &str) -> Result<Grid<char>, String> {
    let lines: Vec<&str> = input.lines().collect();
    let width = match lines.get(0) {
        Some(s) => s.len(),
        None => return Err("There should be at least one row".into()),
    };
    let height = if lines.len() == 0 {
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

    fn print_square(&self, s: Square) {
        for y in 0..self.height {
            for x in 0..self.width {
                if s.a.x == x && s.a.y == y {
                    print!("a");
                } else if s.b.x == x && s.b.y == y {
                    print!("b");
                } else if s.c.x == x && s.c.y == y {
                    print!("c");
                } else if s.d.x == x && s.d.y == y {
                    print!("d");
                } else {
                    match self.get(Point::new(x, y)) {
                        Some(Some(c)) => print!("{c}"),
                        _ => (),
                    };
                }
                print!(" ");
            }
            println!();
        }
    }
}

pub fn part1(input: &str) -> AocResult {
    let grid = parse_input(input)?;
    let mut count = 0;
    let mut width = 2;
    loop {
        let mut square = Square {
            a: Point::new(0, 0),
            b: Point::new(width - 1, 0),
            c: Point::new(0, width - 1),
            d: Point::new(width - 1, width - 1),
        };

        if grid.square_out_of_bounds(square) {
            break;
        }

        for y in 0..(grid.height - (width - 1)) {
            for x in 0..(grid.width - (width - 1)) {
                square = Square {
                    a: Point::new(x, y),
                    b: Point::new(x + width - 1, y),
                    c: Point::new(x, y + width - 1),
                    d: Point::new(x + width - 1, y + width - 1),
                };
                if grid.square_is_trees(square) {
                    count += 1;
                }
            }
        }

        width += 1;
    }

    Ok(count.to_string())
}

pub fn part2(input: &str) -> AocResult {
    let grid = parse_input(input)?;
    let mut count = 0;
    let mut width = 2;
    loop {
        let square = Square {
            a: Point::new(0, 0),
            b: Point::new(width - 1, 0),
            c: Point::new(0, width - 1),
            d: Point::new(width - 1, width - 1),
        };
        let mut rotated = square;
        let mut row = square;
        let mut column = square;

        if grid.square_out_of_bounds(square) {
            break;
        }

        for _ in 0..(width - 1) {
            for _ in 0..(grid.height - (width - 1)) {
                for _ in 0..(grid.width - (width - 1)) {
                    if grid.square_is_trees(column) {
                        count += 1;
                    }
                    column.shift_left();
                }
                row.shift_down();
                column = row;
            }
            rotated.rotate();
            row = rotated;
            column = rotated;
        }

        width += 1;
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
            assert_eq!(part1(input).unwrap(), count.to_string(), "{i}")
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
        ];

        for (i, (input, count)) in inputs.iter().enumerate() {
            assert_eq!(part2(input).unwrap(), count.to_string(), "{i}")
        }
        assert!(false)
    }

    #[test]
    fn test() {
        let grid =
            parse_input("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#").unwrap();
        let mut square = Square {
            a: Point::new(0, 0),
            b: Point::new(4, 0),
            c: Point::new(0, 4),
            d: Point::new(4, 4),
        };
        grid.print_square(square);
        println!();
        square.rotate();
        grid.print_square(square);
        println!();
        square.rotate();
        grid.print_square(square);
        println!();
        square.rotate();
        grid.print_square(square);
        println!();
        square.shift_left();
        grid.print_square(square);
        println!();
        square.shift_down();
        grid.print_square(square);
        println!();
        assert!(false);
    }
}
