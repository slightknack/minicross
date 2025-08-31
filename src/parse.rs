use crate::board::{Board, Tile};
use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum ErrorParse {
    FileNotFound,
    InvalidFormat,
    InvalidCharacter(char),
    WrongDimensions,
}

impl std::fmt::Display for ErrorParse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorParse::FileNotFound => write!(f, "File not found"),
            ErrorParse::InvalidFormat => write!(f, "Invalid puzzle format"),
            ErrorParse::InvalidCharacter(c) => write!(f, "Invalid character: '{}'", c),
            ErrorParse::WrongDimensions => write!(f, "Puzzle must be 5x5"),
        }
    }
}

impl std::error::Error for ErrorParse {}

pub fn parse_puzzle<P: AsRef<Path>>(path: P) -> Result<Board, ErrorParse> {
    let content = fs::read_to_string(path).map_err(|_| ErrorParse::FileNotFound)?;

    let lines: Vec<&str> = content.lines().collect();

    if lines.len() != 5 {
        return Err(ErrorParse::WrongDimensions);
    }

    let mut board = Board::new();

    for (row_idx, line) in lines.iter().enumerate() {
        let parts: Vec<&str> = line.split(' ').collect();

        if parts.len() != 5 {
            return Err(ErrorParse::WrongDimensions);
        }

        for (col_idx, part) in parts.iter().enumerate() {
            if part.len() != 1 {
                return Err(ErrorParse::InvalidFormat);
            }
            let ch = part.chars().next().unwrap();
            match Tile::from_char(ch) {
                Some(tile) => {
                    board.set(row_idx, col_idx, tile);
                }
                None => return Err(ErrorParse::InvalidCharacter(ch)),
            }
        }
    }

    Ok(board)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    fn create_test_file(content: &str) -> std::io::Result<String> {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = format!("/tmp/test_puzzle_{}_{}.txt", std::process::id(), timestamp);
        let mut file = File::create(&path)?;
        file.write_all(content.as_bytes())?;
        Ok(path)
    }

    #[test]
    fn test_parse_valid_puzzle() {
        let content = ". _ _ _ .\n_ _ _ _ _\n_ _ _ _ _\n_ _ _ _ _\n. _ _ _ .";
        let path = create_test_file(content).unwrap();

        let result = parse_puzzle(&path);
        assert!(result.is_ok());

        let board = result.unwrap();
        assert_eq!(board.get(0, 0), Some(Tile::Black));
        assert_eq!(board.get(0, 1), Some(Tile::Blank));
        assert_eq!(board.get(0, 4), Some(Tile::Black));
        assert_eq!(board.get(4, 0), Some(Tile::Black));
        assert_eq!(board.get(4, 4), Some(Tile::Black));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_parse_file_not_found() {
        let result = parse_puzzle("nonexistent_file.txt");
        assert_eq!(result, Err(ErrorParse::FileNotFound));
    }

    #[test]
    fn test_parse_wrong_dimensions() {
        // Too few rows
        let content = ". _ _ _ .\n_ _ _ _ _\n_ _ _ _ _";
        let path = create_test_file(content).unwrap();

        let result = parse_puzzle(&path);
        assert_eq!(result, Err(ErrorParse::WrongDimensions));

        std::fs::remove_file(path).ok();

        // Too few columns
        let content = ". _ _ _\n_ _ _ _\n_ _ _ _\n_ _ _ _\n. _ _ _";
        let path = create_test_file(content).unwrap();

        let result = parse_puzzle(&path);
        assert_eq!(result, Err(ErrorParse::WrongDimensions));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_parse_invalid_character() {
        let content = ". _ _ _ .\n_ _ _ _ _\n_ _ @ _ _\n_ _ _ _ _\n. _ _ _ .";
        let path = create_test_file(content).unwrap();

        let result = parse_puzzle(&path);
        assert_eq!(result, Err(ErrorParse::InvalidCharacter('@')));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_parse_with_letters() {
        let content = ". A B C .\nD E F G H\nI J K L M\nN O P Q R\n. S T U .";
        let path = create_test_file(content).unwrap();

        let result = parse_puzzle(&path);
        assert!(result.is_ok());

        let board = result.unwrap();
        assert_eq!(board.get(0, 0), Some(Tile::Black));
        assert_eq!(board.get(0, 1), Some(Tile::A));
        assert_eq!(board.get(0, 2), Some(Tile::B));
        assert_eq!(board.get(1, 0), Some(Tile::D));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_error_display() {
        assert_eq!(format!("{}", ErrorParse::FileNotFound), "File not found");
        assert_eq!(
            format!("{}", ErrorParse::InvalidFormat),
            "Invalid puzzle format"
        );
        assert_eq!(
            format!("{}", ErrorParse::InvalidCharacter('x')),
            "Invalid character: 'x'"
        );
        assert_eq!(
            format!("{}", ErrorParse::WrongDimensions),
            "Puzzle must be 5x5"
        );
    }
}
