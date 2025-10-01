use std::{fs::read_to_string, time::Instant};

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
const DIRECTIONS: [(isize, isize); 8] = generate_directions();
const COMBS: usize = 3 * 3 - 1;
const fn generate_directions() -> [(isize, isize); COMBS] {
    let mut directions = [(-10_isize, -10_isize); COMBS];
    let numbers = [-1, 0, 1];
    let mut dirs_cnt = 0;
    let mut row_cnt = 0;
    let mut col_cnt = 0;
    let numbers_len = numbers.len();
    while row_cnt < numbers_len {
        let row = numbers[row_cnt];
        while col_cnt < numbers_len {
            let col = numbers[col_cnt];
            if row != 0 || col != 0 {
                directions[dirs_cnt] = (row, col);
                dirs_cnt += 1;
            }
            col_cnt += 1;
        }
        col_cnt = 0;
        row_cnt += 1;
    }
    directions
}

pub fn solve() -> DaySolution<u32, u32> {
    let input = Grid::parse_input("inputs2024/input4.txt");
    let start = Instant::now();
    let sol1 = input.part1();
    let end = Instant::now();
    let duration1 = end - start;

    let start = Instant::now();
    let sol2 = input.part2();
    let end = Instant::now();
    let duration2 = end - start;

    // dbg!(Grid::from_example().part2());

    DaySolution::new("4".into())
        .set_part1(sol1)
        .set_part1_duration(duration1)
        .set_part2(sol2)
        .set_part2_duration(duration2)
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
    #[allow(unused)]
    fn shift_col_gigachad(self, n: isize) -> Option<Index> {
        Some(Self {
            col: self.col.checked_add_signed(n)?,
            ..self
        })
    }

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

    fn new() -> Self {
        Self { row: 0, col: 0 }
    }
}

impl Grid {
    fn get(&self, idx: Index) -> Option<char> {
        self.grid
            .get(idx.row)
            .and_then(|line| line.get(idx.col))
            .copied()
    }
    pub fn from_example() -> Self {
        let grid = EXAMPLE_INPUT
            .lines()
            .map(|f| f.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        Self { grid }
    }
    pub fn parse_input(input_path: &str) -> Self {
        let grid = read_to_string(input_path)
            .unwrap()
            .lines()
            .map(|f| f.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        Self { grid }
    }

    pub fn part1(&self) -> u32 {
        self.grid
            .iter()
            .enumerate()
            .flat_map(|(row, line)| {
                line.iter().enumerate().filter_map(move |(col, lett)| {
                    if *lett == 'X' {
                        let pos = Index { row, col };

                        Some(self.count_xmas(&pos))
                    }else {
                        None
                    }
                })
            })
            .sum::<u32>()
    }

    pub fn part2(&self) -> u32 {
        self.grid
            .iter()
            .enumerate()
            .map(|(row, line)| {
                (
                    row,
                    line.iter().enumerate().filter(|(_col, lett)| **lett == 'A'),
                )
            })
            .flat_map(|(row, line)| {
                line.map(move |(col, lett)| {
                    // dbg!(lett);
                    let pos = Index { row, col };

                    // dbg!(k);
                    self.count_mas(&pos)
                })
            })
            .sum::<u32>()
    }
    fn count_mas(&self, position: &Index) -> u32 {
        // dbg!(position);
        let mut counts = 0;
        let top_left = position.shift_col(-1).and_then(|x| x.shift_row(-1));
        let down_left = position.shift_col(-1).and_then(|x| x.shift_row(1));
        let top_right = position.shift_col(1).and_then(|x| x.shift_row(-1));
        let down_right = position.shift_col(1).and_then(|x| x.shift_row(1));

        if let Some(top_left_idx) = top_left
            && let Some(top_left) = self.get(top_left_idx)
            && let Some(down_right_idx) = down_right
            && let Some(down_right) = self.get(down_right_idx)
            && (matches!((top_left, down_right), ('M', 'S'))
                || matches!((top_left, down_right), ('S', 'M')))
            && let Some(top_right_idx) = top_right
            && let Some(top_right) = self.get(top_right_idx)
            && let Some(down_left_idx) = down_left
            && let Some(down_left) = self.get(down_left_idx)
            && (matches!((top_right, down_left), ('M', 'S'))
                || matches!((top_right, down_left), ('S', 'M')))
        {
            counts += 1;
        }

        counts
    }

    fn count_xmas(&self, position: &Index) -> u32 {
        let mut counts = 0;

        for dir in DIRECTIONS {
            counts += u32::from((1..4_u8).all(|steps| {
                let grid_pos = position
                    .shift_row(dir.0 * isize::from(steps))
                    .and_then(|x| x.shift_col(isize::from(steps) * dir.1));

                if let Some(idx) = grid_pos {
                    self.get(idx)
                        .is_some_and(|letter| letter == XMAS[steps as usize] as char)
                } else {
                    false
                }
            }));
        }
        counts
    }
}
