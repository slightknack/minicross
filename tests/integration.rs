use minicross::board::Tile;
use minicross::dict::{Dict, load_dict};
use minicross::parse::parse_puzzle;
use minicross::solver::solve;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn test_parse_real_puzzle_files() {
    let days = [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ];

    for (i, day) in days.iter().enumerate() {
        let path = format!("assets/{}-{}.txt", i, day);
        let result = parse_puzzle(&path);
        assert!(
            result.is_ok(),
            "Failed to parse {}: {:?}",
            path,
            result.err()
        );

        let board = result.unwrap();
        // Verify it's a 5x5 board by checking we can access all positions
        for row in 0..5 {
            for col in 0..5 {
                assert!(board.get(row, col).is_some());
            }
        }
    }
}

#[test]
fn test_solver_integration_with_timeout() {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let days = [
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
            "sunday",
        ];

        let dict = load_dict("assets/words.txt").expect("Failed to load dictionary");

        for (i, day) in days.iter().enumerate() {
            let path = format!("assets/{}-{}.txt", i, day);
            let parsed_board = parse_puzzle(&path).expect("Failed to parse puzzle");
            let solved_board = solve(&parsed_board, &dict).expect("Failed to solve puzzle");

            // Check that there are no blank tiles in the solved board
            for row in 0..5 {
                for col in 0..5 {
                    let solved_tile = solved_board.get(row, col).unwrap();
                    assert_ne!(
                        solved_tile,
                        Tile::Blank,
                        "Solved board should have no blank tiles at ({}, {})",
                        row,
                        col
                    );
                }
            }

            // Check that all black tiles are in the same place
            for row in 0..5 {
                for col in 0..5 {
                    let original_tile = parsed_board.get(row, col).unwrap();
                    let solved_tile = solved_board.get(row, col).unwrap();

                    if original_tile == Tile::Black {
                        assert_eq!(
                            solved_tile,
                            Tile::Black,
                            "Black tile at ({}, {}) should remain black",
                            row,
                            col
                        );
                    }
                }
            }
            validate_all_words_in_dict(&solved_board, &dict, day);
        }
        tx.send(()).unwrap();
    });

    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(_) => {
            handle.join().unwrap();
        }
        Err(_) => {
            panic!("Test timed out after 5 seconds");
        }
    }
}

fn validate_all_words_in_dict(board: &minicross::board::Board, dict: &Dict, day: &str) {
    // Horizontal
    for r in 0..5 {
        let mut current_word_tiles = Vec::new();
        for c in 0..5 {
            let tile = board.get(r, c).unwrap();
            if tile == Tile::Black {
                if current_word_tiles.len() >= 3 {
                    validate_word_in_dict(dict, &current_word_tiles, day, "horizontal", r, c);
                }
                current_word_tiles.clear();
            } else {
                current_word_tiles.push(tile);
            }
        }
        if current_word_tiles.len() >= 3 {
            validate_word_in_dict(dict, &current_word_tiles, day, "horizontal", r, 5);
        }
    }
    // Vertical
    for c in 0..5 {
        let mut current_word_tiles = Vec::new();
        for r in 0..5 {
            let tile = board.get(r, c).unwrap();
            if tile == Tile::Black {
                if current_word_tiles.len() >= 3 {
                    validate_word_in_dict(dict, &current_word_tiles, day, "vertical", r, c);
                }
                current_word_tiles.clear();
            } else {
                current_word_tiles.push(tile);
            }
        }
        if current_word_tiles.len() >= 3 {
            validate_word_in_dict(dict, &current_word_tiles, day, "vertical", 5, c);
        }
    }
}

fn validate_word_in_dict(
    dict: &Dict,
    tiles: &[Tile],
    day: &str,
    direction: &str,
    pos1: usize,
    pos2: usize,
) {
    let word: String = tiles.iter().map(|t| t.to_char()).collect();
    assert!(
        dict.contains(&word),
        "Invalid word '{}' found in {} {} puzzle at position ({}, {})",
        word,
        day,
        direction,
        pos1,
        pos2
    );
}
