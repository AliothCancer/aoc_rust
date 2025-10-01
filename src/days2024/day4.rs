use std::fs::read_to_string;

use crate::aoc_utils::DaySolution;



const EXAMPLE_INPUT: &str = "MMMSXXMASM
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


pub fn solve() -> DaySolution<u32,u32>{
    let grid = read_to_string("inputs2024/input4.txt")
        .unwrap()
        .lines()
        .map(|f| f.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let sol1 = Grid::parse_input(grid).part1();

    DaySolution::new(4)
        .set_part1(sol1)

}




pub struct Grid {
    grid: Vec<Vec<char>>,
    //cols: usize,
    //rows: usize,
}
#[derive(Debug, Clone, Copy)]
struct Index {
    row: usize,
    col: usize,
}
impl Index {
    fn shift_col(mut self, n: isize) -> Option<Index> {
        let new_col = self.col.checked_add_signed(n);
        if let Some(new_col) = new_col {
            self.col = new_col;
            Some(self)
        } else {
            None
        }
    }
    fn shift_row(mut self, n: isize) -> Option<Index> {
        let new_row = self.row.checked_add_signed(n);
        if let Some(new_row) = new_row {
            self.row = new_row;
            Some(self)
        } else {
            None
        }
    }
}

impl Grid {
    pub fn parse_input(grid: Vec<Vec<char>>) -> Self {
        Self { grid }
    }

    pub fn part1(&self) -> u32 {
        self
            .grid
            .iter()
            .enumerate()
            .map(|(row, line)| {
                (
                    row,
                    line.iter().enumerate().filter(|(_col, lett)| **lett == 'X'),
                )
            })
            .flat_map(|(row, line)| {
                line.map(move |(col, _lett)| {
                    let pos = Index { row, col };

                    self.count_xmas(&pos)
                })
            })
            .sum::<u32>()
        
    }

    fn count_xmas(&self, position: &Index) -> u32 {
        let mut counts = 0;
        let directions = (-1..=1)
            .flat_map(|row| (-1..=1).map(move |col| (row, col)))
            .filter(|x| x != &(0, 0))
            .collect::<Vec<_>>();

        for dir in directions.iter() {
            counts += match (1..4).all(|steps| {
                let grid_pos = position
                    .shift_row(steps * dir.0)
                    .and_then(|x| x.shift_col(steps * dir.1).or(None));

                if let Some(letter_pos) = grid_pos {
                    self.grid
                        .get(letter_pos.row)
                        .and_then(|line| {
                            line.get(letter_pos.col)
                                .map(|letter| *letter == XMAS[steps as usize] as char)
                                .or(Some(false))
                        })
                        .unwrap_or(false)
                } else {
                    false
                }
            }) {
                true => 1,
                false => 0,
            };
        }
        counts
    }
}
