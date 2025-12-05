use anyhow::{Result, Context};

#[macro_use]
extern crate simple_log;

#[derive(Debug)]
pub struct Input {
    rotations: Vec<Rotation>
}

#[derive(Debug)]
pub enum Rotation {
    Left(u16),
    Right(u16)
}

mod parse {
    use aoc_parse::{parser, prelude::*};
    use anyhow::{Result, Context};
    use std::fs::read_to_string;
    use crate::{Input, Rotation};

    pub fn parse_input(filename: &str) -> Result<Input> {
        let parser = parser!(lines({
            "L" s:u16 => Rotation::Left(s),
            "R" s:u16 => Rotation::Right(s)
        }));

        let raw_data = read_to_string(filename)?;
        let rotations = parser.parse(&raw_data).context("parse error")?;

        Ok(Input {
            rotations
        })
    }
}

fn rotate(position: u8, rotation: &Rotation) -> u8 {
    let signed = match rotation {
        Rotation::Left(n) => position as i16 - ((*n as i16) % 100),
        Rotation::Right(n) => position as i16 + ((*n as i16) % 100)
    };

    if signed < 0 {
        (100 + signed) as u8
    } else if signed > 99 {
        (signed - 100) as u8
    } else {
        signed as u8
    }
}

fn solve_part_1(filename: &str) -> Result<u32> {
    let input = parse::parse_input(filename)?;
    let mut state: u8 = 50;
    let mut zeros = 0;

    for rotation in &input.rotations {
        let new_state = rotate(state, rotation);
        debug!("rotated state={} new_state={}", state, new_state);
        if new_state == 0 {
            zeros += 1;
        }
        state = new_state;
    }

    Ok(zeros)
}

fn solve_part_2(filename: &str) -> Result<u32> {
    let input = parse::parse_input(filename)?;
    debug!("{:?}", input);

    todo!()
}

fn main() -> Result<()> {
    simple_log::quick!("info");

    info!("Result part 1: {}", solve_part_1("src/day_01/input.txt")?);
    //info!("Result part 2: {}", solve_part_2("src/day_01/input.txt")?);
    Ok(())
}


#[cfg(test)]
mod tests {
    use ctor::ctor;
    use crate::{rotate, solve_part_1, solve_part_2, Rotation};

    #[ctor]
    fn init() {
        simple_log::quick!("debug");
    }

    #[test]
    fn solve_test_input_1() {
        let result = solve_part_1("src/day_01/test_input.txt").unwrap();
        assert_eq!(result, 3);
    }

    #[test]
    fn test_rotate() {
        assert_eq!(rotate(0, &Rotation::Right(10)), 10);
        assert_eq!(rotate(19, &Rotation::Left(19)), 0);
        assert_eq!(rotate(5, &Rotation::Left(10)), 95);
        assert_eq!(rotate(5, &Rotation::Left(110)), 95);
    }

    #[test]
    fn solve_test_input_2() {
        let result = solve_part_2("src/day_01/test_input.txt").unwrap();
        assert_eq!(result, 42);
    }
}