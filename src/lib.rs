use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

use lopdf::Document;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UnlockError {
    #[error("input does not exist: {0}")]
    MissingInput(PathBuf),
    #[error("no PDF files found")]
    NoPdfFiles,
    #[error("could not create output directory {path}: {source}")]
    CreateOutputDir {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("could not unlock {input}: {message}")]
    UnlockFailed { input: PathBuf, message: String },
    #[error("I/O error for {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

#[derive(Debug, Clone)]
pub struct UnlockOptions {
    pub inputs: Vec<PathBuf>,
    pub output_dir: PathBuf,
    pub password: Option<String>,
    pub overwrite: bool,
}

#[derive(Debug, Clone)]
pub struct UnlockResult {
    pub input: PathBuf,
    pub output: PathBuf,
}

pub fn unlock_batch(options: &UnlockOptions) -> Result<Vec<UnlockResult>, UnlockError> {
    let pdfs = collect_pdfs(&options.inputs)?;

    fs::create_dir_all(&options.output_dir).map_err(|source| UnlockError::CreateOutputDir {
        path: options.output_dir.clone(),
        source,
    })?;

    let mut results = Vec::with_capacity(pdfs.len());
    for input in pdfs {
        let output = output_path(&input, &options.output_dir, options.overwrite);
        unlock_one(&input, &output, options.password.as_deref())?;
        results.push(UnlockResult { input, output });
    }

    Ok(results)
}

pub fn collect_pdfs(inputs: &[PathBuf]) -> Result<Vec<PathBuf>, UnlockError> {
    let mut pdfs = Vec::new();

    for input in inputs {
        if !input.exists() {
            return Err(UnlockError::MissingInput(input.clone()));
        }

        if input.is_dir() {
            for entry in fs::read_dir(input).map_err(|source| UnlockError::Io {
                path: input.clone(),
                source,
            })? {
                let path = entry
                    .map_err(|source| UnlockError::Io {
                        path: input.clone(),
                        source,
                    })?
                    .path();
                if is_pdf(&path) {
                    pdfs.push(path);
                }
            }
        } else if is_pdf(input) {
            pdfs.push(input.clone());
        }
    }

    if pdfs.is_empty() {
        return Err(UnlockError::NoPdfFiles);
    }

    pdfs.sort();
    pdfs.dedup();
    Ok(pdfs)
}

fn unlock_one(input: &Path, output: &Path, password: Option<&str>) -> Result<(), UnlockError> {
    let password = password.unwrap_or("");
    let mut doc = Document::load_with_password(input, password).map_err(|error| {
        UnlockError::UnlockFailed {
            input: input.to_path_buf(),
            message: error.to_string(),
        }
    })?;

    doc.save(output).map_err(|source| UnlockError::Io {
        path: output.to_path_buf(),
        source,
    })?;
    Ok(())
}

fn output_path(input: &Path, output_dir: &Path, overwrite: bool) -> PathBuf {
    let stem = input
        .file_stem()
        .map(OsString::from)
        .unwrap_or_else(|| OsString::from("unlocked"));
    let mut output = output_dir.join(stem);
    output.set_extension("unlocked.pdf");

    if overwrite || !output.exists() {
        return output;
    }

    for index in 1.. {
        let file_name = input
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(|stem| format!("{stem}.unlocked-{index}.pdf"))
            .unwrap_or_else(|| format!("unlocked-{index}.pdf"));
        let candidate = output_dir.join(file_name);
        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!()
}

fn is_pdf(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_pdf_files_one_level_deep() {
        let root =
            std::env::temp_dir().join(format!("remove-pdf-password-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("a.pdf"), b"pdf").unwrap();
        fs::write(root.join("b.txt"), b"txt").unwrap();
        fs::create_dir_all(root.join("nested")).unwrap();
        fs::write(root.join("nested").join("c.pdf"), b"pdf").unwrap();

        let found = collect_pdfs(&[root.clone()]).unwrap();

        assert_eq!(found, vec![root.join("a.pdf")]);
        let _ = fs::remove_dir_all(root);
    }
}
