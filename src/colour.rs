#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Colour {
    pub const COUNT: usize = Self::Violet as usize + 1;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    pub fn from_char(colour: char) -> Self {
        match colour {
            'r' => Colour::Red,
            'o' => Colour::Orange,
            'y' => Colour::Yellow,
            'g' => Colour::Green,
            'b' => Colour::Blue,
            'v' => Colour::Violet,
            _ => panic!("invalid colour code '{colour}'"),
        }
    }
    pub fn to_char(self) -> char {
        match self {
            Colour::Red => 'r',
            Colour::Orange => 'o',
            Colour::Yellow => 'y',
            Colour::Green => 'g',
            Colour::Blue => 'b',
            Colour::Violet => 'v',
        }
    }

    pub fn from_number(number: usize) -> Self {
        match number {
            0 => Colour::Red,
            1 => Colour::Orange,
            2 => Colour::Yellow,
            3 => Colour::Green,
            4 => Colour::Blue,
            5 => Colour::Violet,
            _ => panic!("invalid colour number '{number}'"),
        }
    }
}
