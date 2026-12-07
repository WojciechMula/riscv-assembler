use crate::err;
use crate::ir::Constant;
use crate::ir::Expr;
use crate::ir::Op;
use crate::ir::Rhs;
use crate::ir::Ty;
use crate::model::BitVector;
use crate::model::Type;
use crate::model::Value;

pub fn bitvector_value(bv: &BitVector) -> String {
    format!("0b{:01$b}", bv.val, bv.bit_width)
}

pub fn bitvector_new_safe(bv: &BitVector) -> String {
    format!(
        "{}::new_safe({})",
        bitvector_typename(bv.bit_width),
        bitvector_value(bv)
    )
}

pub fn bitvector_new(bv: &BitVector) -> String {
    format!(
        "{}::new({})",
        bitvector_typename(bv.bit_width),
        bitvector_value(bv)
    )
}

pub fn bitvector_typename(bit_width: usize) -> String {
    format!("BitVector::<{bit_width}>")
}

pub fn typename(t: &Ty) -> String {
    match t {
        Ty::Named(name) => name.clone(),
        Ty::Bits(bit_width) => bitvector_typename(*bit_width),
        Ty::Bool => "bool".to_string(),
        Ty::Int => "usize".to_string(),
    }
}

/// A constant as written in a pattern or a field of a structure.
pub fn pattern(c: &Constant) -> String {
    match c {
        Constant::Bool(v) => format!("{v}"),
        Constant::Int(v) => format!("{v}"),
        Constant::Bits(bv) => bitvector_value(bv),
        Constant::Label { typename, label } => format!("{typename}::{label}"),
        Constant::Name(name) => name.clone(),
        Constant::Struct { typename, fields } => {
            let mut f = String::new();
            for (key, val) in fields {
                f += &format!("{key}: {},", pattern(val));
            }

            format!("{typename}{{{f}}}")
        }
    }
}

/// A constant as a value of its own type.
pub fn constant(c: &Constant) -> String {
    match c {
        Constant::Bits(bv) => bitvector_new(bv),
        _ => pattern(c),
    }
}

/// An expression using `Context` fields and methods.
pub fn condition(expr: &Expr) -> String {
    let enabled = |label: &String| format!("is_extension_enabled(ctx, Extension::{label})");
    let join = |parts: &[Expr], operator: &str| {
        let parts: Vec<_> = parts
            .iter()
            .map(|part| format!("({})", condition(part)))
            .collect();

        parts.join(operator)
    };

    match expr {
        Expr::AnyEnabled(labels) => labels.iter().map(enabled).collect::<Vec<_>>().join(" || "),
        Expr::Supported(label) => format!("is_extension_supported(ctx, Extension::{label})"),
        Expr::Mode(bits) => format!("ctx.is_{bits}bit()"),
        Expr::Compare {
            variable,
            unsigned,
            op,
            rhs,
        } => {
            let field = if *unsigned { ".val" } else { "" };
            let op = match op {
                Op::Eq => "==",
                Op::Ne => "!=",
                Op::Lt => "<",
                Op::Le => "<=",
                Op::Gt => ">",
                Op::Ge => ">=",
            };
            let rhs = match rhs {
                Rhs::Constant(c) => constant(c),
                Rhs::Int(n) => n.to_string(),
                Rhs::XlenBytes(1) => "ctx.xlen_bytes()".to_owned(),
                Rhs::XlenBytes(factor) => format!("{factor} * ctx.xlen_bytes()"),
            };

            format!("{variable}{field} {op} {rhs}")
        }
        Expr::BitTest {
            variable,
            bit,
            value,
            register,
        } => {
            let field = if *register { "0" } else { "val" };

            format!("(({variable}.{field} >> {bit}) & 1) == {value}")
        }
        Expr::Flag(variable) => variable.clone(),
        Expr::Never => "false".to_owned(),
        Expr::Not(inner) => match &**inner {
            Expr::Flag(variable) => format!("!{variable}"),
            inner => format!("!({})", condition(inner)),
        },
        Expr::All(parts) => join(parts, " && "),
        Expr::Any(parts) => join(parts, " || "),
    }
}

pub fn evaluate_bitvector_cast(val: &Value, typ: &Type) -> crate::Result<BitVector> {
    let bit_width = typ.as_bitvector()?;
    match val {
        Value::BitVector(bv) => {
            if bv.bit_width > bit_width {
                return err!(
                    "cast of wider bitvector ({} bits) than the targer type ({} bits)",
                    bv.bit_width,
                    bit_width
                );
            }
            BitVector::try_new(bv.val, bit_width)
        }
        Value::Integer(v) => BitVector::from_signed(*v, bit_width),
        _ => err!("unsupported cast from {val:?} to {typ:?}"),
    }
}
