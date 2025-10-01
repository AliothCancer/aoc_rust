use std::fs::read_to_string;

const INPUT: &str = "MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX";

const XMAS: &[u8; 4] = b"XMAS";


const DIRECTIONS: [(isize, isize); 8] = [
    (-1, -1), // diagonale alto-sinistra
    (-1, 0),  // su
    (-1, 1),  // diagonale alto-destra
    (0, -1),  // sinistra
    (0, 1),   // destra
    (1, -1),  // diagonale basso-sinistra
    (1, 0),   // giù
    (1, 1),   // diagonale basso-destra
];

#[derive(Debug,Clone, Copy)]
struct Pos {
    col: usize,
    row: usize,
}

impl Pos {
    fn new(col: usize, row: usize) -> Self {
        Self { col, row }
    }
  
    fn step(&self, direction: &(isize, isize)) -> Option<Self> {
        let col = self.col.checked_add_signed(direction.0);
        let row = self.row.checked_add_signed(direction.1);
        match (col, row) {
            (Some(col), Some(row)) => Some(Self { col, row }),
            _ => None,
        }
    }
}

struct Grid {
    data: Vec<Vec<u8>>,
    rows: usize,
    cols: usize,
}

impl Grid {
    fn new(data: Vec<Vec<u8>>) -> Self {
        let cols = data[0].len();
        let rows = data.len();
        Self { data, rows, cols }
    }

    fn get(&self, pos: &Pos) -> Option<u8> {
        self.data.get(pos.row)?.get(pos.col).copied()
    }

    fn check_word_in_direction(&self, start_pos: &Pos, direction: &(isize, isize), word: &[u8]) -> bool {
        let mut current_pos = *start_pos;
        
        for &expected_char in word {
            if let Some(actual_char) = self.get(&current_pos) {
                if actual_char != expected_char {
                    return false;
                }
            } else {
                return false; // Fuori dai bounds
            }
            
            // Muovi alla prossima posizione (tranne per l'ultimo carattere)
            if let Some(next_pos) = current_pos.step(direction) {
                current_pos = next_pos;
            } else if expected_char != *word.last().unwrap() {
                return false; // Non siamo all'ultimo carattere ma non possiamo muoverci
            }
        }
        true
    }
}

fn main() {
    println!("{INPUT}");
    let input = read_to_string("input.txt").unwrap();
    let input = input
        .trim()
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .collect::<Vec<_>>();
    let grid = Grid::new(input);

    let mut counter = 0;

    // Itera su ogni posizione della griglia
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            let pos = Pos::new(col, row);
            
            // Per ogni direzione, controlla se troviamo XMAS o SAMX
            for direction in &DIRECTIONS {
                if grid.check_word_in_direction(&pos, direction, XMAS) {
                    counter += 1;
                    println!("Trovato XMAS a ({}, {}) in direzione {:?}", col, row, direction);
                }
            }
        }
    }
    
    println!("Total occurrences: {counter}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_horizontal() {
        let data = vec![b"XMAS".to_vec()];
        let grid = Grid::new(data);
        let pos = Pos::new(0, 0);
        
        assert!(grid.check_word_in_direction(&pos, &(0, 1), XMAS));
    }

    #[test]
    fn test_simple_vertical() {
        let data = vec![
            b"X".to_vec(),
            b"M".to_vec(),
            b"A".to_vec(),
            b"S".to_vec(),
        ];
        let grid = Grid::new(data);
        let pos = Pos::new(0, 0);
        
        assert!(grid.check_word_in_direction(&pos, &(1, 0), XMAS));
    }

    #[test]
    fn test_diagonal() {
        let data = vec![
            b"X...".to_vec(),
            b".M..".to_vec(),
            b"..A.".to_vec(),
            b"...S".to_vec(),
        ];
        let grid = Grid::new(data);
        let pos = Pos::new(0, 0);
        
        assert!(grid.check_word_in_direction(&pos, &(1, 1), XMAS));
    }


    #[test]
    fn test_example_input() {
        let input = INPUT
            .trim()
            .lines()
            .map(|line| line.as_bytes().to_vec())
            .collect::<Vec<_>>();
        let grid = Grid::new(input);

        let mut counter = 0;
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let pos = Pos::new(col, row);
                for direction in &DIRECTIONS {
                    if grid.check_word_in_direction(&pos, direction, XMAS) {
                        counter += 1;
                    }
                }
            }
        }
        
        // Il risultato dovrebbe essere 18 per questo input
        assert_eq!(counter, 18);
    }
}