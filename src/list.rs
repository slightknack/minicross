use crate::board::{Board, Tile};
use std::collections::HashSet;

#[derive(Debug, PartialEq)]
pub struct WordList {
    pub across: [String; 5],
    pub down: [String; 5],
}

#[derive(Debug, PartialEq)]
pub enum ErrorList {
    HasBlankTiles,
    HasDuplicateWords,
    IncorrectWordCount,
}

impl std::fmt::Display for ErrorList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorList::HasBlankTiles => write!(f, "Board contains blank tiles"),
            ErrorList::HasDuplicateWords => write!(f, "Board contains duplicate words"),
            ErrorList::IncorrectWordCount => {
                write!(f, "Board does not have exactly 5 across and 5 down words")
            }
        }
    }
}

impl std::error::Error for ErrorList {}

/// Extracts exactly 5 across and 5 down words from a solved board.
///
/// Returns a WordList containing exactly 5 across (horizontal) words
/// and 5 down (vertical) words.
///
/// # Errors
///
/// Returns `ErrorList::HasBlankTiles` if the board contains any blank tiles.
/// Returns `ErrorList::HasDuplicateWords` if the board contains duplicate words.
/// Returns `ErrorList::IncorrectWordCount` if the board doesn't have exactly 5 across and 5 down words.
pub fn extract_word_list(board: &Board) -> Result<WordList, ErrorList> {
    // First check for blank tiles
    for row in 0..5 {
        for col in 0..5 {
            if board.get(row, col) == Some(Tile::Blank) {
                return Err(ErrorList::HasBlankTiles);
            }
        }
    }

    let mut across_words = Vec::new();
    let mut down_words = Vec::new();
    let mut word_set = HashSet::new();

    // Extract horizontal (across) words first
    for row in 0..5 {
        let mut current_word = String::new();
        for col in 0..5 {
            let tile = board.get(row, col).unwrap();
            if tile == Tile::Black {
                if current_word.len() >= 3 {
                    if word_set.contains(&current_word) {
                        return Err(ErrorList::HasDuplicateWords);
                    }
                    word_set.insert(current_word.clone());
                    across_words.push(current_word.clone());
                }
                current_word.clear();
            } else {
                current_word.push(tile.to_char());
            }
        }
        // Check word at end of row
        if current_word.len() >= 3 {
            if word_set.contains(&current_word) {
                return Err(ErrorList::HasDuplicateWords);
            }
            word_set.insert(current_word.clone());
            across_words.push(current_word);
        }
    }

    // Extract vertical (down) words
    for col in 0..5 {
        let mut current_word = String::new();
        for row in 0..5 {
            let tile = board.get(row, col).unwrap();
            if tile == Tile::Black {
                if current_word.len() >= 3 {
                    if word_set.contains(&current_word) {
                        return Err(ErrorList::HasDuplicateWords);
                    }
                    word_set.insert(current_word.clone());
                    down_words.push(current_word.clone());
                }
                current_word.clear();
            } else {
                current_word.push(tile.to_char());
            }
        }
        // Check word at end of column
        if current_word.len() >= 3 {
            if word_set.contains(&current_word) {
                return Err(ErrorList::HasDuplicateWords);
            }
            word_set.insert(current_word.clone());
            down_words.push(current_word);
        }
    }

    // Ensure we have exactly 5 across and 5 down words
    if across_words.len() != 5 || down_words.len() != 5 {
        return Err(ErrorList::IncorrectWordCount);
    }

    // Convert to fixed-size arrays
    let across: [String; 5] = across_words
        .try_into()
        .map_err(|_| ErrorList::IncorrectWordCount)?;
    let down: [String; 5] = down_words
        .try_into()
        .map_err(|_| ErrorList::IncorrectWordCount)?;

    Ok(WordList { across, down })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, Tile};

    #[test]
    fn test_extract_word_list_has_blanks() {
        let mut board = Board::new(); // All blanks by default
        board.set(0, 0, Tile::C);
        // Leave some blanks

        let result = extract_word_list(&board);
        assert_eq!(result, Err(ErrorList::HasBlankTiles));
    }

    #[test]
    fn test_extract_word_list_duplicate_words() {
        let mut board = Board::new();

        // Create board with duplicate words
        // CAT
        // ...
        // CAT
        board.set(0, 0, Tile::C);
        board.set(0, 1, Tile::A);
        board.set(0, 2, Tile::T);
        board.set(2, 0, Tile::C);
        board.set(2, 1, Tile::A);
        board.set(2, 2, Tile::T);

        // Fill rest with black
        for row in 0..5 {
            for col in 0..5 {
                if board.get(row, col) == Some(Tile::Blank) {
                    board.set(row, col, Tile::Black);
                }
            }
        }

        let result = extract_word_list(&board);
        assert_eq!(result, Err(ErrorList::HasDuplicateWords));
    }

    #[test]
    fn test_extract_word_list_success_5x5() {
        let mut board = Board::new();

        // Create a simple Thursday-like pattern:
        // . A B C D
        // . E F G H
        // I J K L M
        // N O P Q .
        // R S T U .

        // Set black tiles
        board.set(0, 0, Tile::Black);
        board.set(1, 0, Tile::Black);
        board.set(3, 4, Tile::Black);
        board.set(4, 4, Tile::Black);

        // Fill with simple letters - exact letters don't matter for this test
        board.set(0, 1, Tile::A);
        board.set(0, 2, Tile::B);
        board.set(0, 3, Tile::C);
        board.set(0, 4, Tile::D);
        board.set(1, 1, Tile::E);
        board.set(1, 2, Tile::F);
        board.set(1, 3, Tile::G);
        board.set(1, 4, Tile::H);
        board.set(2, 0, Tile::I);
        board.set(2, 1, Tile::J);
        board.set(2, 2, Tile::K);
        board.set(2, 3, Tile::L);
        board.set(2, 4, Tile::M);
        board.set(3, 0, Tile::N);
        board.set(3, 1, Tile::O);
        board.set(3, 2, Tile::P);
        board.set(3, 3, Tile::Q);
        board.set(4, 0, Tile::R);
        board.set(4, 1, Tile::S);
        board.set(4, 2, Tile::T);
        board.set(4, 3, Tile::U);

        let result = extract_word_list(&board);
        assert!(result.is_ok());
        let word_list = result.unwrap();

        // Check we have exactly 5 across and 5 down words
        assert_eq!(word_list.across.len(), 5);
        assert_eq!(word_list.down.len(), 5);

        // Check that all words have at least 3 characters
        for word in &word_list.across {
            assert!(word.len() >= 3, "Across word '{}' is too short", word);
        }
        for word in &word_list.down {
            assert!(word.len() >= 3, "Down word '{}' is too short", word);
        }

        // Check that we have the expected structure (WordList with arrays)
        assert_eq!(
            std::mem::size_of_val(&word_list.across),
            std::mem::size_of::<[String; 5]>()
        );
        assert_eq!(
            std::mem::size_of_val(&word_list.down),
            std::mem::size_of::<[String; 5]>()
        );
    }

    #[test]
    fn test_extract_word_list_incorrect_count() {
        let mut board = Board::new();

        // Create a board with only 2 across words, should fail
        // CAT..
        // DOG..
        // .....
        // .....
        // .....

        board.set(0, 0, Tile::C);
        board.set(0, 1, Tile::A);
        board.set(0, 2, Tile::T);
        board.set(1, 0, Tile::D);
        board.set(1, 1, Tile::O);
        board.set(1, 2, Tile::G);

        // Fill rest with black
        for row in 0..5 {
            for col in 0..5 {
                if board.get(row, col) == Some(Tile::Blank) {
                    board.set(row, col, Tile::Black);
                }
            }
        }

        let result = extract_word_list(&board);
        assert_eq!(result, Err(ErrorList::IncorrectWordCount));
    }

    #[test]
    fn test_error_display() {
        assert_eq!(
            format!("{}", ErrorList::HasBlankTiles),
            "Board contains blank tiles"
        );
        assert_eq!(
            format!("{}", ErrorList::HasDuplicateWords),
            "Board contains duplicate words"
        );
        assert_eq!(
            format!("{}", ErrorList::IncorrectWordCount),
            "Board does not have exactly 5 across and 5 down words"
        );
    }
}
