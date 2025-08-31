use crate::board::{Board, Tile, Word};
use crate::dict::Dict;
use crate::matcher::find_matches;
use std::collections::HashSet;

const MAX_DEPTH: usize = 20;

#[derive(Debug, PartialEq)]
pub enum ErrorSolve {
    UnsolvableBoard,
    MatcherError(crate::matcher::ErrorMatch),
    DepthLimitExceeded,
}

impl std::fmt::Display for ErrorSolve {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorSolve::UnsolvableBoard => write!(f, "Board cannot be solved"),
            ErrorSolve::MatcherError(e) => write!(f, "Matcher error: {}", e),
            ErrorSolve::DepthLimitExceeded => write!(f, "Solver depth limit exceeded"),
        }
    }
}

impl From<crate::matcher::ErrorMatch> for ErrorSolve {
    fn from(err: crate::matcher::ErrorMatch) -> Self {
        ErrorSolve::MatcherError(err)
    }
}

pub fn solve(board: &Board, dict: &Dict) -> Result<Board, ErrorSolve> {
    let mut visited_boards = HashSet::new();
    solve_recursive(board.clone(), dict, &mut visited_boards, 0, false)
}

pub fn solve_pretty(board: &Board, dict: &Dict) -> Result<Board, ErrorSolve> {
    let mut visited_boards = HashSet::new();
    solve_recursive(board.clone(), dict, &mut visited_boards, 0, true)
}

fn solve_recursive(
    board: Board,
    dict: &Dict,
    visited: &mut HashSet<String>,
    depth: usize,
    print: bool,
) -> Result<Board, ErrorSolve> {
    if depth > MAX_DEPTH {
        return Err(ErrorSolve::DepthLimitExceeded);
    }

    if !board.has_blanks() {
        return Ok(board);
    }

    let board_str = board.to_string();
    if visited.contains(&board_str) {
        return Err(ErrorSolve::UnsolvableBoard);
    }
    visited.insert(board_str);

    let unsolved_words = find_all_unsolved_word_positions(&board);

    if unsolved_words.is_empty() {
        return if board.has_blanks() {
            Err(ErrorSolve::UnsolvableBoard)
        } else {
            Ok(board)
        };
    }

    let mut best_word_pos = None;
    let mut min_matches = usize::MAX;
    let mut best_matches = Vec::new();

    for word_pos in unsolved_words {
        let partial_word = extract_word(&board, &word_pos);
        let matches = find_matches(dict, &partial_word)?;

        if !matches.is_empty() && matches.len() < min_matches {
            min_matches = matches.len();
            best_word_pos = Some(word_pos);
            best_matches = matches;
        }
    }

    if let Some(word_pos) = best_word_pos {
        for matched_word in best_matches {
            let mut new_board = board.clone();
            if place_word(&mut new_board, &word_pos, &matched_word) {
                let is_unique = are_all_words_unique(&new_board);
                let is_solvable = is_solvable(&new_board, dict)?;

                if is_unique && is_solvable {
                    if let Ok(solved_board) =
                        solve_recursive(new_board, dict, visited, depth + 1, print)
                    {
                        return Ok(solved_board);
                    }
                }
            }
        }
    }

    if print {
        print!("\x1B[2J\x1B[1;1H");
        println!("Backtracking from board at depth {}:", depth);
        println!("{}", board);
        println!();
    }
    Err(ErrorSolve::UnsolvableBoard)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum WordPosition {
    Row { row: usize, col: usize, len: usize },
    Col { row: usize, col: usize, len: usize },
}

fn find_all_unsolved_word_positions(board: &Board) -> Vec<WordPosition> {
    let mut positions = Vec::new();
    let mut added_pos = HashSet::new();

    // Horizontal
    for r in 0..5 {
        let mut c = 0;
        while c < 5 {
            if board.get(r, c) != Some(Tile::Black) {
                let mut len = 0;
                let mut has_blank = false;
                while c + len < 5 && board.get(r, c + len) != Some(Tile::Black) {
                    if board.get(r, c + len) == Some(Tile::Blank) {
                        has_blank = true;
                    }
                    len += 1;
                }
                if has_blank && len >= 3 {
                    let pos = WordPosition::Row {
                        row: r,
                        col: c,
                        len,
                    };
                    if !added_pos.contains(&pos) {
                        positions.push(pos.clone());
                        added_pos.insert(pos);
                    }
                }
                c += len.max(1);
            } else {
                c += 1;
            }
        }
    }

    // Vertical
    for c in 0..5 {
        let mut r = 0;
        while r < 5 {
            if board.get(r, c) != Some(Tile::Black) {
                let mut len = 0;
                let mut has_blank = false;
                while r + len < 5 && board.get(r + len, c) != Some(Tile::Black) {
                    if board.get(r + len, c) == Some(Tile::Blank) {
                        has_blank = true;
                    }
                    len += 1;
                }
                if has_blank && len >= 3 {
                    let pos = WordPosition::Col {
                        row: r,
                        col: c,
                        len,
                    };
                    if !added_pos.contains(&pos) {
                        positions.push(pos.clone());
                        added_pos.insert(pos);
                    }
                }
                r += len.max(1);
            } else {
                r += 1;
            }
        }
    }
    positions
}

fn extract_word(board: &Board, pos: &WordPosition) -> Word {
    let mut tiles = Vec::new();
    match *pos {
        WordPosition::Row { row, col, len } => {
            for c in col..col + len {
                tiles.push(board.get(row, c).unwrap());
            }
        }
        WordPosition::Col { row, col, len } => {
            for r in row..row + len {
                tiles.push(board.get(r, col).unwrap());
            }
        }
    }
    Word::new(tiles)
}

fn place_word(board: &mut Board, pos: &WordPosition, word: &str) -> bool {
    let word_tiles: Vec<Tile> = word.chars().filter_map(Tile::from_char).collect();
    match *pos {
        WordPosition::Row { row, col, len } => {
            if word_tiles.len() != len {
                return false;
            }
            for (i, tile) in word_tiles.iter().enumerate() {
                board.set(row, col + i, *tile);
            }
        }
        WordPosition::Col { row, col, len } => {
            if word_tiles.len() != len {
                return false;
            }
            for (i, tile) in word_tiles.iter().enumerate() {
                board.set(row + i, col, *tile);
            }
        }
    }
    true
}

fn get_all_words(board: &Board) -> Vec<String> {
    let mut words = Vec::new();
    // Horizontal
    for r in 0..5 {
        let mut current_word = String::new();
        for c in 0..5 {
            let tile = board.get(r, c).unwrap();
            if tile == Tile::Black {
                if current_word.len() >= 3 && !current_word.contains('_') {
                    words.push(current_word.clone());
                }
                current_word.clear();
            } else {
                current_word.push(tile.to_char());
            }
        }
        if current_word.len() >= 3 && !current_word.contains('_') {
            words.push(current_word);
        }
    }
    // Vertical
    for c in 0..5 {
        let mut current_word = String::new();
        for r in 0..5 {
            let tile = board.get(r, c).unwrap();
            if tile == Tile::Black {
                if current_word.len() >= 3 && !current_word.contains('_') {
                    words.push(current_word.clone());
                }
                current_word.clear();
            } else {
                current_word.push(tile.to_char());
            }
        }
        if current_word.len() >= 3 && !current_word.contains('_') {
            words.push(current_word);
        }
    }
    words
}

fn are_all_words_unique(board: &Board) -> bool {
    let words = get_all_words(board);
    let unique_words: HashSet<_> = words.iter().collect();
    words.len() == unique_words.len()
}

fn is_solvable(board: &Board, dict: &Dict) -> Result<bool, ErrorSolve> {
    // Horizontal
    for r in 0..5 {
        let mut c = 0;
        while c < 5 {
            if board.get(r, c) != Some(Tile::Black) {
                let mut len = 0;
                let mut current_word_tiles = Vec::new();
                while c + len < 5 && board.get(r, c + len) != Some(Tile::Black) {
                    current_word_tiles.push(board.get(r, c + len).unwrap());
                    len += 1;
                }
                if current_word_tiles.len() >= 3 {
                    let word = Word::new(current_word_tiles);
                    if find_matches(dict, &word)?.is_empty() {
                        return Ok(false);
                    }
                }
                c += len.max(1);
            } else {
                c += 1;
            }
        }
    }

    // Vertical
    for c in 0..5 {
        let mut r = 0;
        while r < 5 {
            if board.get(r, c) != Some(Tile::Black) {
                let mut len = 0;
                let mut current_word_tiles = Vec::new();
                while r + len < 5 && board.get(r + len, c) != Some(Tile::Black) {
                    current_word_tiles.push(board.get(r + len, c).unwrap());
                    len += 1;
                }
                if current_word_tiles.len() >= 3 {
                    let word = Word::new(current_word_tiles);
                    if find_matches(dict, &word)?.is_empty() {
                        return Ok(false);
                    }
                }
                r += len.max(1);
            } else {
                r += 1;
            }
        }
    }
    Ok(true)
}
