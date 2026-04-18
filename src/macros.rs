
#[macro_export]
macro_rules! URM {
    (@parse [ $($inner:tt)* ], ) => {vec![$($inner)*]};

    (@parse [ $($acc:tt)* ], Z($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Zero(crate::machine::Register($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], S($r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Successor(crate::machine::Register($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], T($s:literal, $r:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Transfer(crate::machine::Register($s), crate::machine::Register($r)), ], $($tail)*)
    };

    (@parse [ $($acc:tt)* ], J($a:literal, $b:literal, $d:literal) $($tail:tt)*) => {
        URM!(@parse [ $($acc)* crate::machine::Instruction::Jump(crate::machine::Register($a), crate::machine::Register($b), crate::machine::Address($d)), ], $($tail)*)
    };

    ($($toks:tt)* ) => { URM!(@parse [], $($toks)*) };
}