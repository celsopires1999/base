use num::Num;

#[derive(Debug)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point<T> {
    pub fn coordinates(&self) -> (&T, &T) {
        (&self.x, &self.y)
    }
}

#[derive(Debug)]
pub struct EnhancedPoint<T, U> {
    pub x: T,
    pub y: U,
}

#[derive(Debug)]
pub struct SmarterPoint<T: Num, U: Num> {
    pub x: T,
    pub y: U,
}
