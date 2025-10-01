use std::fmt::Display;



#[derive(Debug)]
pub struct DaySolution<T, U> {
    day_number: u32,
    part1: Option<T>,
    part2: Option<U>,
}
pub enum Solution<T: Display>{
    Some(T),
    None(String)
}
impl<T:Display> Display for Solution<T>{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Solution::Some(sol) => write!(f,"{}",sol),
            Solution::None(miss) => write!(f, "{}", miss),
        }
    }
}

impl<U: Display,T: Display> Display for DaySolution<T,U>{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let p1 = {
            if let Some(sol) = &self.part1 {
                Solution::Some(sol)
            }else{
                Solution::None("Missing".to_string())
            }
        };
        let p2 = {
            if let Some(sol) = &self.part2 {
                Solution::Some(sol)
            }else{
                Solution::None("Missing".to_string())
            }
        };
        write!(f, "Day {}\n part1 sol.: {}\n part2 sol.: {}", self.day_number, p1, p2)
    }
}
impl<T, U> DaySolution<T, U> {
    pub fn new(day: u32) -> Self {
        Self {
            day_number: day,
            part1: None,
            part2: None,
        }
    }

    pub fn set_part1(mut self, part1: T) -> Self {
        self.part1 = Some(part1);
        self
    }

    pub fn set_part2(mut self, part2: U) -> Self {
        self.part2 = Some(part2);
        self
    }


}

pub trait Day {
    type ParsedInput;
    type Part1Sol;
    type Part2Sol;
    fn get_day_number(&self)-> u32;
    fn parse_input(&self) -> Self::ParsedInput;
    fn part1(&self) -> Self::Part1Sol;
    fn part2(&self) -> Self::Part2Sol;

    #[allow(unused)]
    fn solve(&self, day:u32) {
        let input = self.parse_input();
        let day_solution = DaySolution::new(day)
            .set_part1(self.part1())
            .set_part2(self.part2());

    }
}
