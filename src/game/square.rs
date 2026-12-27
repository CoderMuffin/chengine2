#[derive(Copy, Clone, Eq, Hash, PartialEq)]
pub struct Square {
    pub index: u8
}

impl Square {
    pub fn new(square: &str) -> Option<Square> {
        let mut str_iter = square.chars();
        Some((
            (match str_iter.next()? {
                x @ 'a'..='h' => x as u32 - 97,
                _ => return None,
            }) as u8,
            (match str_iter.next()? {
                x @ '1'..='8' => x as u32 - 49,
                _ => return None,
            }) as u8,
        ).into())
    }

    #[inline]
    pub fn xy(&self) -> (u8, u8) {
        (self.index % 8, self.index / 8)
    }

    #[inline]
    pub fn index(x: u8, y: u8) -> usize {
        debug_assert!(x < 8 && y < 8);
        (y * 8 + x) as usize
    }

    #[inline]
    pub fn i(&self) -> usize {
        self.index as usize
    }

    pub fn disp(&self) -> String {
        let (x, y) = self.xy();
        format!(
            "{}{}",
            &['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'][x as usize],
            y + 1
        )
    }
}

impl std::convert::Into<Square> for (u8, u8) {
    fn into(self) -> Square {
        Square { index: Square::index(self.0, self.1) as u8 }
    }
}

impl std::fmt::Debug for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.disp())
    }
}

impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.disp())
    }
}

impl std::ops::Add<(i8, i8)> for Square {
    type Output = Option<Self>;

    fn add(self, other: (i8, i8)) -> Option<Self> {
        let (x, y) = self.xy();
        let result = (x as i8 + other.0, y as i8 + other.1);
        if 0 <= result.0 && result.0 < 8 && 0 <= result.1 && result.1 < 8 {
            Some((result.0 as u8, result.1 as u8).into())
        } else {
            None
        }
    }
}
