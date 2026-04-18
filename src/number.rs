use std::ops::{Add, Deref, Mul, Sub};

use crate::machine::{Address, Instruction, Program, Register, next};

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

impl PartialEq<usize> for Value {
    fn eq(&self, other: &usize) -> bool {
        usize::from(self) == *other
    }
}

impl PartialEq<Value> for usize {
    fn eq(&self, other: &Value) -> bool {
        other == self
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

// Find the largest power of 2 that cleanly divides x
fn pow2(x: usize) -> usize {
    if x % 2 == 1 {
        return 0;
    }
    for i in 1..(x as u32 + 1) {
        if x % 2usize.pow(i) != 0 {
            return (i - 1) as usize;
        }
    }
    return 0;
}

impl From<&Value> for (usize, usize) {
    fn from(value: &Value) -> Self {
        match value {
            Value::Unit(x) => {
                let x1 = f64::try_from(u32::try_from(*x + 1).unwrap()).unwrap();
                let m = pow2(x + 1);
                let den = 2f64.powi(m as i32);
                let rat = x1 / den;
                let n = (rat - 1f64) * 0.5f64;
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

impl From<Value> for usize {
    fn from(value: Value) -> Self {
        (&value).into()
    }
}
impl From<Value> for (usize, usize) {
    fn from(value: Value) -> Self {
        (&value).into()
    }
}
impl From<Value> for (usize, usize, usize) {
    fn from(value: Value) -> Self {
        (&value).into()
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
                0 => Instruction::Zero(next(usize::from(&value))),
                1 => Instruction::Successor(next(usize::from(&value))),
                2 => {
                    let (m, n): (usize, usize) = (&value).into();
                    Instruction::Transfer(next(m), next(n))
                }
                3 => {
                    let (m, n, q): (usize, usize, usize) = (&value).into();
                    Instruction::Jump(Register(m), Register(n), Address(q))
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

impl From<&Program> for Number {
    fn from(value: &Program) -> Self {
        Number::new(Value::Tau(
            value.instructions().iter().map(Into::into).collect(),
        ))
    }
}

impl From<usize> for Program {
    fn from(value: usize) -> Self {
        let instructions: Vec<Instruction> = tau_i(value).iter().map(Instruction::from).collect();
        Program::from(instructions)
    }
}

impl From<&Program> for usize {
    fn from(value: &Program) -> Self {
        Number::from(value).into()
    }
}

impl From<Program> for usize {
    fn from(value: Program) -> Self {
        (&value).into()
    }
}

impl From<&Instruction> for Number {
    fn from(value: &Instruction) -> Self {
        let (value, offset): (Value, i64) = match value {
            Instruction::Unknown => (0.into(), 0),
            Instruction::Zero(n) => ((n.0 - 1,).into(), 0),
            Instruction::Successor(n) => ((n.0 - 1,).into(), 1),
            Instruction::Transfer(m, n) => ((m.0 - 1, n.0 - 1).into(), 2),
            Instruction::Jump(m, n, q) => ((m.0, n.0, q.0).into(), 3),
        };
        Number {
            value,
            scale: 4,
            offset,
        }
    }
}

#[cfg(test)]
mod test {
    use std::fmt::Write;

    use crate::URM;
    use crate::machine::{Instruction, Program};
    use crate::number::{Number, Value};

    #[test]
    fn usize_tuple_from_value_manual() {
        let (m, n): (usize, usize) = Value::Unit(0).into();
        assert_eq!((m, n), (0, 0));

        let (m, n): (usize, usize) = Value::Unit(1).into();
        assert_eq!((m, n), (1, 0));

        let (m, n): (usize, usize) = Value::Unit(2).into();
        assert_eq!((m, n), (0, 1));

        let (m, n): (usize, usize) = Value::Unit(3).into();
        assert_eq!((m, n), (2, 0));

        let (m, n): (usize, usize) = Value::Unit(4).into();
        assert_eq!((m, n), (0, 2));

        let (m, n): (usize, usize) = Value::Unit(5).into();
        assert_eq!((m, n), (1, 1));
    }

    #[test]
    fn inverses() {
        for i in 0..10000 {
            let v1 = &Value::from(i);
            let pi: (usize, usize) = v1.into();
            let xi: (usize, usize, usize) = v1.into();
            assert_eq!(Value::from(pi), i);
            assert_eq!(Value::from(xi), i);
        }
    }

    #[test]
    fn example_ch_4_1_5() {
        let instructions = URM!(
            T(1, 3)
            S(4)
            Z(6)
        );

        assert_eq!(Number::from(&instructions[0]), 18);
        assert_eq!(
            Number::from(&instructions[0]),
            Number {
                value: Value::Pi(
                    Box::new(Number::new(Value::Unit(0))),
                    Box::new(Number::new(Value::Unit(2))),
                ),
                offset: 2,
                scale: 4,
            }
        );
        assert_eq!(13, Number::from(&instructions[1]));
        assert_eq!(
            Number::from(&instructions[1]),
            Number {
                value: Value::Unit(3),
                offset: 1,
                scale: 4
            }
        );
        assert_eq!(20, Number::from(&instructions[2]));
        assert_eq!(
            Number::from(&instructions[2]),
            Number {
                value: Value::Unit(5),
                offset: 0,
                scale: 4
            }
        );
        let program = Program::new(1, crate::machine::Register(0), instructions);
        println!("{:?}", Number::from(&program));
        let p = usize::from(Number::from(&program));
        assert_eq!(9007203549970431, p);

        let n = 4127;
        let p = Program::from(n);
        assert_eq!(
            p,
            Program::new(
                1,
                crate::machine::Register(0),
                URM!(
                    S(2)
                    T(2, 1)
                )
            )
        );
    }

    #[test]
    fn ksi() {
        let xi: (usize, usize, usize) = Value::from(125).into();
        assert_eq!(xi, (2, 1, 32));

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
        let j_342: usize = Number::from(&Instruction::Jump(crate::machine::Register(3), crate::machine::Register(4), crate::machine::Address(2))).into();
        let j_342_n = usize::from(j_342);
        assert_eq!(1610612735, j_342_n);
        assert_eq!(Instruction::from(&503_usize), Instruction::Jump(crate::machine::Register(2), crate::machine::Register(1), crate::machine::Address(32)));
        let num = Number::from(&Program::from(URM! { T(3, 4) S(3) Z(1) }));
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
            }
            _ => (),
        };
        number.pop();
        assert_eq!(number, "2^110+2^120+2^121");
        assert_eq!(
            Program::from(100),
            Program::from(URM!(Z(1) S(1) T(1, 1) Z(1))),
        );
    }
}
