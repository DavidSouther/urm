#[derive(Clone)]
pub enum Instruction {
    Zero(usize),
    Successor(usize),
    Transfer(usize, usize), // Source, Destination
    Jump(usize, usize, usize),
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Zero(r) => write!(f, "J({})", *r+1)?,
            Instruction::Successor(r) => write!(f, "S({})", *r+1)?,
            Instruction::Transfer(s, r) => write!(f, "T({}, {})", *s+1, *r+1)?,
            Instruction::Jump(a, b, d) => write!(f, "J({}, {}, {})", *a+1, *b+1, *d+1)?,
        };
        Ok(())
    }
}

#[macro_export]
macro_rules! URM {
    (@parse [ $($inner:tt)* ], ) => {vec![$($inner)*]};

    (@parse [ $($acc:tt)* ], Z($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Zero($r), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], S($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Successor(($r)-1), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], T($s:literal, $r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Transfer(($s)-1, ($r)-1), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], J($a:literal, $b:literal, $d:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Jump(($a)-1, ($b)-1, ($d)-1), ], $($tail)*)
    };

    ($($toks:tt)* ) => { URM!(@parse [], $($toks)*) };
}

#[derive(Clone)]
pub struct TraceFrame {
    registers: Vec<u64>,
    program_counter: usize,
}

impl TraceFrame {
    fn get(&self, r: usize) -> u64 {
        *self.registers.get(r).unwrap_or(&0)
    }

    fn set(&mut self, r: usize, v: u64) {
        if self.registers.len() <= r {
            let needed = (r - self.registers.len()) + 1;
            self.registers.extend((0..needed).map(|_| 0));
        }
        self.registers[r] = v;
    }
}

pub struct Machine {
    input: Vec<u64>,
    program_counter: usize,
    halted: bool,
    instructions: Vec<Instruction>,
    trace: Vec<TraceFrame>,
    max_iterations: usize,
}

impl Machine {
    pub fn new(instructions: Vec<Instruction>, input: Vec<u64>) -> Self {
        Self {
            input,
            trace: vec![],
            halted: false,
            instructions,
            program_counter: 0,
            max_iterations: 1_000_000
        }
    }

    fn current(&self) -> &TraceFrame {
        self.trace.last().unwrap()
    }

    pub fn halted(&self) -> bool {
        self.halted
    }

    pub fn highest(&self) -> usize {
        self.current().registers.len()
    }

    pub fn program_counter(&self) -> usize {
        self.program_counter
    }

    pub fn steps(&self) -> usize {
        self.trace.len()
    }

    pub fn registers(&self) -> &Vec<u64> {
        &self.current().registers
    }

    pub fn out(&self) -> u64 {
        self.current().registers[0]
    }

    pub fn max_iterations(&mut self) -> usize {
        self.max_iterations
    }

    pub fn set_max_iterations(&mut self, max_iterations: usize) {
        self.max_iterations = max_iterations;
    }

    pub fn step(&mut self) {
        if self.halted() {
            return;
        }
        let Some(instruction) = self.instructions.get(self.program_counter) else {
            self.halted = true;
            return;
        };
        let mut next = match self.trace.last() {
            Some(frame) => frame.clone(),
            None => TraceFrame {
                registers: self.input.clone(),
                program_counter: 0,
            },
        };
        next.program_counter = self.program_counter;
        self.program_counter += 1;
        match instruction {
            Instruction::Zero(r) => next.set(*r, 0),
            Instruction::Successor(r) => next.set(*r, next.get(*r) + 1),
            Instruction::Transfer(s, r) => next.set(*r, next.get(*s)),
            Instruction::Jump(a, b, j) => {
                if next.get(*a) == next.get(*b) {
                    self.program_counter = *j;
                }
            }
        }
        self.trace.push(next);
    }

    pub fn run(&mut self) {
        while !self.halted() && self.trace.len() < self.max_iterations {
            self.step();
        }
    }
}

impl std::fmt::Display for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PC\t")?;
        for r in 0..self.highest() {
            write!(f, " {} |", r + 1)?;
        }
        writeln!(f)?;
        for (step, frame) in self.trace.iter().enumerate() {
            write!(
                f,
                "{step} {}: {} ",
                frame.program_counter, self.instructions[frame.program_counter]
            )?;
            for r in &frame.registers {
                write!(f, "[{}]", *r)?;
            }
            write!(f, "...")?;
            writeln!(f)?;
        }
        if self.halted {
            writeln!(f, "HALTED")?;
        } else {
            writeln!(f, "!! NOT HALTED !!")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::{Instruction, Machine};

    fn example_2_1() -> Vec<Instruction> {
        URM!(
            J(1, 2, 6)
            S(2) S(3)
            J(1, 2, 6)
            J(1, 1, 2)
            T(3, 1)
        )
    }

    #[test]
    fn excercise_2_1() {
        let mut machine = Machine::new(example_2_1(), vec![9, 7]);
        machine.run();
        assert_eq!(machine.steps(), 9);
        assert_eq!(machine.out(), 2);
        print!("{machine}");
    }

    #[test]
    fn excercise_2_2() {
        let mut machine = Machine::new(example_2_1(), vec![8, 4, 2]);
        machine.run();
        assert_eq!(machine.steps(), 17);
        assert_eq!(machine.out(), 6);
        print!("{machine}");
    }

    #[test]
    fn excercise_2_3() {
        let mut machine = Machine::new(example_2_1(), vec![2, 3]);
        machine.run();
        assert!(!machine.halted);
        print!("{machine}");
    }
}
