use std::cmp::max;

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Unknown,
    Zero(usize),
    Successor(usize),
    Transfer(usize, usize), // Source, Destination
    Jump(usize, usize, usize),
}

impl Default for Instruction {
    fn default() -> Self {
        Instruction::Unknown
    }
}

impl Instruction {
    pub fn standardize(&mut self, s: usize) {
        match self {
            Instruction::Jump(m, n, q) if *q > s => *self = Instruction::Jump(*m, *n, s),
            _ => (),
        }
    }

    pub fn r#move(&mut self, s: usize) {
        match self {
            Instruction::Jump(m, n, q) => *self = Instruction::Jump(*m, *n, s + *q),
            _ => (),
        }
    }

    pub fn max(&self) -> usize {
        match self {
            Instruction::Unknown => 0,
            Instruction::Zero(n) => *n,
            Instruction::Successor(n) => *n,
            Instruction::Transfer(m, n) => max(*m, *n),
            Instruction::Jump(m, n, _) => max(*m, *n),
        }
    }
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Unknown => write!(f, "unknown")?,
            Instruction::Zero(r) => write!(f, "Z({})", *r)?,
            Instruction::Successor(r) => write!(f, "S({})", *r)?,
            Instruction::Transfer(s, r) => write!(f, "T({},{})", *s, *r)?,
            Instruction::Jump(a, b, d) => write!(f, "J({},{},{})", *a, *b, *d)?,
        };
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub struct Program {
    inputs: usize,
    offset: usize,
    instructions: Vec<Instruction>,
}

use std::fmt::Write;
impl std::fmt::Display for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut result = String::from("[");
        for i in &self.instructions {
            write!(result, "{i} ")?;
        }
        result.pop();
        result.push(']');
        write!(f, "{result}")
    }
}

impl From<Vec<Instruction>> for Program {
    fn from(value: Vec<Instruction>) -> Self {
        Self::new(1, 0, value)
    }
}

impl Program {
    pub fn new(inputs: usize, offset: usize, instructions: Vec<Instruction>) -> Self {
        Self {
            inputs,
            offset,
            instructions,
        }
    }

    pub fn instructions(&self) -> &Vec<Instruction> {
        &self.instructions
    }

    pub fn instruction(&self, i: usize) -> Option<&Instruction> {
        self.instructions.get(i - 1)
    }

    pub fn standardize(mut self) -> Program {
        let q = self.instructions.len();
        for inst in &mut self.instructions {
            inst.standardize(q);
        }
        self
    }

    pub fn concatenate(mut self, mut other: Program) -> Program {
        let q = self.instructions.len();
        for inst in &mut other.instructions {
            inst.r#move(q);
        }
        self.instructions.append(&mut other.instructions);
        self
    }

    pub fn call(self, destination: usize) -> Program {
        let l = self.offset;
        let mut other = Program {
            inputs: self.inputs,
            offset: l,
            instructions: vec![],
        };
        let v = self
            .instructions
            .iter()
            .map(Instruction::max)
            .max()
            .unwrap_or(self.instructions.len());
        for i in 0..self.inputs {
            other.instructions.push(Instruction::Transfer(l + i + 1, i + 1));
        }
        for i in self.inputs..v {
            other.instructions.push(Instruction::Zero(i + 1))
        }
        let other = other.standardize();
        let mut other = other.concatenate(self);
        other
            .instructions
            .push(Instruction::Transfer(1, destination));
        other
    }
}

#[derive(Clone)]
pub struct TraceFrame {
    registers: Vec<u64>,
}

impl TraceFrame {
    fn program_counter(&self) -> usize {
        self.get(0).try_into().unwrap()
    }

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

impl TraceFrame {
    fn step(&self) -> Self {
        let mut next = TraceFrame {
            registers: self.registers.clone(),
        };
        let pc = next.get(0);
        next.set(0, pc + 1);
        next
    }
}

pub struct Machine {
    halted: bool,
    program: Program,
    trace: Vec<TraceFrame>,
    max_iterations: usize,
}

impl Machine {
    pub fn new(program: Program, input: Vec<u64>) -> Self {
        let mut registers: Vec<u64> = vec![1]; // Instructions start at 1
        registers.extend(input.clone());

        Self {
            trace: vec![TraceFrame { registers }],
            halted: false,
            program,
            max_iterations: 1_000_000,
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
        self.registers()[0].try_into().unwrap()
    }

    pub fn steps(&self) -> usize {
        self.trace.len()
    }

    pub fn registers(&self) -> &Vec<u64> {
        &self.current().registers
    }

    pub fn out(&self) -> u64 {
        self.current().registers[1]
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
        let Some(instruction) = self.program.instruction(self.program_counter()) else {
            self.halted = true;
            return;
        };
        let mut next = match self.trace.last() {
            Some(frame) => frame.step(),
            None => panic!("Empty trace"),
        };
        match instruction {
            Instruction::Unknown => (),
            Instruction::Zero(r) => next.set(*r, 0),
            Instruction::Successor(r) => next.set(*r, next.get(*r) + 1),
            Instruction::Transfer(s, r) => next.set(*r, next.get(*s)),
            Instruction::Jump(a, b, j) => {
                if next.get(*a) == next.get(*b) {
                    next.set(0, (*j).try_into().unwrap());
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
        write!(f, "  S PC: I          ")?;
        for r in 1..self.highest() {
            write!(f, "[{}]", r)?;
        }
        writeln!(f)?;
        for (step, frame) in self.trace.iter().enumerate() {
            let pc = frame.program_counter();
            let instruction = self.program.instruction(pc);
            write!(
                f,
                "{step:3} {:2}: {:10} ",
                frame.program_counter(),
                match instruction {
                    Some(i) => format!("{i}"),
                    _ => format!("None"),
                }
            )?;
            for r in &frame.registers[1..] {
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
    use crate::{URM, machine::{Instruction, Machine, Program}};


    fn example_2_1() -> Program {
        Program {
            inputs: 1,
            offset: 0,
            instructions: URM!(
                J(1, 2, 6)
                S(2)
                S(3)
                J(1, 2, 6)
                J(1, 1, 2)
                T(3, 1)
            ),
        }
    }

    #[test]
    fn excercise_2_1() {
        let mut machine = Machine::new(example_2_1(), vec![9, 7]);
        machine.run();
        assert_eq!(machine.steps(), 10);
        assert_eq!(machine.out(), 2);
        print!("{machine}");
    }

    #[test]
    fn excercise_2_2() {
        let mut machine = Machine::new(example_2_1(), vec![8, 4, 2]);
        machine.run();
        assert_eq!(machine.steps(), 18);
        assert_eq!(machine.out(), 6);
        print!("{machine}");
    }

    #[test]
    fn call_copies_output_to_destination_using_one_based_registers() {
        let succ = Program::new(1, 0, vec![Instruction::Successor(1)]);
        let composed = succ.call(2);
        let mut machine = Machine::new(composed, vec![5]);
        machine.run();
        assert_eq!(machine.registers()[2], 6);
    }

    #[test]
    fn call_copies_input_from_offset_registers() {
        // offset=3: input lives at R4; preamble must Transfer(4,1) not Transfer(3,0).
        let succ = Program::new(1, 3, vec![Instruction::Successor(1)]);
        let composed = succ.call(5);
        // Arrange: R1=0, R2=0, R3=0, R4=7 (the actual input at offset+1).
        let mut machine = Machine::new(composed, vec![0, 0, 0, 7]);
        machine.run();
        assert_eq!(machine.registers()[5], 8);
    }

    #[test]
    fn excercise_2_3() {
        let mut machine = Machine::new(example_2_1(), vec![2, 3]);
        machine.max_iterations = 150;
        machine.run();
        assert!(!machine.halted);
        print!("{machine}");
    }
}
