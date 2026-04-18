use urm::{
    machine::{Instruction, Program},
    number::Value,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ct: usize = args[1].parse().unwrap_or(25);
    let header = r#"
\documentclass{article}
\usepackage{amsfonts}
\usepackage{booktabs}
\usepackage{siunitx}

\begin{document}
    "#;

    let page_start = r#"
\begin{tabular}{SSSSS}
\toprule
{$i$} & {$\pi$} & {$\xi$} & {$\beta$} & {$P$} \\
\midrule
    "#;
    let page_end = r#"
\bottomrule
\end{tabular}
    "#;
    println!("{header}");
    for i in 0..ct {
        if i % 40 == 0 {
            println!("{page_start}")
        };
        let v = Value::Unit(i);
        let (pm, pn): (usize, usize) = (&v).into();
        let (km, kn, kq): (usize, usize, usize) = (&v).into();
        let inst: Instruction = (&i).into();
        let prog: Program = (i).into();
        println!(
            "{{${i}$}} & {{$({pm},{pn})$}} & {{$({km},{kn},{kq})$}} & {{${inst}$}} & {{${prog}$}} \\\\"
        );
        if i % 40 == 39 {
            println!("{page_end}")
        } else if i % 5 == 4 {
            println!("\\midrule")
        };
    }
    let footer = r#"
    \bottomrule
\end{tabular}

\end{document}
"#;
    println!("{footer}");
}
