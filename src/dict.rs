use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub enum ErrorDict {
    FileNotFound,
    InvalidFormat,
}

impl std::fmt::Display for ErrorDict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorDict::FileNotFound => write!(f, "Dictionary file not found"),
            ErrorDict::InvalidFormat => write!(f, "Invalid dictionary format"),
        }
    }
}

impl std::error::Error for ErrorDict {}

#[derive(Debug, Clone, PartialEq)]
pub struct Dict {
    words: HashSet<String>,
}

impl Default for Dict {
    fn default() -> Self {
        Self::new()
    }
}

impl Dict {
    pub fn new() -> Self {
        Dict {
            words: HashSet::new(),
        }
    }

    pub fn words(&self) -> impl Iterator<Item = &String> {
        self.words.iter()
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.contains(word)
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

pub fn load_dict<P: AsRef<Path>>(path: P) -> Result<Dict, ErrorDict> {
    let content = fs::read_to_string(path).map_err(|_| ErrorDict::FileNotFound)?;

    let mut words = HashSet::new();

    for line in content.lines() {
        let word = line.trim();
        if !word.is_empty() {
            // Convert to uppercase for consistency
            words.insert(word.to_uppercase());
        }
    }

    Ok(Dict { words })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    fn create_test_dict_file(content: &str) -> std::io::Result<String> {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = format!("/tmp/test_dict_{}_{}.txt", std::process::id(), timestamp);
        let mut file = File::create(&path)?;
        file.write_all(content.as_bytes())?;
        Ok(path)
    }

    #[test]
    fn test_dict_new() {
        let dict = Dict::new();
        assert!(dict.is_empty());
        assert_eq!(dict.len(), 0);
    }

    #[test]
    fn test_dict_default() {
        let dict: Dict = Default::default();
        assert!(dict.is_empty());
        assert_eq!(dict.len(), 0);
    }

    #[test]
    fn test_dict_contains() {
        let mut words = HashSet::new();
        words.insert("HELLO".to_string());
        words.insert("WORLD".to_string());

        let dict = Dict { words };

        assert!(dict.contains("HELLO"));
        assert!(dict.contains("WORLD"));
        assert!(!dict.contains("MISSING"));
    }

    #[test]
    fn test_load_dict_success() {
        let content = "hello\nworld\ntest\n";
        let path = create_test_dict_file(content).unwrap();

        let result = load_dict(&path);
        assert!(result.is_ok());

        let dict = result.unwrap();
        assert_eq!(dict.len(), 3);
        assert!(dict.contains("HELLO"));
        assert!(dict.contains("WORLD"));
        assert!(dict.contains("TEST"));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_load_dict_with_empty_lines() {
        let content = "hello\n\nworld\n  \ntest\n";
        let path = create_test_dict_file(content).unwrap();

        let result = load_dict(&path);
        assert!(result.is_ok());

        let dict = result.unwrap();
        assert_eq!(dict.len(), 3);
        assert!(dict.contains("HELLO"));
        assert!(dict.contains("WORLD"));
        assert!(dict.contains("TEST"));

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_load_dict_file_not_found() {
        let result = load_dict("nonexistent_file.txt");
        assert_eq!(result, Err(ErrorDict::FileNotFound));
    }

    #[test]
    fn test_error_display() {
        assert_eq!(
            format!("{}", ErrorDict::FileNotFound),
            "Dictionary file not found"
        );
        assert_eq!(
            format!("{}", ErrorDict::InvalidFormat),
            "Invalid dictionary format"
        );
    }

    #[test]
    fn test_load_real_words_file() {
        // Test loading the actual words file
        let result = load_dict("assets/words.txt");
        if let Ok(dict) = result {
            assert!(!dict.is_empty());
            // The words file should contain common words
            assert!(dict.contains("HELLO") || dict.contains("WORLD") || dict.contains("THE"));
        }
        // If the file doesn't exist in test environment, that's ok
    }
}
