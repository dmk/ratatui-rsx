use std::{
    env,
    ffi::OsStr,
    fs,
    io::{self, Read, Write},
    process::ExitCode,
};

use proc_macro2::TokenStream;

const USAGE: &str = "Usage: ratatui-rsx expand [FILE|-]\n\
    Pass one view! body, including the frame and area, through a file or stdin.";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let path = match args.as_slice() {
        [help] if help == "--help" || help == "-h" => {
            println!("{USAGE}");
            return Ok(());
        }
        [version] if version == "--version" || version == "-V" => {
            println!("ratatui-rsx {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        [expand] if expand == "expand" => OsStr::new("-"),
        [expand, help] if expand == "expand" && (help == "--help" || help == "-h") => {
            println!("{USAGE}");
            return Ok(());
        }
        [expand, path] if expand == "expand" => path.as_os_str(),
        _ => return Err(USAGE.into()),
    };

    let (source, input) = if path == "-" {
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .map_err(|error| format!("<stdin>: {error}"))?;
        ("<stdin>".into(), input)
    } else {
        let source = path.to_string_lossy();
        let input = fs::read_to_string(path).map_err(|error| format!("{source}: {error}"))?;
        (source, input)
    };

    let input = input
        .parse::<TokenStream>()
        .map_err(|error| diagnostic(&source, error.span(), &error))?;
    let block = ratatui_rsx_codegen::expand(input)
        .map_err(|error| diagnostic(&source, error.span(), &error))?;

    // Prettyplease formats Rust files, so wrap the expansion in a function for printing.
    let block: syn::Block = syn::parse2(block).map_err(|error| error.to_string())?;
    let file = syn::parse_quote!(fn draw() #block);
    let formatted = prettyplease::unparse(&file);
    let formatted = formatted
        .strip_prefix("fn draw() ")
        .ok_or_else(|| String::from("could not unwrap the formatted view"))?;
    io::stdout()
        .write_all(formatted.as_bytes())
        .map_err(|error| error.to_string())
}

fn diagnostic(source: &str, span: proc_macro2::Span, error: &dyn std::fmt::Display) -> String {
    let start = span.start();
    format!("{source}:{}:{}: {error}", start.line, start.column + 1)
}
