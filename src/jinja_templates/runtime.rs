use std::collections::HashMap;
use std::string::String;
use crate::jinja_templates::value::{Callable, Value};
use crate::jinja_templates::parser::{ASTNode, parse_template};

pub struct Runtime {
    globals: HashMap<String, Value>,
}

impl Runtime {
    pub fn new() -> Self {
        let mut globals = HashMap::new();
        globals.insert("len".to_string(), make_native_func(len));
        globals.insert("range".to_string(), make_native_func(range));
        globals.insert("join".to_string(), make_native_func(join));
        globals.insert("upper".to_string(), make_native_func(upper));
        globals.insert("lower".to_string(), make_native_func(lower));
        globals.insert("trim".to_string(), make_native_func(trim));
        globals.insert("default".to_string(), make_native_func(default_filter));

        Runtime { globals }
    }

    pub fn render(&self, template: &str, context: &HashMap<String, Value>) -> Result<String, String> {
        let ast = parse_template(template)?;
        self.render_ast(&ast, context)
    }

    fn render_ast(&self, nodes: &[ASTNode], context: &HashMap<String, Value>) -> Result<String, String> {
        let mut output = String::new();
        for node in nodes {
            output.push_str(&self.render_node(node, context)?);
        }
        Ok(output)
    }

    fn render_node(&self, node: &ASTNode, context: &HashMap<String, Value>) -> Result<String, String> {
        match node {
            ASTNode::Text(s) => Ok(s.clone()),
            ASTNode::Variable(expr) => self.eval_expression(expr, context).map(|v| v.to_string()),
            ASTNode::For { var, iter, body } => {
                let iter_val = self.eval_node(iter, context)?;
                if let Some(list) = iter_val.as_list() {
                    let mut result = String::new();
                    for item in list {
                        let mut local_ctx = context.clone();
                        local_ctx.insert(var.clone(), item.clone());
                        result.push_str(&self.render_ast(body, &local_ctx)?);
                    }
                    Ok(result)
                } else {
                    Ok(String::new())
                }
            }
            ASTNode::If { condition, body, else_body } => {
                let cond_val = self.eval_node(condition, context)?;
                if cond_val.truthy() {
                    self.render_ast(body, context)
                } else if !else_body.is_empty() {
                    self.render_ast(else_body, context)
                } else {
                    Ok(String::new())
                }
            }
            ASTNode::Set { name, value } => {
                let val = self.eval_node(value, context)?;
                let mut new_ctx = context.clone();
                new_ctx.insert(name.clone(), val);
                Ok(String::new())
            }
            ASTNode::Include(path) => {
                Ok(format!("<!-- include: {} -->", path))
            }
            ASTNode::Extend(_) => Ok(String::new()),
            ASTNode::Import(_) => Ok(String::new()),
            ASTNode::Call { .. } => Ok(String::new()),
            ASTNode::Block { .. } => Ok(String::new()),
        }
    }

    fn eval_node(&self, node: &ASTNode, context: &HashMap<String, Value>) -> Result<Value, String> {
        match node {
            ASTNode::Variable(expr) => self.eval_expression(expr, context),
            ASTNode::Text(s) => Ok(Value::String(s.clone())),
            _ => Ok(Value::Undefined),
        }
    }

    fn eval_expression(&self, expr: &str, context: &HashMap<String, Value>) -> Result<Value, String> {
        let expr = expr.trim();

        if expr.starts_with('"') && expr.ends_with('"') {
            return Ok(Value::String(expr[1..expr.len()-1].to_string()));
        }

        if let Ok(n) = expr.parse::<i64>() {
            return Ok(Value::Int(n));
        }

        if let Ok(f) = expr.parse::<f64>() {
            return Ok(Value::Float(f));
        }

        if let Some((obj, field)) = expr.split_once('.') {
            if let Some(base) = context.get(obj).or(self.globals.get(obj)) {
                return Ok(base.get_item(&Value::String(field.to_string())));
            }
            return Err(format!("Unknown variable: {}", obj));
        }

        if let Some(val) = context.get(expr).or(self.globals.get(expr)) {
            return Ok(val.clone());
        }

        Ok(Value::Undefined)
    }
}

fn make_native_func<F>(f: F) -> Value
where
    F: Fn(&[Value]) -> Value + Send + Sync + 'static,
{
    Value::Callable(Callable::new(move |args, _| f(args)))
}

fn len(args: &[Value]) -> Value {
    if let Some(v) = args.first() {
        Value::Int(v.len() as i64)
    } else {
        Value::Int(0)
    }
}

fn range(args: &[Value]) -> Value {
    let start = args.first().and_then(|v| v.as_i64()).unwrap_or(0);
    let end = args.get(1).and_then(|v| v.as_i64()).unwrap_or(start);
    let step = args.get(2).and_then(|v| v.as_i64()).unwrap_or(1);

    let mut result = Vec::new();
    let mut i = start;
    while i < end {
        result.push(Value::Int(i));
        i += step;
    }
    Value::List(result)
}

fn join(args: &[Value]) -> Value {
    if let (Some(list_val), Some(sep_val)) = (args.first(), args.get(1)) {
        if let Some(list) = list_val.as_list() {
            if let Some(sep) = sep_val.as_string() {
                let items: Vec<String> = list.iter().map(|v| v.to_string()).collect();
                return Value::String(items.join(&sep));
            }
        }
    }
    Value::String(String::new())
}

fn upper(args: &[Value]) -> Value {
    if let Some(v) = args.first() {
        if let Some(s) = v.as_string() {
            return Value::String(s.to_uppercase());
        }
    }
    Value::String(String::new())
}

fn lower(args: &[Value]) -> Value {
    if let Some(v) = args.first() {
        if let Some(s) = v.as_string() {
            return Value::String(s.to_lowercase());
        }
    }
    Value::String(String::new())
}

fn trim(args: &[Value]) -> Value {
    if let Some(v) = args.first() {
        if let Some(s) = v.as_string() {
            return Value::String(s.trim().to_string());
        }
    }
    Value::String(String::new())
}

fn default_filter(args: &[Value]) -> Value {
    if let Some(v) = args.first() {
        if v.is_undefined() || !v.truthy() {
            return args.get(1).cloned().unwrap_or(Value::String(String::new()));
        }
        v.clone()
    } else {
        Value::String(String::new())
    }
}

pub fn render_template(template: &str, context: &HashMap<String, Value>) -> Result<String, String> {
    let runtime = Runtime::new();
    runtime.render(template, context)
}

pub fn render(template: &str, vars: &HashMap<String, Value>) -> Result<String, String> {
    render_template(template, vars)
}