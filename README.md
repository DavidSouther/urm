# URM Compiler

URM: Unlimited Register Machine

Instructions: 
1. Z(n), Zero, 0
1. S(n), Inc, Succ
1. T(m, n), Copy
1. J(m, n, q), Jump, Jmp
1. OUT=1

Machine creation macro:

```
URM!(
    J(1,2,6)
    S(2) S(3)
    J(1,2,6)
    J(1,1,2)
    T(3,1)
)
```