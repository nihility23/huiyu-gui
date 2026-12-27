use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    ISize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    USize(usize),
    F32(f32),
    F64(f64),
    Char(char),
    String(String),
    /// 数组：供 Slider 区间模式等需一次携带多个值的场景使用
    Array(Vec<Value>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ItemValue<T> where T: Clone +Debug{
    Value(Value),
    Struct(T)
}

impl<T: std::clone::Clone+ Debug> ItemValue<T>{
    pub fn as_struct(&self)->Option<T>{
        match self {
            ItemValue::Struct(v) => Some(v.clone()),
            _ => None
        }
    }

    pub fn as_value(&self)->Option<Value>{
        match self {
            ItemValue::Value(v) => Some(v.clone()),
            _ => None
        }
    }
}

impl Value {
    /// 尝试将值作为布尔类型获取
    ///
    /// 如果当前是 `Bool` 变体则返回 `Some(bool)`，否则返回 `None`
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_i32(&self) -> Option<i32> {
        match self {
            Value::I32(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::I64(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::U64(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Value::F32(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::F64(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(v) => Some(v),
            _ => None,
        }
    }

    /// 尝试将值作为数组获取：`Array` 变体返回其元素切片，否则 `None`
    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(v) => Some(v),
            _ => None,
        }
    }

}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Value::Bool(v) => v.to_string(),
            Value::I8(v) => v.to_string(),
            Value::I16(v) => v.to_string(),
            Value::I32(v) => v.to_string(),
            Value::I64(v) => v.to_string(),
            Value::I128(v) => v.to_string(),
            Value::ISize(v) => v.to_string(),
            Value::U8(v) => v.to_string(),
            Value::U16(v) => v.to_string(),
            Value::U32(v) => v.to_string(),
            Value::U64(v) => v.to_string(),
            Value::U128(v) => v.to_string(),
            Value::USize(v) => v.to_string(),
            Value::F32(v) => v.to_string(),
            Value::F64(v) => v.to_string(),
            Value::Char(v) => v.to_string(),
            Value::String(v) => v.clone(),
            Value::Array(v) => v.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(","),
        };
        f.write_str(&s)
    }
}

impl From<bool> for Value {
    fn from(v: bool) -> Self { Value::Bool(v) }
}

/// 从 `i8` 类型转换为 `Value::I8`
impl From<i8> for Value {
    fn from(v: i8) -> Self { Value::I8(v) }
}

impl From<i16> for Value {
    fn from(v: i16) -> Self { Value::I16(v) }
}

impl From<i32> for Value {
    fn from(v: i32) -> Self { Value::I32(v) }
}

impl From<i64> for Value {
    fn from(v: i64) -> Self { Value::I64(v) }
}

impl From<i128> for Value {
    fn from(v: i128) -> Self { Value::I128(v) }
}

impl From<isize> for Value {
    fn from(v: isize) -> Self { Value::ISize(v) }
}

impl From<u8> for Value {
    fn from(v: u8) -> Self { Value::U8(v) }
}

impl From<u16> for Value {
    fn from(v: u16) -> Self { Value::U16(v) }
}

/// 从 `u32` 类型转换为 `Value::U32`
impl From<u32> for Value {
    fn from(v: u32) -> Self { Value::U32(v) }
}

impl From<u64> for Value {
    fn from(v: u64) -> Self { Value::U64(v) }
}

impl From<u128> for Value {
    fn from(v: u128) -> Self { Value::U128(v) }
}

impl From<usize> for Value {
    fn from(v: usize) -> Self { Value::USize(v) }
}

impl From<f32> for Value {
    fn from(v: f32) -> Self { Value::F32(v) }
}

/// 从 `f64` 类型转换为 `Value::F64`
impl From<f64> for Value {
    fn from(v: f64) -> Self { Value::F64(v) }
}

/// 从 `char` 类型转换为 `Value::Char`
impl From<char> for Value {
    fn from(v: char) -> Self { Value::Char(v) }
}

impl From<String> for Value {
    fn from(v: String) -> Self { Value::String(v) }
}

impl From<&str> for Value {
    fn from(v: &str) -> Self { Value::String(v.to_string()) }
}

impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self { Value::Array(v) }
}
