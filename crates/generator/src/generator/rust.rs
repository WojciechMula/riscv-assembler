use crate::err;
use crate::model::BitVector;
use crate::model::Struct;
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

pub fn typename(t: &Type) -> String {
    match t {
        Type::Ident(ident) => ident.clone(),
        Type::Enum(ident) => ident.clone(),
        Type::BitVector(bit_width) => bitvector_typename(*bit_width),
        Type::Boolean => "bool".to_string(),
        Type::Set(..) => "usize".to_string(),
        Type::Struct(ident) => ident.clone(),
        _ => panic!("unsupported `{t:?}`"),
    }
}

pub fn expression(v: &Value) -> String {
    match v {
        Value::Boolean(v) => format!("{v}"),
        Value::Integer(v) => format!("{v}"),
        Value::BitVector(bv) => bitvector_value(bv),
        Value::EnumLabel(el) => {
            format!("{}::{}", el.typename, el.label)
        }
        Value::Symbol(s) => s.clone(),
        Value::Struct(Struct { typename, values }) => {
            let mut f = String::new();
            for (key, val) in values {
                f += &format!("{key}: {},", expression(val));
            }

            format!("{typename}{{{f}}}")
        }
        Value::FunctionInvocation(fun) => {
            let mut f = format!("{}(", fun.name);
            for (i, val) in fun.args.iter().enumerate() {
                if i > 0 {
                    f += ", ";
                }

                f += &expression(val);
            }

            f += ")";

            f
        }
        _ => panic!("unsupported `{v:?}`"),
    }
}

pub fn constructor(v: &Value) -> String {
    match v {
        Value::Boolean(v) => format!("{v}"),
        Value::Integer(v) => format!("{v}"),
        Value::BitVector(bv) => bitvector_new(bv),
        Value::EnumLabel(el) => {
            format!("{}::{}", el.typename, el.label)
        }
        Value::Symbol(s) => s.clone(),
        Value::Struct(Struct { typename, values }) => {
            let mut fragment = String::new();
            for (key, val) in values {
                fragment += &format!("{key}: {},", expression(val));
            }

            format!("{typename}{{{fragment}}}")
        }
        _ => panic!("unsupported `{v:?}`"),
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
