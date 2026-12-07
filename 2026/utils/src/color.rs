#[derive(Eq, PartialEq, Debug, Hash, Clone, Copy)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

//impl From<char> for Color {
    //fn from(value: char) -> Self {
        //match value {
            //'r' => Color::Red,
            //'o' => Color::Orange,
            //'y' => Color::Yellow,
            //'g' => Color::Green,
            //'b' => Color::Blue,
            //'v' => Color::Violet,
            //_ => panic!("Not a color"),
        //}
    //}
//}


impl From<usize> for Color {
    fn from(value: usize) -> Self {
        match value {
            1 => Color::Red,
            2 => Color::Orange,
            3 => Color::Yellow,
            4 => Color::Green,
            5 => Color::Blue,
            6 => Color::Violet,
            _ => panic!("Not a color"),
        }
    }
}

impl TryFrom<char> for Color {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err("Not a color"),
        }
    }
}

impl Color {
    pub fn value(&self) -> usize {
        match self {
            Color::Red => 1,
            Color::Orange => 2,
            Color::Yellow => 3,
            Color::Green => 4,
            Color::Blue => 5,
            Color::Violet => 6,
        }
    }
    pub fn d(&self, other: &Color) -> usize {
        let v1 = self.value();
        let v2 = other.value();
        if v1 < v2 { v2 - v1 } else { (v2 + 6) - v1 }
    }
}
