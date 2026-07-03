# remove-pdf-password

Local Rust tool for removing passwords from PDF files you are allowed to unlock.

It provides:

- CLI batch mode
- GUI batch mode
- optional password prompt
- output to a chosen folder

PDF unlocking is handled in Rust with `lopdf`; no external `qpdf` install is required.

## CLI

```powershell
cargo run -- cli file1.pdf file2.pdf --password "secret" --output-dir unlocked
```

Prompt for the password instead of passing it on the command line:

```powershell
cargo run -- cli docs --ask-password --output-dir unlocked
```

Directories are scanned for `*.pdf` files one level deep.

## GUI

```powershell
cargo run
```

or:

```powershell
cargo run -- gui
```

Drag PDF files into the window or use the file picker.
