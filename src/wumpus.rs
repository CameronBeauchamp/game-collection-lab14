//! Hunt the Wumpus: a 20-room cave stored as a table, with two pits, two bat rooms, and one Wumpus.

use crate::input::{read_int, read_line_trimmed};
use rand::RngExt;
use std::io::{self, Write};

// Provided for Lab 14. The new cave has 20 rooms.
const ROOM_COUNT: u32 = 20;
const ARROWS: u32 = 5;

// Exits of each room of the new cave. Room r is stored at index r - 1.
const CAVE: [[u32; 3]; 20] = [
    [2, 5, 8],
    [1, 3, 10],
    [2, 4, 12],
    [3, 5, 14],
    [1, 4, 6],
    [5, 7, 15],
    [6, 8, 17],
    [1, 7, 9],
    [8, 10, 18],
    [2, 9, 11],
    [10, 12, 19],
    [3, 11, 13],
    [12, 14, 20],
    [4, 13, 15],
    [6, 14, 16],
    [15, 17, 20],
    [7, 16, 18],
    [9, 17, 19],
    [11, 18, 20],
    [13, 16, 19],
];

/// Returns `true` if `target` appears anywhere in `values`.
///
/// # Parameters
/// - `values`: Slice of room numbers to search recursively.
/// - `target`: Room number to look for.
///
/// # Returns
/// `true` if `target` is in `values`, or `false` if `values` is empty or `target` is absent.
///
/// # Preconditions
/// None; handles empty slices safely.
pub fn contains(values: &[u32], target: u32) -> bool {
    if values.is_empty() {
        false
    } else if values[0] == target {
        true
    } else {
        contains(&values[1..], target)
    }
}

/// Reports whether every element in `values` is unique.
///
/// # Parameters
/// - `values`: Slice of `u32` room numbers to check for duplicates.
///
/// # Returns
/// `true` if no number appears more than once in `values` (including empty or
/// single-element slices), or `false` if any duplicate exists.
///
/// # Preconditions
/// None; valid for any slice of `u32` values.
pub fn all_distinct(values: &[u32]) -> bool {
    match values {
        [] | [_] => true,
        [first, rest @ ..] => !contains(rest, *first) && all_distinct(rest),
    }
}

/// Returns the three neighboring rooms connected to `room` in the 20-room cave.
///
/// # Parameters
/// - `room`: 1-based room number (`1..=20`).
///
/// # Returns
/// A 3-element array `[u32; 3]` containing the three exit room numbers.
///
/// # Preconditions
/// `room` must be between `1` and `ROOM_COUNT` (`20`), inclusive.
pub fn exits(room: u32) -> [u32; 3] {
    CAVE[(room - 1) as usize]
}

/// Reports whether `target` is directly reachable from `room`.
///
/// # Parameters
/// - `room`: Current 1-based room number (`1..=ROOM_COUNT`).
/// - `target`: Destination room number to check against `room`'s exits.
///
/// # Returns
/// `true` if `target` is one of `room`'s three exits, or `false` otherwise.
///
/// # Preconditions
/// `room` must be between `1` and `ROOM_COUNT` (`20`), inclusive.
pub fn is_exit(room: u32, target: u32) -> bool {
    contains(&exits(room), target)
}

/// Prints sensory warnings for hazards in rooms adjacent to `room`.
///
/// Each warning prints at most once even if multiple neighboring rooms contain
/// the same hazard type.
///
/// # Parameters
/// - `room`: Current 1-based room number (`1..=ROOM_COUNT`).
/// - `pits`: Slice of room numbers containing bottomless pits.
/// - `bats`: Slice of room numbers containing giant bats.
/// - `wumpus`: Room number occupied by the Wumpus.
///
/// # Returns
/// None (`()`); prints applicable warnings to standard output.
///
/// # Preconditions
/// `room` must be between `1` and `ROOM_COUNT` (`20`), inclusive.
pub fn print_warnings(room: u32, pits: &[u32], bats: &[u32], wumpus: u32) {
    let mut has_pit = false;
    let mut has_bats = false;
    let mut has_wumpus = false;

    for exit in exits(room) {
        if contains(pits, exit) {
            has_pit = true;
        }
        if contains(bats, exit) {
            has_bats = true;
        }
        if exit == wumpus {
            has_wumpus = true;
        }
    }

    if has_pit {
        println!("You feel a draft.");
    }
    if has_bats {
        println!("You hear rustling.");
    }
    if has_wumpus {
        println!("You smell a Wumpus.");
    }
}

/// Randomly places the player, two pits, two bat colonies, and the Wumpus in
/// six distinct rooms across the cave.
///
/// # Parameters
/// None.
///
/// # Returns
/// A tuple `(player, pits, bats, wumpus)` where `player` and `wumpus` are
/// single room numbers (`1..=ROOM_COUNT`) and `pits` and `bats` are each
/// two-element arrays `[u32; 2]` of unique rooms.
///
/// # Preconditions
/// `ROOM_COUNT` must be at least `6` so six distinct rooms exist.
pub fn place_hazards() -> (u32, [u32; 2], [u32; 2], u32) {
    let mut rng = rand::rng();
    loop {
        let player = rng.random_range(1..=ROOM_COUNT);
        let pit_a = rng.random_range(1..=ROOM_COUNT);
        let pit_b = rng.random_range(1..=ROOM_COUNT);
        let bat_a = rng.random_range(1..=ROOM_COUNT);
        let bat_b = rng.random_range(1..=ROOM_COUNT);
        let wumpus = rng.random_range(1..=ROOM_COUNT);
        if all_distinct(&[player, pit_a, pit_b, bat_a, bat_b, wumpus]) {
            return (player, [pit_a, pit_b], [bat_a, bat_b], wumpus);
        }
    }
}

pub fn shoot(target: u32, wumpus: u32) -> bool {
    target == wumpus
}

pub fn bat_destination() -> u32 {
    rand::rng().random_range(1..=ROOM_COUNT)
}

/// With probability 3/4 the Wumpus moves to a random exit; otherwise it stays.
pub fn wake_wumpus(wumpus: u32) -> u32 {
    let mut rng = rand::rng();
    if rng.random_range(0..4) < 3 {
        let [a, b, c] = exits(wumpus);
        match rng.random_range(0..3) {
            0 => a,
            1 => b,
            _ => c,
        }
    } else {
        wumpus
    }
}

fn read_exit(room: u32, prompt: &str) -> u32 {
    loop {
        let target = read_int(prompt, 1, ROOM_COUNT);

        if is_exit(room, target) {
            return target;
        }
        println!("That is not an exit.");
    }
}
/// Runs an interactive Hunt the Wumpus session in the 20-room cave.
///
/// Places the player, hazards, and Wumpus in distinct rooms, prints sensory
/// warnings on each turn, and loops until the player wins or loses.
///
/// # Parameters
/// None.
///
/// # Returns
/// None (`()`).
///
/// # Preconditions
/// Standard input and output must be available for interactive turn prompts.

pub fn play() {
    let (mut player, pits, bats, mut wumpus) = place_hazards();

    let mut arrows = ARROWS;
    println!("You enter the cave with {arrows} arrows.");
    loop {
        println!();
        let [a, b, c] = exits(player);
        println!("You are in room {player}. Exits: {a}, {b}, {c}.");
        print_warnings(player, &pits, &bats, wumpus);

        print!("Move or shoot (m/s)? ");
        io::stdout().flush().expect("failed to flush output");
        let action = read_line_trimmed().to_ascii_lowercase();
        if action == "m" {
            player = read_exit(player, "Move to room: ");
            if contains(&bats, player) {
                println!("Bats carry you away!");
                player = bat_destination();
            }
            if contains(&pits, player) {
                println!("You fell into a pit. You lose.");
                return;
            }
            if player == wumpus {
                println!("The Wumpus ate you. You lose.");
                return;
            }
        } else if action == "s" {
            let target = read_exit(player, "Shoot into room: ");
            if shoot(target, wumpus) {
                println!("You hit the Wumpus. You win.");
                return;
            }
            arrows -= 1;
            println!("You missed. Arrows left: {arrows}.");
            if arrows == 0 {
                println!("You are out of arrows. You lose.");
                return;
            }
            wumpus = wake_wumpus(wumpus);
            if wumpus == player {
                println!("The Wumpus found you. You lose.");
                return;
            }
        } else {
            println!("Enter m or s.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The exits of a room as a list of three. `.into()` accepts the old tuple and the new
    // array, so the supplied tests compile before and after you change `exits`.
    fn exits_of(room: u32) -> [u32; 3] {
        exits(room).into()
    }

    // Supplied by the instructor. They fail until `exits` reads the 20-room cave.
    #[test]
    fn cave_exits_in_range() {
        for room in 1..=ROOM_COUNT {
            for exit in exits_of(room) {
                assert!(exit >= 1 && exit <= ROOM_COUNT);
            }
        }
    }

    #[test]
    fn cave_is_symmetric() {
        for a in 1..=ROOM_COUNT {
            for b in exits_of(a) {
                assert!(
                    exits_of(b).contains(&a),
                    "room {b} does not lead back to room {a}"
                );
            }
        }
    }

    #[test]
    fn hazards_are_distinct() {
        for _ in 0..200 {
            let (player, [pit_a, pit_b], [bat_a, bat_b], wumpus) = place_hazards();
            for room in [player, pit_a, pit_b, bat_a, bat_b, wumpus] {
                assert!((1..=ROOM_COUNT).contains(&room));
            }
            assert!(all_distinct(&[player, pit_a, pit_b, bat_a, bat_b, wumpus]));
        }
    }

    #[test]
    fn contains_checks_empty_end_and_missing_targets() {
        assert!(!contains(&[], 5));
        assert!(contains(&[2, 5, 8], 8));
        assert!(!contains(&[2, 5, 8], 7));
    }

    #[test]
    fn all_distinct_checks_empty_single_unique_and_end_repeat() {
        assert!(all_distinct(&[]));
        assert!(all_distinct(&[7]));
        assert!(all_distinct(&[1, 2, 3, 4, 5]));
        assert!(!all_distinct(&[1, 2, 3, 4, 5, 1]));
    }

    #[test]
    fn exits_returns_known_neighbors_for_room_one() {
        assert_eq!(exits_of(1), [2, 5, 8]);
    }
}
