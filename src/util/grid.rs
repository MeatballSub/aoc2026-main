use crate::util::point::Point;

pub struct Grid2D<T: Copy> {
    pub width: usize,
    pub height: usize,
    pub data: Vec<T>,
}

impl Grid2D<u8> {
    pub fn from_input(input: &[&str]) -> Self {
        let (width, height) = (input[0].len(), input.len());
        let mut data = Vec::with_capacity(width * height);
        for line in input {
            data.extend_from_slice(line.as_bytes());
        }
        Self {
            width,
            height,
            data,
        }
    }
}

impl<T: Copy> Grid2D<T> {
    pub fn get(&self, p: &Point) -> Option<T> {
        if p.x < 0 || p.y < 0 {
            return None;
        }
        let index = (self.width * (p.y as usize)) + p.x as usize;
        self.data.get(index).copied()
    }

    pub fn put(&mut self, p: &Point, c: T) {
        if p.x < 0 || p.y < 0 {
            return;
        }
        let index = (self.width * (p.y as usize)) + p.x as usize;
        if index < self.data.len() {
            self.data[index] = c
        }
    }

    pub fn len(&self) -> usize {
        self.height * self.width
    }
}
