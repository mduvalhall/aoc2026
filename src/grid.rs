use std::fmt;

/// A grid that contains instances of `Option<T>`.
///
/// `None` means the cell is empty, `Some(..)` means the cell has a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    cells: Vec<Option<T>>,
}

impl<T> Grid<T> {
    /// Constructs a new grid with `width` and `height` and fills with `None`.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: Vec::from_fn(width * height, |_| None),
        }
    }

    /// Checks if point is out of bounds.
    pub fn is_out_of_bounds(&self, Point { x, y }: Point) -> bool {
        (x >= self.width) || (y >= self.height)
    }

    /// Returns `Some(pos)` if point is in bounds, where pos is the index of
    /// the requested point within the underlying `cells` vector.
    fn cell_position(&self, point: Point) -> Option<usize> {
        if self.is_out_of_bounds(point) {
            return None;
        }
        let offset = point.y * self.width;
        Some(point.x + offset)
    }

    /// Returns `None` if the point is out of bounds, returns `Some(v)` if
    /// the point is in bounds, where v is `None` if no value is in the cell.
    pub fn get(&self, point: Point) -> Option<Option<&T>> {
        let index = self.cell_position(point)?;
        Some(self.cells[index].as_ref())
    }

    /// Inserts a value at a point. Returns `true` if point is in bounds
    /// and insertion was complete, returns `false` if point is out of bounds.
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

impl<T: fmt::Display + fmt::Debug> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                let show = match self.get(Point::new(x, y)).unwrap() {
                    Some(v) => format!("{v}"),
                    None => ".".to_string(),
                };
                write!(f, "{show}\t",)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// Simple point struct to hold `x` and `y` coords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl Point {
    /// Constructs a new point with `x` and `y`.
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}
