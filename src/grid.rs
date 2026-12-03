#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    cells: Vec<Option<T>>,
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: Vec::from_fn(width * height, |_| None),
        }
    }

    pub fn is_out_of_bounds(&self, Point { x, y }: Point) -> bool {
        (x >= self.width) || (y >= self.height)
    }

    fn cell_position(&self, point: Point) -> Option<usize> {
        if self.is_out_of_bounds(point) {
            return None;
        }
        let offset = point.y * self.width;
        Some(point.x + offset)
    }

    pub fn get(&self, point: Point) -> Option<Option<&T>> {
        let index = self.cell_position(point)?;
        Some(self.cells[index].as_ref())
    }

    pub fn insert(&mut self, point: Point, value: T) -> bool {
        match self.cell_position(point) {
            Some(index) => {
                self.cells[index] = Some(value);
                true
            }
            None => false,
        }
    }
}

impl<T: std::fmt::Display + std::fmt::Debug> std::fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                write!(
                    f,
                    "{:?}\t",
                    self.cells[self.cell_position(Point { x, y }).unwrap()]
                )?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl Point {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}
