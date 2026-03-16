use std::{
    cmp::max,
    ops::{Add, Deref, Mul, Sub},
};

#[derive(Clone, PartialEq)]
pub struct Number {
    value: Value,
    scale: usize,
    offset: i64,
}

impl std::fmt::Debug for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // f.debug_struct("Number").field("value", &self.value).field("scale", &self.scale).field("offset", &self.offset).finish()
        write!(f, "({} * {:?} + {})", self.scale, self.value, self.offset)
    }
}

impl Number {
    pub fn new(value: Value) -> Self {
        Self {
            value,
            scale: 1,
            offset: 0,
        }
    }
}

impl From<Number> for usize {
    fn from(value: Number) -> Self {
        (&value).into()
    }
}

impl From<&Number> for usize {
    fn from(value: &Number) -> Self {
        let scale = value.scale;
        let offset = value.offset;
        let value = &value.value;
        let base = usize::from(value);
        ((i64::try_from(base * scale).unwrap()) + offset)
            .try_into()
            .unwrap()
    }
}

impl From<Value> for Number {
    fn from(value: Value) -> Self {
        Self::new(value)
    }
}

impl Mul<Number> for usize {
    type Output = Number;

    fn mul(self, rhs: Number) -> Self::Output {
        Number {
            value: rhs.value,
            scale: self * rhs.scale,
            offset: rhs.offset,
        }
    }
}

impl Add<usize> for Number {
    type Output = Number;

    fn add(self, rhs: usize) -> Self::Output {
        Number {
            value: self.value,
            scale: self.scale,
            offset: self.offset + i64::try_from(rhs).unwrap(),
        }
    }
}

impl Sub<usize> for &Number {
    type Output = Number;

    fn sub(self, rhs: usize) -> Self::Output {
        Number {
            value: self.value.clone(),
            scale: self.scale,
            offset: self.offset - i64::try_from(rhs).unwrap(),
        }
    }
}

impl Sub<usize> for Number {
    type Output = Number;

    fn sub(self, rhs: usize) -> Self::Output {
        Number {
            value: self.value,
            scale: self.scale,
            offset: self.offset - i64::try_from(rhs).unwrap(),
        }
    }
}

impl Sub<usize> for Box<Number> {
    type Output = Box<Number>;

    fn sub(self, rhs: usize) -> Self::Output {
        let other = self;
        let other = other.deref() - rhs;
        Box::new(other)
    }
}

impl PartialEq<usize> for Number {
    fn eq(&self, other: &usize) -> bool {
        let self_usize = usize::from(self);
        self_usize == *other
    }
}

impl PartialEq<Number> for usize {
    fn eq(&self, other: &Number) -> bool {
        other == self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Unit(usize),
    Pi(Box<Number>, Box<Number>),
    Ksi(Box<Number>, Box<Number>, Box<Number>),
    Tau(Vec<Number>),
}

impl From<usize> for Value {
    fn from(value: usize) -> Self {
        Value::Unit(value)
    }
}

impl From<(usize,)> for Value {
    fn from(value: (usize,)) -> Self {
        Value::Unit(value.0)
    }
}

impl From<(usize, usize)> for Value {
    fn from(value: (usize, usize)) -> Self {
        Value::Pi(
            Box::new(Value::Unit(value.0).into()),
            Box::new(Value::Unit(value.1).into()),
        )
    }
}

impl From<(usize, usize, usize)> for Value {
    fn from((m, n, q): (usize, usize, usize)) -> Self {
        Value::Ksi(
            Box::new(Value::Unit(m).into()),
            Box::new(Value::Unit(n).into()),
            Box::new(Value::Unit(q).into()),
        )
    }
}

impl FromIterator<usize> for Value {
    fn from_iter<T: IntoIterator<Item = usize>>(iter: T) -> Self {
        Self::Tau(iter.into_iter().map(|u| Value::Unit(u).into()).collect())
    }
}

impl Into<Vec<usize>> for &Value {
    fn into(self) -> Vec<usize> {
        match self {
            Value::Unit(n) => vec![*n],
            Value::Pi(m, n) => vec![m.as_ref().into(), n.as_ref().into()],
            Value::Ksi(m, n, q) => vec![m.as_ref().into(), n.as_ref().into(), q.as_ref().into()],
            Value::Tau(nums) => nums.iter().map(|n| n.into()).collect(),
        }
    }
}

impl From<&Value> for usize {
    fn from(value: &Value) -> Self {
        match value {
            Value::Unit(n) => *n,
            Value::Pi(m, n) => {
                let m: usize = m.as_ref().into();
                let n: usize = n.as_ref().into();
                let exp = m.try_into().unwrap();
                2_usize.pow(exp) * (2 * n + 1) - 1
            }
            Value::Ksi(m, n, q) => (&Number::new(Value::Pi(
                Box::new(Value::Pi(m.clone() - 1, n.clone() - 1).into()),
                q.clone() - 1,
            )))
                .into(),
            Value::Tau(numbers) => {
                // (Sum_{i=1}^k 2^{(Sum_{j=1}^i a+j)+(i-1)})-1
                let mut sum = 0;
                let k = numbers.len().try_into().unwrap();
                let mut exp = 0;
                for i in 0..k {
                    let num: usize = (&numbers[i]).into();
                    exp += num;
                    sum += 2_usize.pow(exp.try_into().unwrap());
                    exp += 1;
                }
                sum - 1
            }
        }
    }
}

impl From<&Value> for (usize, usize) {
    fn from(value: &Value) -> Self {
        match value {
            Value::Unit(x) => {
                let y = f64::try_from(u32::try_from(*x + 1).unwrap()).unwrap();
                let m = y.log2().floor() as i32;
                let n = ((y / (2f64.powi(m))) - 1f64) * 0.5f64;
                let m = usize::try_from(m).unwrap();
                let n = usize::try_from(n.floor() as i32).unwrap();

                (m, n)
            }
            Value::Pi(m, n) => (m.as_ref().into(), n.as_ref().into()),
            Value::Ksi(_, _, _) => unimplemented!(),
            Value::Tau(numbers) => match numbers.len() {
                2 => ((&numbers[0]).into(), (&numbers[1]).into()),
                _ => unimplemented!(),
            },
        }
    }
}

impl From<&Value> for (usize, usize, usize) {
    fn from(value: &Value) -> Self {
        match value {
            Value::Unit(_) => {
                let (p1x, q): (usize, usize) = value.into();
                let (m, n): (usize, usize) = (&Value::Unit(p1x)).into();
                (m + 1, n + 1, q + 1)
            }
            Value::Pi(_, _) => unimplemented!(),
            Value::Ksi(m, n, q) => (m.as_ref().into(), n.as_ref().into(), q.as_ref().into()),
            Value::Tau(numbers) => match numbers.len() {
                3 => (
                    (&numbers[0]).into(),
                    (&numbers[1]).into(),
                    (&numbers[3]).into(),
                ),
                _ => unimplemented!(),
            },
        }
    }
}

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

    pub fn number(&self) -> Number {
        let (value, offset): (Value, i64) = match self {
            Instruction::Unknown => (0.into(), 0),
            Instruction::Zero(n) => ((*n - 1,).into(), 0),
            Instruction::Successor(n) => ((*n - 1,).into(), 1),
            Instruction::Transfer(m, n) => ((*m - 1, *n - 1).into(), 2),
            Instruction::Jump(m, n, q) => ((*m, *n, *q).into(), 3),
        };
        Number {
            value,
            scale: 4,
            offset,
        }
    }
}

impl From<Number> for Instruction {
    fn from(value: Number) -> Self {
        match value {
            Number {
                value,
                scale,
                offset,
            } if scale == 4 && offset < 4 => match offset {
                0 => Instruction::Zero(usize::from(&value) + 1),
                1 => Instruction::Successor(usize::from(&value) + 1),
                2 => {
                    let (m, n): (usize, usize) = (&value).into();
                    Instruction::Transfer(m + 1, n + 1)
                }
                3 => {
                    let (m, n, q): (usize, usize, usize) = (&value).into();
                    Instruction::Jump(m, n, q)
                }
                _ => unreachable!(),
            },
            _ => unreachable!(),
        }
    }
}

impl From<&usize> for Instruction {
    fn from(value: &usize) -> Self {
        let rem = value % 4;
        let value = value - rem;
        let value = value / 4;
        let number = Number {
            scale: 4,
            offset: rem.try_into().unwrap(),
            value: Value::Unit(value),
        };
        number.into()
    }
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Unknown => write!(f, "unknown")?,
            Instruction::Zero(r) => write!(f, "J({})", *r)?,
            Instruction::Successor(r) => write!(f, "S({})", *r)?,
            Instruction::Transfer(s, r) => write!(f, "T({}, {})", *s, *r)?,
            Instruction::Jump(a, b, d) => write!(f, "J({}, {}, {})", *a, *b, *d)?,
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

impl Program {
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
            other.instructions.push(Instruction::Transfer(l + i, i));
        }
        for i in self.inputs..v {
            other.instructions.push(Instruction::Zero(i))
        }
        let other = other.standardize();
        let mut other = other.concatenate(self);
        other
            .instructions
            .push(Instruction::Transfer(0, destination));
        other
    }

    pub fn number(&self) -> Number {
        Number::new(Value::Tau(
            self.instructions.iter().map(Instruction::number).collect(),
        ))
    }
}

fn tau_i(value: usize) -> Vec<usize> {
    let value = value + 1;
    let mut prior: usize = 0;
    let mut results: Vec<usize> = vec![];
    let bits = usize::try_from(usize::BITS).unwrap();
    for i in 0..bits {
        if value & 1 << i != 0 {
            let number = (i - prior).try_into().unwrap();
            results.push(number);
            prior = prior + number + 1;
        }
    }
    results
}

impl From<usize> for Program {
    fn from(value: usize) -> Self {
        let instructions = tau_i(value).iter().map(Instruction::from).collect();
        Self {
            inputs: 1,
            offset: 0,
            instructions,
        }
    }
}

impl From<&Program> for usize {
    fn from(value: &Program) -> Self {
        value.number().into()
    }
}

impl From<Program> for usize {
    fn from(value: Program) -> Self {
        (&value).into()
    }
}

#[macro_export]
macro_rules! URM {
    (@parse [ $($inner:tt)* ], ) => {vec![$($inner)*]};

    (@parse [ $($acc:tt)* ], Z($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Zero(($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], S($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Successor(($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], T($s:literal, $r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Transfer(($s), ($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], J($a:literal, $b:literal, $d:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::Instruction::Jump(($a), ($b), ($d)), ], $($tail)*)
    };

    ($($toks:tt)* ) => { URM!(@parse [], $($toks)*) };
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
    use crate::{Instruction, Machine, Number, Program, Value};
    use std::fmt::Write;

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
    fn excercise_2_3() {
        let mut machine = Machine::new(example_2_1(), vec![2, 3]);
        machine.max_iterations = 150;
        machine.run();
        assert!(!machine.halted);
        print!("{machine}");
    }

    #[test]
    fn example_ch_4_1_5() {
        let instructions = URM!(
            T(1, 3)
            S(4)
            Z(6)
        );

        assert_eq!(instructions[0].number(), 18);
        assert_eq!(
            instructions[0].number(),
            Number {
                value: Value::Pi(
                    Box::new(Number::new(Value::Unit(0))),
                    Box::new(Number::new(Value::Unit(2))),
                ),
                offset: 2,
                scale: 4,
            }
        );
        assert_eq!(13, instructions[1].number());
        assert_eq!(
            &instructions[1].number(),
            &Number {
                value: Value::Unit(3),
                offset: 1,
                scale: 4
            }
        );
        assert_eq!(20, instructions[2].number());
        assert_eq!(
            &instructions[2].number(),
            &Number {
                value: Value::Unit(5),
                offset: 0,
                scale: 4
            }
        );
        let program = Program {
            inputs: 1,
            offset: 0,
            instructions,
        };
        println!("{:?}", program.number());
        let p = usize::from(program.number());
        assert_eq!(9007203549970431, p);

        let n = 4127;
        let p = Program::from(n);
        assert_eq!(
            p,
            Program {
                inputs: 1,
                offset: 0,
                instructions: URM!(
                    S(2)
                    T(2, 1)
                )
            }
        );
    }

    #[test]
    fn ksi() {
        let k = Value::from((3, 4, 2));
        assert_eq!(
            k,
            Value::Ksi(
                Box::new(Number::new(Value::Unit(3))),
                Box::new(Number::new(Value::Unit(4))),
                Box::new(Number::new(Value::Unit(2)))
            ),
        );
        let k_num = usize::from(Number::new(k));
        assert_eq!(k_num, 402653183);
    }

    #[test]
    fn exercise_ch_4_1_6() {
        let j_342 = Instruction::Jump(3, 4, 2).number();
        let j_342_n = usize::from(j_342);
        assert_eq!(1610612735, j_342_n);
        assert_eq!(Instruction::from(&503_usize), Instruction::Jump(3, 1, 1));
        let num = Program {
            inputs: 1,
            offset: 0,
            instructions: URM! { T(3, 4) S(3) Z(1) },
        }
        .number();
        assert_eq!(
            num,
            Number::new(Value::Tau(vec![
                Number {
                    scale: 4,
                    offset: 2,
                    value: Value::Pi(
                        Box::new(Number::new(Value::Unit(2))),
                        Box::new(Number::new(Value::Unit(3)))
                    )
                },
                Number {
                    scale: 4,
                    offset: 1,
                    value: Value::Unit(2),
                },
                Number {
                    scale: 4,
                    offset: 0,
                    value: Value::Unit(0),
                },
            ]))
        );
        let mut number = String::new();
        match num.value {
            Value::Tau(vec) => {
                let mut exp = 0;
                for i in 0..vec.len() {
                    exp += usize::from(&vec[i]);
                    write!(number, "2^{exp}+").unwrap();
                    exp += 1;
                } 
            },
            _ => ()
        };
        number.pop();
        assert_eq!(number, "2^110+2^120+2^121");
        assert_eq!(
            Program::from(100),
            Program {
                inputs: 1,
                offset: 0,
                instructions: URM!(Z(1) S(1) T(1, 1) Z(1))
            }
        );
    }
}
