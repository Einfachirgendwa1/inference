use crate::Expression;
use chumsky::Parser;
use chumsky::prelude::*;
use chumsky::text::{ident, keyword};

pub(crate) fn lambda_expression<'a>()
-> impl Parser<'a, &'a str, Expression<'a>, extra::Err<Rich<'a, char>>> {
    recursive(|expr| {
        let var = ident().map(Expression::Var);
        let num = text::int(10).map(|x: &str| Expression::LitInt(x.parse().unwrap()));
        let bool_true = keyword("true").to(Expression::LitBool(true));
        let bool_false = keyword("false").to(Expression::LitBool(false));
        let braced = expr.clone().padded().delimited_by(just("("), just(")"));

        let func = just("\\")
            .ignore_then(ident().padded())
            .then_ignore(just("."))
            .then(expr)
            .map(|(name, expr)| Expression::Func(name, Box::new(expr)));

        let basic = choice((braced, func, num, bool_false, bool_true, var)).padded();

        basic
            .clone()
            .foldl(basic.repeated(), |a, b| Expression::App(a.into(), b.into()))
    })
}
