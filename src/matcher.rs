use crate::board::{Tile, Word};
use crate::dict::Dict;
use rand::seq::SliceRandom;
use rand::thread_rng;

#[derive(Debug, PartialEq)]
pub enum ErrorMatch {
    InvalidLength,
    ContainsBlackTile,
}

impl std::fmt::Display for ErrorMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorMatch::InvalidLength => write!(f, "Pattern must be 3-5 characters long"),
            ErrorMatch::ContainsBlackTile => write!(f, "Pattern cannot contain black tiles"),
        }
    }
}

impl std::error::Error for ErrorMatch {}

pub fn find_matches(dict: &Dict, word: &Word) -> Result<Vec<String>, ErrorMatch> {
    if word.len() < 3 || word.len() > 5 {
        return Err(ErrorMatch::InvalidLength);
    }

    if word.tiles().iter().any(|&t| t == Tile::Black) {
        return Err(ErrorMatch::ContainsBlackTile);
    }

    let mut rng = thread_rng();
    let mut all_words: Vec<&String> = dict.words().collect();
    all_words.shuffle(&mut rng);

    let matches: Vec<String> = all_words
        .into_iter()
        .filter(|dict_word| {
            if dict_word.len() != word.len() {
                return false;
            }
            for (i, tile) in word.tiles().iter().enumerate() {
                match tile {
                    Tile::Blank => continue,
                    _ => {
                        if dict_word.chars().nth(i).unwrap() != tile.to_char() {
                            return false;
                        }
                    }
                }
            }
            true
        })
        .cloned()
        .collect();

    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dict::load_dict;

    use std::fs::File;
    use std::io::Write;

    fn create_test_dict_file(words: &[&str]) -> std::io::Result<String> {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = format!(
            "/tmp/test_matcher_dict_{}_{}.txt",
            std::process::id(),
            timestamp
        );
        let mut file = File::create(&path)?;

        for word in words {
            writeln!(file, "{}", word)?;
        }

        Ok(path)
    }

    #[test]
    fn test_find_matches_exact() {
        let path = create_test_dict_file(&["hello", "world", "house"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = "HELLO".parse::<Word>().unwrap();

        let result = find_matches(&dict, &word);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), vec!["HELLO"]);

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_find_matches_with_blanks() {
        let path = create_test_dict_file(&["cola", "cold", "come", "home"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = "COL_".parse::<Word>().unwrap();

        let result = find_matches(&dict, &word);
        assert!(result.is_ok());
        let matches = result.unwrap();
        assert!(matches.contains(&"COLA".to_string()));
        assert!(matches.contains(&"COLD".to_string()));
        assert!(!matches.contains(&"COME".to_string()));
        assert!(!matches.contains(&"HOME".to_string()));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_find_matches_multiple_blanks() {
        let path = create_test_dict_file(&["hello", "hallo", "hullo", "hills"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = "H_LLO".parse::<Word>().unwrap();

        let result = find_matches(&dict, &word);
        assert!(result.is_ok());
        let matches = result.unwrap();
        assert!(matches.contains(&"HELLO".to_string()));
        assert!(matches.contains(&"HALLO".to_string()));
        assert!(matches.contains(&"HULLO".to_string()));
        assert!(!matches.contains(&"HILLS".to_string()));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_find_matches_all_blanks() {
        let path = create_test_dict_file(&["cat", "dog", "bat", "rat"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = "__T".parse::<Word>().unwrap();

        let result = find_matches(&dict, &word);
        assert!(result.is_ok());
        let matches = result.unwrap();
        assert!(matches.contains(&"CAT".to_string()));
        assert!(matches.contains(&"BAT".to_string()));
        assert!(matches.contains(&"RAT".to_string()));
        assert!(!matches.contains(&"DOG".to_string()));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_find_matches_no_matches() {
        let path = create_test_dict_file(&["hello", "world"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = "XYZ".parse::<Word>().unwrap();

        let result = find_matches(&dict, &word);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Vec::<String>::new());

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_error_invalid_length_too_short() {
        let path = create_test_dict_file(&["hello"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = Word::new(vec![Tile::H, Tile::I]);

        let result = find_matches(&dict, &word);
        assert_eq!(result, Err(ErrorMatch::InvalidLength));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_error_invalid_length_too_long() {
        let path = create_test_dict_file(&["hello"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = Word::new(vec![Tile::H, Tile::E, Tile::L, Tile::L, Tile::O, Tile::W]);

        let result = find_matches(&dict, &word);
        assert_eq!(result, Err(ErrorMatch::InvalidLength));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_error_contains_black_tile() {
        let path = create_test_dict_file(&["hello"]).unwrap();
        let dict = load_dict(&path).unwrap();
        let word = Word::new(vec![Tile::H, Tile::E, Tile::Black, Tile::L, Tile::O]);

        let result = find_matches(&dict, &word);
        assert_eq!(result, Err(ErrorMatch::ContainsBlackTile));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_error_display() {
        assert_eq!(
            format!("{}", ErrorMatch::InvalidLength),
            "Pattern must be 3-5 characters long"
        );
        assert_eq!(
            format!("{}", ErrorMatch::ContainsBlackTile),
            "Pattern cannot contain black tiles"
        );
    }
}
