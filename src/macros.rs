
#[macro_export]
macro_rules! URM {
    (@parse [ $($inner:tt)* ], ) => {vec![$($inner)*]};

    (@parse [ $($acc:tt)* ], Z($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Zero(($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], S($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Successor(($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], T($s:literal, $r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Transfer(($s), ($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], J($a:literal, $b:literal, $d:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Jump(($a), ($b), ($d)), ], $($tail)*)
    };

    ($($toks:tt)* ) => { URM!(@parse [], $($toks)*) };
}