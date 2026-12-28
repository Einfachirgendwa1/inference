mod inference;
mod parser;
mod unification;

use crate::inference::infer;
use crate::parser::lambda_expression;
use chumsky::Parser;
use std::io::{Write, stdin, stdout};

#[derive(Debug, PartialEq, Clone)]
enum Type {
    Var(usize),
    Int,
    Bool,
    Func(Box<Type>, Box<Type>),
}

#[derive(Debug, PartialEq, Clone)]
enum Expression<'a> {
    Var(&'a str),
    Func(&'a str, Box<Expression<'a>>),
    App(Box<Expression<'a>>, Box<Expression<'a>>),
    LitInt(u64),
    LitBool(bool),
}

fn main() {
    loop {
        let mut input = String::new();
        print!("> ");
        stdout().flush().unwrap();
        stdin().read_line(&mut input).unwrap();
        print!("< ");
        stdout().flush().unwrap();
        let expr = lambda_expression().parse(&input);

        match expr.into_result() {
            Ok(expr) => match infer(&expr) {
                Ok(ty) => println!("{ty}"),
                Err(err) => println!("{err}"),
            },
            Err(err) => println!("{err:?}"),
        }

        println!()
    }
}
