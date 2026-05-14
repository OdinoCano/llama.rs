use std::collections::HashMap;
use std::string::{String, ToString};

pub enum Value {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<Value>),
    Map(HashMap<String, Value>),
    Callable(Callable),
    Undefined,
}

impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::None => write!(f, "None"),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Int(i) => write!(f, "{}", i),
            Value::Float(fl) => write!(f, "{}", fl),
            Value::String(s) => write!(f, "{}", s),
            Value::List(l) => write!(f, "{:?}", l),
            Value::Map(m) => write!(f, "{:?}", m),
            Value::Callable(_) => write!(f, "<callable>"),
            Value::Undefined => write!(f, "Undefined"),
        }
    }
}

impl Clone for Value {
    fn clone(&self) -> Self {
        match self {
            Value::None => Value::None,
            Value::Bool(b) => Value::Bool(*b),
            Value::Int(i) => Value::Int(*i),
            Value::Float(fl) => Value::Float(*fl),
            Value::String(s) => Value::String(s.clone()),
            Value::List(l) => Value::List(l.clone()),
            Value::Map(m) => Value::Map(m.clone()),
            Value::Callable(c) => Value::Callable(c.clone()),
            Value::Undefined => Value::Undefined,
        }
    }
}

impl Value {
    pub fn is_none(&self) -> bool {
        matches!(self, Value::None)
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Value::Bool(_))
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Value::Int(_))
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Value::Float(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self, Value::String(_))
    }

    pub fn is_list(&self) -> bool {
        matches!(self, Value::List(_))
    }

    pub fn is_map(&self) -> bool {
        matches!(self, Value::Map(_))
    }

    pub fn is_callable(&self) -> bool {
        matches!(self, Value::Callable(_))
    }

    pub fn is_undefined(&self) -> bool {
        matches!(self, Value::Undefined)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Float(f) => Some(*f),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<String> {
        match self {
            Value::String(s) => Some(s.clone()),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&Vec<Value>> {
        match self {
            Value::List(l) => Some(l),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&HashMap<String, Value>> {
        match self {
            Value::Map(m) => Some(m),
            _ => None,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Value::String(s) => s.len(),
            Value::List(l) => l.len(),
            Value::Map(m) => m.len(),
            _ => 0,
        }
    }

    pub fn get_item(&self, key: &Value) -> Value {
        match (self, key) {
            (Value::String(s), Value::Int(i)) => {
                let idx = if *i < 0 { s.len() as i64 + *i } else { *i };
                if idx >= 0 && (idx as usize) < s.len() {
                    Value::String(s.chars().nth(idx as usize).unwrap().to_string())
                } else {
                    Value::Undefined
                }
            }
            (Value::List(l), Value::Int(i)) => {
                let idx = if *i < 0 { l.len() as i64 + *i } else { *i };
                if idx >= 0 && (idx as usize) < l.len() {
                    l[idx as usize].clone()
                } else {
                    Value::Undefined
                }
            }
            (Value::Map(m), Value::String(k)) => {
                m.get(k).cloned().unwrap_or(Value::Undefined)
            }
            (Value::Map(m), Value::Int(i)) => {
                let keys: Vec<&String> = m.keys().collect();
                let idx = if *i < 0 { keys.len() as i64 + *i } else { *i };
                if idx >= 0 && (idx as usize) < keys.len() {
                    m.get(keys[idx as usize]).cloned().unwrap_or(Value::Undefined)
                } else {
                    Value::Undefined
                }
            }
            _ => Value::Undefined,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Value::None => "None".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => f.to_string(),
            Value::String(s) => s.clone(),
            Value::List(l) => {
                let items: Vec<String> = l.iter().map(|v| v.to_string()).collect();
                format!("[{}]", items.join(", "))
            }
            Value::Map(m) => {
                let items: Vec<String> = m.iter()
                    .map(|(k, v)| format!("{}: {}", k, v.to_string()))
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Value::Callable(_) => "<callable>".to_string(),
            Value::Undefined => "".to_string(),
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::None => false,
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Float(f) => *f != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::List(l) => !l.is_empty(),
            Value::Map(m) => !m.is_empty(),
            Value::Callable(_) => true,
            Value::Undefined => false,
        }
    }
}

pub struct Callable(std::sync::Arc<dyn Fn(&[Value], &HashMap<String, Value>) -> Value + Send + Sync>);

impl Callable {
    pub fn new(f: impl Fn(&[Value], &HashMap<String, Value>) -> Value + Send + Sync + 'static) -> Self {
        Callable(std::sync::Arc::new(f))
    }

    pub fn call(&self, args: &[Value], kwargs: &HashMap<String, Value>) -> Value {
        (self.0)(args, kwargs)
    }
}

impl Clone for Callable {
    fn clone(&self) -> Self {
        Callable(std::sync::Arc::clone(&self.0))
    }
}

impl std::fmt::Debug for Callable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<callable>")
    }
}

pub fn make_callable(f: impl Fn(&[Value], &HashMap<String, Value>) -> Value + Send + Sync + 'static) -> Value {
    Value::Callable(Callable::new(f))
}

pub fn make_value<T: Into<Value>>(t: T) -> Value {
    t.into()
}

impl From<()> for Value {
    fn from(_: ()) -> Value {
        Value::None
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Value {
        Value::Bool(b)
    }
}

impl From<i64> for Value {
    fn from(i: i64) -> Value {
        Value::Int(i)
    }
}

impl From<f64> for Value {
    fn from(f: f64) -> Value {
        Value::Float(f)
    }
}

impl From<String> for Value {
    fn from(s: String) -> Value {
        Value::String(s)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Value::String(s.to_string())
    }
}

impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Value {
        Value::List(v)
    }
}

impl From<HashMap<String, Value>> for Value {
    fn from(m: HashMap<String, Value>) -> Value {
        Value::Map(m)
    }
}

#[derive(Debug, Clone)]
pub struct FuncArgs {
    pub args: Vec<Value>,
    pub kwargs: HashMap<String, Value>,
    pub func_name: String,
}

impl FuncArgs {
    pub fn new(func_name: String) -> Self {
        FuncArgs {
            args: vec![],
            kwargs: HashMap::new(),
            func_name,
        }
    }

    pub fn get_kwarg(&self, key: &str, default: Value) -> Value {
        self.kwargs.get(key).cloned().unwrap_or(default)
    }

    pub fn get_pos(&self, pos: usize) -> Option<&Value> {
        self.args.get(pos)
    }

    pub fn get_pos_or(&self, pos: usize, default: Value) -> Value {
        self.args.get(pos).cloned().unwrap_or(default)
    }

    pub fn count(&self) -> usize {
        self.args.len()
    }

    pub fn push_back(&mut self, val: Value) {
        self.args.push(val);
    }
}