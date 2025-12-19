use std::{fmt::Display, time::Instant};

pub struct AdventOfCode {
    day: u8,
    year: u16,
}

impl AdventOfCode {
    pub const fn new(day: u8, year: u16) -> Self {
        Self { day, year }
    }

    pub fn run<II, I, D, F, O>(&self, part: u8, input: II, decode: D, execute: F) -> O
    where
        D: FnOnce(II) -> I,
        O: Display + Clone,
        F: FnOnce(I) -> O,
    {
        let start_decode = Instant::now();
        let decoded = decode(input);
        let elapsed_decode = start_decode.elapsed();

        let start_execute = Instant::now();
        let result = execute(decoded);

        println!(
            // "Day {:02}, Year {}, Part {} - {} ({:?})",
            // self.day,
            // self.year,
            // part,
            // result.clone(),
            // start_execute.elapsed()
            "Day {:02}, Year {}, Part {} - {} (Decode: {:?}, Execute: {:?})",
            self.day,
            self.year,
            part,
            result.clone(),
            elapsed_decode,
            start_execute.elapsed()
        );

        result
    }
}
