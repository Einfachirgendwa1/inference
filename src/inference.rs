use crate::unification::{Substitution, UnificationError, unify};
use crate::{Expression, Type};
use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Default, Debug, Clone)]
struct TypingEnv<'a>(HashMap<&'a str, Type>);

impl<'a> TypingEnv<'a> {
    fn apply(&self, substitution: &Substitution) -> Self {
        let mut res = HashMap::new();

        for (name, ty) in &self.0 {
            res.insert(*name, substitution.apply(ty));
        }

        TypingEnv(res)
    }
}

fn infer_recursive<'a>(
    expression: &Expression<'a>,
    env: &TypingEnv<'a>,
    counter: &mut usize,
) -> Result<(Type, Substitution), InferenceError<'a>> {
    match expression {
        Expression::LitInt(_) => Ok((Type::Int, Substitution::empty())),
        Expression::LitBool(_) => Ok((Type::Bool, Substitution::empty())),
        Expression::Var(x) => {
            let Some(var) = env.0.get(x) else {
                return Err(InferenceError::UnboundVariable(x));
            };

            Ok((var.clone(), Substitution::empty()))
        }
        Expression::Func(param, body) => {
            let param_ty = Type::Var(*counter);
            *counter += 1;

            let mut body_env = env.clone();
            body_env.0.insert(param, param_ty.clone());
            let (ty, sub) = infer_recursive(body, &body_env, counter)?;

            Ok((Type::Func(sub.apply(&param_ty).into(), ty.into()), sub))
        }
        Expression::App(func, arg) => {
            let (func_ty, mut s1) = infer_recursive(func, env, counter)?;
            let (param_ty, s2) = infer_recursive(arg, &env.apply(&s1), counter)?;

            let beta = Type::Var(*counter);
            *counter += 1;

            let expected = Type::Func(param_ty.clone().into(), beta.clone().into());
            let s3 = unify(&expected, &func_ty).map_err(InferenceError::UnificationError)?;

            s1.compose_with(&s2);
            s1.compose_with(&s3);

            Ok((s1.apply(&beta), s1))
        }
    }
}

pub(crate) fn infer<'a>(expression: &Expression<'a>) -> Result<Type, InferenceError<'a>> {
    infer_recursive(expression, &TypingEnv::default(), &mut 0).map(|(ty, _)| ty)
}

#[derive(Debug)]
pub enum InferenceError<'a> {
    UnificationError(UnificationError),
    UnboundVariable(&'a str),
}
impl Error for InferenceError<'_> {}

impl Display for InferenceError<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            InferenceError::UnificationError(e) => e.fmt(f),
            InferenceError::UnboundVariable(x) => write!(f, "'{}' is unbound.", x),
        }
    }
}
