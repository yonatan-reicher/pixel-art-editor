use crate::utils::direction::Direction;

pub type I = i32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Vector(pub I, pub I);

impl Vector {
    const LEFT: Self = Vector(-1, 0);
    const RIGHT: Self = Vector(1, 0);
    const UP: Self = Vector(0, 1);
    const DOWN: Self = Vector(0, -1);

    pub const fn from_direction(d: Direction) -> Self {
        match d {
            Direction::Left => Self::LEFT,
            Direction::Right => Self::RIGHT,
            Direction::Up => Self::UP,
            Direction::Down => Self::DOWN,
        }
    }
}

impl From<Direction> for Vector {
    fn from(d: Direction) -> Self {
        Self::from_direction(d)
    }
}

impl std::ops::Add for Vector {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl std::ops::AddAssign for Vector {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
        self.1 += rhs.1;
    }
}

impl std::ops::Sub for Vector {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl std::ops::SubAssign for Vector {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
        self.1 -= rhs.1;
    }
}

impl std::ops::Mul<I> for Vector {
    type Output = Self;
    fn mul(self, rhs: I) -> Self::Output {
        Self(self.0 * rhs, self.1 * rhs)
    }
}

impl std::ops::MulAssign<I> for Vector {
    fn mul_assign(&mut self, rhs: I) {
        self.0 *= rhs;
        self.1 *= rhs;
    }
}

impl std::ops::Div<I> for Vector {
    type Output = Self;
    fn div(self, rhs: I) -> Self::Output {
        Self(self.0 / rhs, self.1 / rhs)
    }
}

impl std::ops::DivAssign<I> for Vector {
    fn div_assign(&mut self, rhs: I) {
        self.0 /= rhs;
        self.1 /= rhs;
    }
}
