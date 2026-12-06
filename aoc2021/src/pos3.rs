#[derive(Clone, Copy)]
pub enum Axis {
    X,
    Y,
    Z,
}
pub type Pos = (i32, i32, i32);
pub trait Coord {
    fn x(&self) -> i32;
    fn y(&self) -> i32;
    fn z(&self) -> i32;
    fn rotations(&self) -> PosIter;
    fn dist(&self, other: &Self) -> (u32, u32, u32) {
        (self.x().abs_diff(other.x()), self.y().abs_diff(other.y()), self.z().abs_diff(other.z()))
    }
    fn sub(&self, other: &Self) -> Pos {
        (self.x() - other.x(), self.y() - other.y(), self.z() - other.z())
    }
    fn dist_manhattan(&self, other: &Self) -> u32 {
        let (dx, dy, dz) = self.dist(other);
        dx + dy + dz
    }
}
impl Coord for Pos {
    fn x(&self) -> i32 {
        self.0
    }
    fn y(&self) -> i32 {
        self.1
    }
    fn z(&self) -> i32 {
        self.2
    }
    fn rotations(&self) -> PosIter {
        PosIter { pos: *self, n: 0 }
    }
}
pub struct PosIter {
    pos: Pos,
    n: usize,
}
impl Iterator for PosIter {
    type Item = Pos;
    fn next(&mut self) -> Option<Self::Item> {
        let (x, y, z) = self.pos;
        let n = self.n;
        self.n = n + 1;
        match n {
            0 => Some((x, y, z)),
            1 => Some((x, -z, y)),
            2 => Some((x, -y, -z)),
            3 => Some((x, z, -y)),
            4 => Some((-x, -y, z)),
            5 => Some((-x, z, y)),
            6 => Some((-x, y, -z)),
            7 => Some((-x, -z, -y)),
            8 => Some((y, x, -z)),
            9 => Some((y, z, x)),
            10 => Some((y, -x, z)),
            11 => Some((y, -z, -x)),
            12 => Some((-y, -x, -z)),
            13 => Some((-y, z, -x)),
            14 => Some((-y, x, z)),
            15 => Some((-y, -z, x)),
            16 => Some((z, x, y)),
            17 => Some((z, y, -x)),
            18 => Some((z, -x, -y)),
            19 => Some((z, -y, x)),
            20 => Some((-z, -x, y)),
            21 => Some((-z, y, x)),
            22 => Some((-z, x, -y)),
            23 => Some((-z, -y, -x)),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}
impl Dir {}
impl Into<char> for Dir {
    fn into(self) -> char {
        match self {
            Self::Up => '^',
            Self::Down => 'v',
            Self::Left => '<',
            Self::Right => '>',
        }
    }
}
