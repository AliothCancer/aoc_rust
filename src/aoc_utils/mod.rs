use std::{fmt::Display, time::Duration};



#[derive(Debug)]
pub struct DaySolution<T, U> {
    day_number: String,
    part1: Option<T>,
    part1_duration: Option<Duration>,
    part2: Option<U>,
    part2_duration: Option<Duration>,
}
pub enum Solution<T: Display>{
    Some(T),
    None(String)
}
impl<T:Display> Display for Solution<T>{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Solution::Some(sol) => write!(f,"{sol}"),
            Solution::None(miss) => write!(f, "{miss}"),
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
        write!(f, "\n\n~ ~ ## Day {} ## ~ ~\n- PART 1\n  solution: {}\n  time: {:?}\n\n- PART 2\n  solution: {}\n  time: {:?}", self.day_number, p1,self.part1_duration.unwrap_or_default(), p2, self.part2_duration.unwrap_or_default())
    }
}
impl<T, U> DaySolution<T, U> {
    #[must_use] 
    pub fn new(day: String) -> Self {
        Self {
            day_number: day,
            part1: None,
            part2: None,
            part1_duration: None,
            part2_duration: None,
        }
    }
    #[must_use]
    /// Sets the part1 of this [`DaySolution<T, U>`].
    pub fn set_part1(mut self, part1: T) -> Self {
        self.part1 = Some(part1);
        self
    }

    #[must_use]
    pub fn set_part2(mut self, part2: U) -> Self {
        self.part2 = Some(part2);
        self
    }
    #[must_use]
    pub fn set_part1_duration(mut self, part1_duration: Duration)-> Self {
        self.part1_duration = Some(part1_duration);
        self
    }
    #[must_use]
    pub fn set_part2_duration(mut self, part2_duration: Duration)-> Self {
        self.part2_duration = Some(part2_duration);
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
    fn solve(&self, day: String) {
        let input = self.parse_input();
        let day_solution = DaySolution::new(day)
            .set_part1(self.part1())
            .set_part2(self.part2());

    }
}
