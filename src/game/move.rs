use super::*;

#[derive(Clone, Copy)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: PieceKind,
}

impl Move {
    pub fn new(from: Square, to: Square) -> Self {
        Self {
            from,
            to,
            promotion: PieceKind::Queen
        }
    }

    pub fn promotion(from: Square, to: Square, target: PieceKind) -> Self {
        Self {
            from,
            to,
            promotion: target,
        }
    }

    pub fn from_uci(uci: &str) -> Option<Self> {
        if !uci.is_ascii() || uci.len() < 4 || uci.len() > 5 {
            return None;
        }

        let from = Square::new(&uci[0..2])?;
        let to = Square::new(&uci[2..4])?;
        Some(Self {
            from,
            to,
            promotion: if uci.len() == 5 && let Some(target) = uci[4..5].chars().next() {
                PieceKind::new(target)?
            } else {
                PieceKind::Queen
            },
        })
    }

    pub fn to_uci(&self) -> String {
        let mut s = format!("{}{}", self.from, self.to);
        s.push(self.promotion.char());
        s
    }
}

impl std::fmt::Debug for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_uci())
    }
}

impl std::fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_uci())
    }
}

