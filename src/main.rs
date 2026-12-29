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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inference::InferenceError;
    use std::assert_matches;

    #[test]
    fn it_works() {
        assert_matches!(get_ty("(\\x.x) 1"), Ok(Type::Int));
        assert_matches!(get_ty("\\x.x x"), Err(InferenceError::UnificationError(_)));
        assert_matches!(get_ty("\\x.x y"), Err(InferenceError::UnboundVariable(_)));
        assert_matches!(get_ty("(\\f. \\x. f x) (\\x. x) 1"), Ok(Type::Int));
    }

    fn get_ty(expr: &str) -> Result<Type, InferenceError<'_>> {
        infer(&lambda_expression().parse(expr).unwrap())
    }
}
