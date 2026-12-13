//! `code-shape <file.rs>…` prints a JSON array with the shape of each file.
//! Called by `app/scripts/quality/`.
#![forbid(unsafe_code)]

use std::error::Error;
use std::path::Path;

/// A file of only tests: in a `tests` folder, or a module file `tests.rs`.
fn only_tests(file: &str) -> bool {
    let path = Path::new(file);
    path.components().any(|c| c.as_os_str() == "tests")
        || path.file_name().is_some_and(|n| n == "tests.rs")
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut shapes = Vec::new();
    for file in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&file)?;
        let shape = code_shape::shape(&file, &source, only_tests(&file))
            .map_err(|e| format!("{file}: {e}"))?;
        shapes.push(shape);
    }
    println!("{}", serde_json::to_string(&shapes)?);
    Ok(())
}
