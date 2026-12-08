#![allow(dead_code)]
pub type IPos = (i32, i32);
#[allow(non_camel_case_types)]
pub trait iCoord {
    fn x(&self) -> i32;
    fn y(&self) -> i32;

    fn up(&self) -> Option<IPos> {
        if self.y() == 0 { None } else { Some((self.x(), self.y() - 1)) }
    }
    fn down(&self, max: i32) -> Option<IPos> {
        if self.y() + 1 < max { Some((self.x(), self.y() + 1)) } else { None }
    }

    fn left(&self) -> Option<IPos> {
        if self.x() == 0 { None } else { Some((self.x() - 1, self.y())) }
    }
    fn right(&self, max: i32) -> Option<IPos> {
        if self.x() + 1 < max { Some((self.x() + 1, self.y())) } else { None }
    }
    fn dir(&self, dir: &Dir, maxy: i32, maxx: i32) -> Option<IPos> {
        match dir {
            Dir::Up => self.up(),
            Dir::Down => self.down(maxy),
            Dir::Left => self.left(),
            Dir::Right => self.right(maxx),
        }
    }
    fn new(x: i32, y: i32) -> IPos {
        (x, y)
    }
    fn manhattan(&self, other: &Self) -> i32 {
        self.x().abs_diff(other.x()) as i32 + self.y().abs_diff(other.y()) as i32
    }
    #[allow(dead_code)]
    fn neighbors(&self, maxy: i32, maxx: i32) -> Vec<IPos> {
        [self.up(), self.down(maxy), self.left(), self.right(maxx)].iter().filter_map(|x| *x).collect()
    }
    #[allow(dead_code)]
    fn neighbors_dir(&self, maxy: i32, maxx: i32) -> Vec<(IPos, Dir)> {
        vec![
            (self.up(), Dir::Up),
            (self.down(maxy), Dir::Down),
            (self.left(), Dir::Left),
            (self.right(maxx), Dir::Right),
        ]
        .iter()
        .filter_map(|(x, y)| x.map(|x| (x, *y)))
        .collect()
    }
    #[allow(dead_code)]
    fn all_neighbors(&self) -> Vec<IPos> {
        vec![self.up(), self.down(i32::MAX), self.left(), self.right(i32::MAX)]
            .iter()
            .filter_map(|x| *x)
            .collect()
    }
}
impl iCoord for IPos {
    fn x(&self) -> i32 {
        self.0
    }
    fn y(&self) -> i32 {
        self.1
    }
}
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}
impl Dir {
    pub fn dirs() -> Vec<Self> {
        vec![Self::Up, Self::Down, Self::Left, Self::Right]
    }
}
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
