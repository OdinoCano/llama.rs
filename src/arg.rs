use std::collections::HashMap;
use std::string::String;
use std::vec::Vec;

pub struct Arg {
    pub long: String,
    pub short: Option<char>,
    pub description: String,
    pub value_hint: Option<String>,
    pub required: bool,
    pub default_value: Option<String>,
}

impl Arg {
    pub fn new(long: &str) -> Self {
        Arg {
            long: long.to_string(),
            short: None,
            description: String::new(),
            value_hint: None,
            required: false,
            default_value: None,
        }
    }

    pub fn short(mut self, c: char) -> Self {
        self.short = Some(c);
        self
    }

    pub fn description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    pub fn value_hint(mut self, hint: &str) -> Self {
        self.value_hint = Some(hint.to_string());
        self
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn default(mut self, value: &str) -> Self {
        self.default_value = Some(value.to_string());
        self
    }
}

pub struct ArgParser {
    args: Vec<Arg>,
    program_name: String,
    description: String,
}

impl ArgParser {
    pub fn new(name: &str) -> Self {
        ArgParser {
            args: vec![],
            program_name: name.to_string(),
            description: String::new(),
        }
    }

    pub fn description(mut self, desc: &str) -> Self {
        self.description = desc.to_string();
        self
    }

    pub fn arg(mut self, arg: Arg) -> Self {
        self.args.push(arg);
        self
    }

    pub fn parse(&self, argv: &[String]) -> Result<HashMap<String, String>, String> {
        let mut result = HashMap::new();
        let mut i = 1;

        while i < argv.len() {
            let arg = &argv[i];

            if arg == "--help" || arg == "-h" {
                return Err("help".to_string());
            }

            if arg.starts_with("--") {
                let key = arg[2..].to_string();
                if let Some(eq_pos) = key.find('=') {
                    let name = key[..eq_pos].to_string();
                    let value = key[eq_pos + 1..].to_string();
                    result.insert(name, value);
                } else if i + 1 < argv.len() && !argv[i + 1].starts_with('-') {
                    result.insert(key, argv[i + 1].clone());
                    i += 1;
                } else {
                    result.insert(key, "true".to_string());
                }
            } else if arg.starts_with('-') {
                let key = arg[1..].to_string();
                if let Some(short_arg) = self.args.iter().find(|a| a.short == key.chars().next()) {
                    if i + 1 < argv.len() && !argv[i + 1].starts_with('-') {
                        result.insert(short_arg.long.clone(), argv[i + 1].clone());
                        i += 1;
                    } else {
                        result.insert(short_arg.long.clone(), "true".to_string());
                    }
                }
            } else {
                result.insert("_".to_string(), arg.clone());
            }
            i += 1;
        }

        for arg in &self.args {
            if arg.required && !result.contains_key(&arg.long) {
                return Err(format!("Required argument --{} is missing", arg.long));
            }
            if let Some(default) = &arg.default_value {
                result.entry(arg.long.clone()).or_insert_with(|| default.clone());
            }
        }

        Ok(result)
    }

    pub fn print_help(&self) {
        println!("Usage: {}", self.program_name);
        if !self.description.is_empty() {
            println!("\n{}", self.description);
        }
        println!("\nOptions:");
        for arg in &self.args {
            let mut opt = format!("  --{}", arg.long);
            if let Some(s) = arg.short {
                opt.push_str(&format!(", -{}", s));
            }
            if let Some(hint) = &arg.value_hint {
                opt.push_str(&format!(" <{}>", hint));
            }
            println!("{}", opt);
            if !arg.description.is_empty() {
                println!("    {}", arg.description);
            }
            if let Some(default) = &arg.default_value {
                println!("    (default: {})", default);
            }
        }
    }
}

pub fn add_common_args(parser: ArgParser) -> ArgParser {
    parser
        .arg(Arg::new("model").short('m').value_hint("MODEL").description("Model path").required())
        .arg(Arg::new("n-predict").short('n').value_hint("N").description("Number of tokens to predict").default("128"))
        .arg(Arg::new("temperature").short('t').value_hint("TEMPERATURE").description("Temperature").default("0.7"))
        .arg(Arg::new("top-p").value_hint("P").description("Top-p sampling").default("0.9"))
        .arg(Arg::new("top-k").value_hint("K").description("Top-k sampling").default("40"))
        .arg(Arg::new("repeat-penalty").value_hint("R").description("Repeat penalty").default("1.1"))
        .arg(Arg::new("threads").value_hint("N").description("Number of threads").default("4"))
        .arg(Arg::new("prompt").short('p').value_hint("PROMPT").description("Prompt"))
        .arg(Arg::new("file").short('f').value_hint("FILE").description("File to read prompt from"))
        .arg(Arg::new("interactive").short('i').description("Interactive mode"))
        .arg(Arg::new("verbose").short('v').description("Verbose output"))
        .arg(Arg::new("seed").value_hint("SEED").description("Random seed"))
        .arg(Arg::new("help").short('h').description("Show this help message"))
}