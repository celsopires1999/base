pub struct Config {
    pub pattern: String,
    pub files: Vec<String>,
    pub case_insensitive: bool,
}

impl Config {
    pub fn new(args: &[String]) -> Result<Config, String> {
        if args.len() < 3 {
            return Err(format!("Usage: {} pattern file or files [-i]", args[0]));
        }
        let mut case_insensitive = false;
        let mut non_flag_args: Vec<String> = Vec::new();

        // for arg in args.iter().skip(1) {
        for arg in &args[1..] {
            if arg == "-i" {
                case_insensitive = true;
            } else {
                non_flag_args.push(arg.clone());
            }
        }

        if non_flag_args.is_empty() {
            return Err("Error: Pattern not provided.".to_string());
        }

        let pattern = non_flag_args[0].clone();

        if non_flag_args.len() < 2 {
            return Err("Error: No input files provided.".to_string());
        }

        let files = non_flag_args[1..].to_vec();

        Ok(Config {
            pattern,
            files,
            case_insensitive,
        })
    }
}
