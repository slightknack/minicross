use std::str::FromStr;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tile {
    A = b'A',
    B = b'B',
    C = b'C',
    D = b'D',
    E = b'E',
    F = b'F',
    G = b'G',
    H = b'H',
    I = b'I',
    J = b'J',
    K = b'K',
    L = b'L',
    M = b'M',
    N = b'N',
    O = b'O',
    P = b'P',
    Q = b'Q',
    R = b'R',
    S = b'S',
    T = b'T',
    U = b'U',
    V = b'V',
    W = b'W',
    X = b'X',
    Y = b'Y',
    Z = b'Z',
    Black = 0,
    Blank = 1,
}

impl Tile {
    pub fn from_char(c: char) -> Option<Tile> {
        match c {
            'A'..='Z' => Some(unsafe { std::mem::transmute::<u8, Tile>(c as u8) }),
            'a'..='z' => {
                Some(unsafe { std::mem::transmute::<u8, Tile>((c as u8).to_ascii_uppercase()) })
            }
            '.' => Some(Tile::Black),
            '_' => Some(Tile::Blank),
            ' ' => Some(Tile::Blank),
            _ => None,
        }
    }

    pub fn to_char(self) -> char {
        match self {
            Tile::Black => '.',
            Tile::Blank => '_',
            _ => self as u8 as char,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    pub tiles: [Tile; 25],
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    pub fn new() -> Self {
        Board {
            tiles: [Tile::Blank; 25],
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<Tile> {
        if row >= 5 || col >= 5 {
            return None;
        }
        Some(self.tiles[row * 5 + col])
    }

    pub fn set(&mut self, row: usize, col: usize, tile: Tile) -> bool {
        if row >= 5 || col >= 5 {
            return false;
        }
        self.tiles[row * 5 + col] = tile;
        true
    }

    pub fn has_blanks(&self) -> bool {
        self.tiles.contains(&Tile::Blank)
    }
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..5 {
            for col in 0..5 {
                if col > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{}", self.get(row, col).unwrap().to_char())?;
            }
            if row < 4 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// Represents a word pattern for crossword puzzle matching.
///
/// A `Word` contains a sequence of tiles that can be letters, blanks (`_`),
/// or black squares (`.`). It's used for pattern matching against dictionary words.
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    tiles: Vec<Tile>,
}

impl Word {
    /// Creates a new `Word` from a vector of tiles.
    pub fn new(tiles: Vec<Tile>) -> Self {
        Word { tiles }
    }

    /// Creates a new `Word` from a slice of tiles.
    pub fn from_tiles(tiles: &[Tile]) -> Self {
        Word {
            tiles: tiles.to_vec(),
        }
    }

    /// Returns a reference to the tiles in this word.
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    /// Returns the number of tiles in this word.
    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    /// Returns `true` if this word contains no tiles.
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }
}

impl From<Vec<Tile>> for Word {
    fn from(tiles: Vec<Tile>) -> Self {
        Word::new(tiles)
    }
}

impl std::fmt::Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for tile in &self.tiles {
            write!(f, "{}", tile.to_char())?;
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    InvalidCharacter(char),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::InvalidCharacter(c) => write!(f, "Invalid character: '{}'", c),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a string into a `Word`.
///
/// Supports letters (A-Z, a-z), blanks (`_`), and black squares (`.`).
impl FromStr for Word {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut tiles = Vec::new();
        for c in s.chars() {
            match Tile::from_char(c) {
                Some(tile) => tiles.push(tile),
                None => return Err(ParseError::InvalidCharacter(c)),
            }
        }
        Ok(Word::new(tiles))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_from_char() {
        assert_eq!(Tile::from_char('A'), Some(Tile::A));
        assert_eq!(Tile::from_char('a'), Some(Tile::A));
        assert_eq!(Tile::from_char('Z'), Some(Tile::Z));
        assert_eq!(Tile::from_char('z'), Some(Tile::Z));
        assert_eq!(Tile::from_char('.'), Some(Tile::Black));
        assert_eq!(Tile::from_char('_'), Some(Tile::Blank));
        assert_eq!(Tile::from_char(' '), Some(Tile::Blank));
        assert_eq!(Tile::from_char('1'), None);
    }

    #[test]
    fn test_tile_to_char() {
        assert_eq!(Tile::A.to_char(), 'A');
        assert_eq!(Tile::Z.to_char(), 'Z');
        assert_eq!(Tile::Black.to_char(), '.');
        assert_eq!(Tile::Blank.to_char(), '_');
    }

    #[test]
    fn test_board_new() {
        let board = Board::new();
        assert_eq!(board.tiles.len(), 25);
        assert_eq!(board.tiles[0], Tile::Blank);
    }

    #[test]
    fn test_board_get_set() {
        let mut board = Board::new();

        // Test valid coordinates
        assert_eq!(board.get(0, 0), Some(Tile::Blank));
        assert!(board.set(0, 0, Tile::A));
        assert_eq!(board.get(0, 0), Some(Tile::A));

        // Test invalid coordinates
        assert_eq!(board.get(5, 0), None);
        assert_eq!(board.get(0, 5), None);
        assert!(!board.set(5, 0, Tile::A));
        assert!(!board.set(0, 5, Tile::A));
    }

    #[test]
    fn test_board_display() {
        let mut board = Board::new();
        board.set(0, 0, Tile::Black);
        board.set(0, 4, Tile::Black);
        board.set(4, 0, Tile::Black);
        board.set(4, 4, Tile::Black);

        let display = format!("{}", board);
        assert!(display.contains("."));
        assert!(display.contains("_"));
    }

    #[test]
    fn test_word_type() {
        let tiles = vec![Tile::H, Tile::E, Tile::L, Tile::L, Tile::O];
        let word = Word::new(tiles.clone());

        assert_eq!(word.len(), 5);
        assert!(!word.is_empty());
        assert_eq!(word.tiles(), &tiles);

        let word2: Word = tiles.into();
        assert_eq!(word, word2);

        let word3 = Word::from_tiles(&[Tile::A, Tile::B, Tile::C]);
        assert_eq!(word3.len(), 3);
    }

    #[test]
    fn test_word_from_str() {
        let word = "HELLO".parse::<Word>().unwrap();
        assert_eq!(word.len(), 5);
        assert_eq!(word.tiles(), &[Tile::H, Tile::E, Tile::L, Tile::L, Tile::O]);

        let word_with_blanks = "HE__O".parse::<Word>().unwrap();
        assert_eq!(
            word_with_blanks.tiles(),
            &[Tile::H, Tile::E, Tile::Blank, Tile::Blank, Tile::O]
        );

        // Invalid characters should return error
        let result = "HE@LO".parse::<Word>();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ParseError::InvalidCharacter('@'));
    }

    #[test]
    fn test_word_display() {
        let word = Word::new(vec![Tile::H, Tile::E, Tile::L, Tile::L, Tile::O]);
        assert_eq!(format!("{}", word), "HELLO");

        let word_with_blanks = Word::new(vec![Tile::H, Tile::E, Tile::Blank, Tile::Blank, Tile::O]);
        assert_eq!(format!("{}", word_with_blanks), "HE__O");

        let word_with_black = Word::new(vec![Tile::H, Tile::E, Tile::Black, Tile::L, Tile::O]);
        assert_eq!(format!("{}", word_with_black), "HE.LO");
    }

    #[test]
    fn test_parse_error_display() {
        assert_eq!(
            format!("{}", ParseError::InvalidCharacter('x')),
            "Invalid character: 'x'"
        );
    }
}
