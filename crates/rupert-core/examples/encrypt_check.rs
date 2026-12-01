//! Encrypts copies of PDFs and removes the encryption again, to see how
//! many real ones can be rewritten safely. The originals are only read.
//!
//! cargo run -p rupert-core --example encrypt_check -- <pdfium dir> <file or folder>…

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use rupert_core::text::TextExtractor;
use rupert_core::{encrypt, passwords};

fn pdfs(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        for e in std::fs::read_dir(path).into_iter().flatten().flatten() {
            if !e.path().is_symlink() {
                pdfs(&e.path(), out);
            }
        }
    } else if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
    {
        out.push(path.to_path_buf());
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let pdfium = TextExtractor::new(Some(Path::new(&args.next().unwrap())));
    let mut files = Vec::new();
    for a in args {
        pdfs(Path::new(&a), &mut files);
    }
    let dir = std::env::temp_dir().join(format!("rupert-encrypt-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join("copy.pdf");
    passwords::add("check-password");
    let mut results: BTreeMap<String, usize> = BTreeMap::new();
    let (mut before, mut after, mut slowest) = (0u64, 0u64, 0u128);
    for f in &files {
        if std::fs::copy(f, &copy).is_err() {
            continue;
        }
        let size = std::fs::metadata(&copy).map_or(0, |m| m.len());
        let t = Instant::now();
        let result = match encrypt::encrypt(&copy, "check-password", &pdfium) {
            Err(e) => format!("refused: {e}"),
            Ok(()) => {
                slowest = slowest.max(t.elapsed().as_millis());
                before += size;
                after += std::fs::metadata(&copy).map_or(0, |m| m.len());
                match encrypt::remove(&copy, &pdfium) {
                    Ok(()) => "ok".into(),
                    Err(e) => format!("CAN'T REMOVE: {e}"),
                }
            }
        };
        if result != "ok" {
            println!("{result}\n    {}", f.display());
        }
        *results.entry(result).or_default() += 1;
    }
    let _ = std::fs::remove_file(&copy);
    let _ = std::fs::remove_dir_all(dir.join(".rupert"));
    let _ = std::fs::remove_dir(&dir);
    println!("{results:#?}\nsize {before} -> {after}, slowest {slowest} ms");
}
