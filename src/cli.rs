use crate::dict::{ErrorDict, load_dict};
use crate::list::{ErrorList, extract_word_list};
use crate::parse::{ErrorParse, parse_puzzle};
use crate::solver::{ErrorSolve, solve};
use std::env;

#[derive(Debug, PartialEq)]
pub enum ErrorCli {
    NoArguments,
    TooManyArguments,
    ParseError(ErrorParse),
    DictError(ErrorDict),
    SolveError(ErrorSolve),
    ListError(ErrorList),
}

impl std::fmt::Display for ErrorCli {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorCli::NoArguments => write!(
                f,
                "No file path provided. Usage: minicross <path/to/file.txt>"
            ),
            ErrorCli::TooManyArguments => {
                write!(f, "Too many arguments. Usage: minicross <path/to/file.txt>")
            }
            ErrorCli::ParseError(e) => write!(f, "Failed to parse puzzle: {}", e),
            ErrorCli::DictError(e) => write!(f, "Failed to load dictionary: {}", e),
            ErrorCli::SolveError(e) => write!(f, "Failed to solve puzzle: {}", e),
            ErrorCli::ListError(e) => write!(f, "Failed to extract word list: {}", e),
        }
    }
}

impl std::error::Error for ErrorCli {}

impl From<ErrorList> for ErrorCli {
    fn from(err: ErrorList) -> Self {
        ErrorCli::ListError(err)
    }
}

pub fn run() -> Result<(), ErrorCli> {
    let args: Vec<String> = env::args().collect();

    // args[0] is the program name, so we expect exactly 2 args total
    match args.len() {
        1 => Err(ErrorCli::NoArguments),
        2 => {
            let file_path = &args[1];

            // Load the dictionary
            let dict = load_dict("assets/words.txt").map_err(ErrorCli::DictError)?;

            // Parse the puzzle
            let board = parse_puzzle(file_path).map_err(ErrorCli::ParseError)?;

            // Solve the puzzle
            let solved_board = solve(&board, &dict).map_err(ErrorCli::SolveError)?;

            // Print the solved board
            println!("{}", solved_board);

            // Extract and print the word list
            let word_list = extract_word_list(&solved_board).map_err(ErrorCli::ListError)?;

            println!("\nAcross:");
            for (i, word) in word_list.across.iter().enumerate() {
                println!("{}. {}", i + 1, word);
            }

            println!("\nDown:");
            for (i, word) in word_list.down.iter().enumerate() {
                println!("{}. {}", i + 1, word);
            }

            Ok(())
        }
        _ => Err(ErrorCli::TooManyArguments),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        assert_eq!(
            format!("{}", ErrorCli::NoArguments),
            "No file path provided. Usage: minicross <path/to/file.txt>"
        );

        assert_eq!(
            format!("{}", ErrorCli::TooManyArguments),
            "Too many arguments. Usage: minicross <path/to/file.txt>"
        );

        let parse_error = ErrorParse::FileNotFound;
        assert_eq!(
            format!("{}", ErrorCli::ParseError(parse_error)),
            "Failed to parse puzzle: File not found"
        );

        let dict_error = ErrorDict::FileNotFound;
        assert_eq!(
            format!("{}", ErrorCli::DictError(dict_error)),
            "Failed to load dictionary: Dictionary file not found"
        );

        let solve_error = ErrorSolve::UnsolvableBoard;
        assert_eq!(
            format!("{}", ErrorCli::SolveError(solve_error)),
            "Failed to solve puzzle: Board cannot be solved"
        );

        let list_error = ErrorList::HasBlankTiles;
        assert_eq!(
            format!("{}", ErrorCli::ListError(list_error)),
            "Failed to extract word list: Board contains blank tiles"
        );
    }

    #[test]
    fn test_error_debug() {
        // Test that Debug is implemented
        let error = ErrorCli::NoArguments;
        assert_eq!(format!("{:?}", error), "NoArguments");
    }
}
