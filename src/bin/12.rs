use itertools::Itertools;

advent_of_code::solution!(12);

#[derive(Debug, Default, Clone)]
pub struct Registers {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
}

#[derive(Debug, Clone)]
pub enum Instruction {
    CopyValue { val: i32, dest: String },
    CopyRegister { register: String, dest: String },
    Increment(String),
    Decrement(String),
    JumpNonZero { register: String, amount: i32 },
}

pub fn parse_input(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .lines()
        .map(|instr| {
            let (cmd, rest) = instr.split_once(" ").unwrap();
            match cmd {
                "cpy" => {
                    let (src, dest) = rest.split_once(" ").unwrap();
                    if let Ok(val) = src.parse::<i32>() {
                        Instruction::CopyValue {
                            val,
                            dest: dest.to_owned(),
                        }
                    } else {
                        Instruction::CopyRegister {
                            register: src.to_owned(),
                            dest: dest.to_owned(),
                        }
                    }
                }
                "inc" => Instruction::Increment(rest.to_owned()),
                "dec" => Instruction::Decrement(rest.to_owned()),
                "jnz" => {
                    //
                    let (register, amount) = rest.split_once(" ").unwrap();
                    Instruction::JumpNonZero {
                        register: register.to_owned(),
                        amount: amount.parse::<i32>().unwrap(),
                    }
                }
                _ => unreachable!(),
            }
        })
        .collect_vec()
}

impl Registers {
    pub fn process(&mut self, instrs: Vec<Instruction>) {
        let mut n = 0usize;
        loop {
            match &instrs[n] {
                Instruction::CopyValue { val, dest } => match dest.as_str() {
                    "a" => self.a = *val,
                    "b" => self.b = *val,
                    "c" => self.c = *val,
                    "d" => self.d = *val,
                    _ => unreachable!(),
                },
                Instruction::CopyRegister { register, dest } => {
                    let val = match register.as_str() {
                        "a" => self.a,
                        "b" => self.b,
                        "c" => self.c,
                        "d" => self.d,
                        _ => unreachable!(),
                    };
                    match dest.as_str() {
                        "a" => self.a = val,
                        "b" => self.b = val,
                        "c" => self.c = val,
                        "d" => self.d = val,
                        _ => unreachable!(),
                    }
                }
                Instruction::Increment(reg) => match reg.as_str() {
                    "a" => self.a += 1,
                    "b" => self.b += 1,
                    "c" => self.c += 1,
                    "d" => self.d += 1,
                    _ => unreachable!(),
                },
                Instruction::Decrement(reg) => match reg.as_str() {
                    "a" => self.a -= 1,
                    "b" => self.b -= 1,
                    "c" => self.c -= 1,
                    "d" => self.d -= 1,
                    _ => unreachable!(),
                },
                Instruction::JumpNonZero { register, amount } => {
                    let should_jump = match register.as_str() {
                        "a" => self.a != 0,
                        "b" => self.b != 0,
                        "c" => self.c != 0,
                        "d" => self.d != 0,
                        val => val.parse::<i32>().unwrap() != 0,
                    };
                    if should_jump {
                        // subtract an extra 1 so we can just blindly increment the positional counter after each instruction
                        n += (amount - 1) as usize;
                    }
                }
            }
            n += 1;
            if n >= instrs.len() {
                break;
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut registers = Registers::default();
    let instrs = parse_input(input);
    registers.process(instrs);
    Some(registers.a as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut registers = Registers::default();
    registers.c = 1;
    let instrs = parse_input(input);
    registers.process(instrs);
    Some(registers.a as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(42));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
