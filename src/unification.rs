use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::Type;

impl Type {
    fn contains(&self, var: usize) -> bool {
        match self {
            Type::Var(name) => *name == var,
            Type::Func(a, b) => a.contains(var) || b.contains(var),
            _ => false,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Substitution(HashMap<usize, Type>);

impl Substitution {
    pub(crate) fn empty() -> Self {
        Substitution(HashMap::new())
    }

    pub(crate) fn apply(&self, ty: &Type) -> Type {
        match ty {
            Type::Var(name) if let Some(other_ty) = self.0.get(name) => self.apply(other_ty),
            Type::Func(a, b) => Type::Func(self.apply(a).into(), self.apply(b).into()),

            x => x.clone(),
        }
    }

    pub(crate) fn compose_with(&mut self, other: &Self) {
        for value in self.0.values_mut() {
            *value = other.apply(value);
        }

        for (key, value) in &other.0 {
            self.0.entry(*key).or_insert(value.clone());
        }
    }
}

pub fn unify(a: &Type, b: &Type) -> Result<Substitution, UnificationError> {
    match (a, b) {
        (_, _) if a == b => Ok(Substitution::empty()),
        (Type::Var(var_name), ty) | (ty, Type::Var(var_name)) => {
            if ty.contains(*var_name) {
                return Err(UnificationError::Recursive(*var_name, ty.clone()));
            }

            let mut substitution = Substitution::empty();
            substitution.0.insert(*var_name, ty.clone());
            Ok(substitution)
        }
        (Type::Func(condition_a, body_a), Type::Func(condition_b, body_b)) => {
            let mut substitution = unify(condition_a, condition_b)?;

            let body_a = substitution.apply(body_a);
            let body_b = substitution.apply(body_b);

            substitution.compose_with(&unify(&body_a, &body_b)?);
            Ok(substitution)
        }
        _ => Err(UnificationError::Incompatible(a.clone(), b.clone())),
    }
}

#[derive(Debug)]
pub enum UnificationError {
    Incompatible(Type, Type),
    Recursive(usize, Type),
}

impl Error for UnificationError {}
impl Display for UnificationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            UnificationError::Incompatible(a, b) => {
                write!(f, "Failed to unify these types: {a} and {b}")
            }
            UnificationError::Recursive(var, ty) => write!(f, "'{var}' contains itself: {ty}"),
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Var(name) => write!(f, "{}", name),
            Type::Func(a, b) => write!(f, "({a}) -> ({b})"),
            Type::Int => write!(f, "Int"),
            Type::Bool => write!(f, "Bool"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn it_works() {
        unify(&Type::Int, &Type::Int).expect("Int == Int");
        unify(&Type::Int, &Type::Bool).expect_err("Int != Bool");

        let sub = unify(&Type::Var(0), &Type::Int).expect("a == Int");
        assert_eq!(sub.0.get(&0), Some(&Type::Int));

        let a_to_int = Type::Func(Type::Var(0).into(), Type::Int.into());
        let bool_to_b = Type::Func(Type::Bool.into(), Type::Var(1).into());
        let sub = unify(&a_to_int, &bool_to_b).expect("a -> Int == Bool -> b");
        assert_eq!(sub.0.get(&0), Some(&Type::Bool));
        assert_eq!(sub.0.get(&1), Some(&Type::Int));

        let a_to_a = Type::Func(Type::Var(0).into(), Type::Var(0).into());
        let int_to_bool = Type::Func(Type::Int.into(), Type::Bool.into());
        assert_matches!(
            unify(&a_to_a, &int_to_bool),
            Err(UnificationError::Incompatible(_, _))
        );

        let a_to_int = Type::Func(Type::Var(0).into(), Type::Int.into());
        assert_matches!(
            unify(&Type::Var(0), &a_to_int),
            Err(UnificationError::Recursive(0, _))
        );

        let a_to_b = Type::Func(Type::Var(0).into(), Type::Var(1).into());
        let b_to_int = Type::Func(Type::Var(1).into(), Type::Int.into());
        let sub = unify(&a_to_b, &b_to_int).expect("a -> b == b -> Int");
        assert_eq!(sub.0.get(&0), Some(&Type::Int));
        assert_eq!(sub.0.get(&1), Some(&Type::Int));
    }
}
