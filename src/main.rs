use std::path::PathBuf;

use clap::{Parser, Subcommand};
use eframe::egui;
use remove_pdf_password::{unlock_batch, UnlockOptions};

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Cli {
        #[arg(required = true)]
        inputs: Vec<PathBuf>,
        #[arg(short, long)]
        output_dir: Option<PathBuf>,
        #[arg(short, long)]
        password: Option<String>,
        #[arg(long)]
        ask_password: bool,
        #[arg(long)]
        overwrite: bool,
    },
    Gui,
}

fn main() -> eframe::Result {
    let args = Args::parse();

    match args.command.unwrap_or(Commands::Gui) {
        Commands::Cli {
            inputs,
            output_dir,
            password,
            ask_password,
            overwrite,
        } => {
            run_cli(inputs, output_dir, password, ask_password, overwrite);
            Ok(())
        }
        Commands::Gui => run_gui(),
    }
}

fn run_cli(
    inputs: Vec<PathBuf>,
    output_dir: Option<PathBuf>,
    password: Option<String>,
    ask_password: bool,
    overwrite: bool,
) {
    let password = if ask_password {
        rpassword::prompt_password("PDF password: ").ok()
    } else {
        password
    };

    let options = UnlockOptions {
        inputs,
        output_dir: output_dir.unwrap_or_else(|| PathBuf::from("unlocked")),
        password: password.filter(|value| !value.is_empty()),
        overwrite,
    };

    match unlock_batch(&options) {
        Ok(results) => {
            for result in results {
                println!("{} -> {}", result.input.display(), result.output.display());
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}

fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Remove PDF Password",
        options,
        Box::new(|_| Ok(Box::new(GuiApp::default()))),
    )
}

#[derive(Default)]
struct GuiApp {
    inputs: Vec<PathBuf>,
    output_dir: String,
    password: String,
    overwrite: bool,
    status: String,
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        for file in ctx.input(|input| input.raw.dropped_files.clone()) {
            if let Some(path) = file.path {
                self.inputs.push(path);
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Remove PDF Password");

            ui.horizontal(|ui| {
                if ui.button("Add PDFs").clicked() {
                    if let Some(files) = rfd::FileDialog::new()
                        .add_filter("PDF", &["pdf"])
                        .pick_files()
                    {
                        self.inputs.extend(files);
                    }
                }

                if ui.button("Add Folder").clicked() {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        self.inputs.push(folder);
                    }
                }

                if ui.button("Clear").clicked() {
                    self.inputs.clear();
                    self.status.clear();
                }
            });

            ui.separator();

            egui::ScrollArea::vertical()
                .max_height(160.0)
                .show(ui, |ui| {
                    if self.inputs.is_empty() {
                        ui.label("Drop PDFs here or add files.");
                    }

                    for input in &self.inputs {
                        ui.label(input.display().to_string());
                    }
                });

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Output");
                ui.text_edit_singleline(&mut self.output_dir);
                if ui.button("Choose").clicked() {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        self.output_dir = folder.display().to_string();
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("Password");
                ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
            });

            ui.checkbox(&mut self.overwrite, "Overwrite existing files");

            if ui.button("Unlock").clicked() {
                self.unlock();
            }

            if !self.status.is_empty() {
                ui.separator();
                ui.label(&self.status);
            }
        });
    }
}

impl GuiApp {
    fn unlock(&mut self) {
        if self.inputs.is_empty() {
            self.status = "Add at least one PDF or folder.".to_string();
            return;
        }

        let output_dir = if self.output_dir.trim().is_empty() {
            PathBuf::from("unlocked")
        } else {
            PathBuf::from(self.output_dir.trim())
        };

        let options = UnlockOptions {
            inputs: self.inputs.clone(),
            output_dir,
            password: (!self.password.is_empty()).then(|| self.password.clone()),
            overwrite: self.overwrite,
        };

        self.status = match unlock_batch(&options) {
            Ok(results) => format!("Unlocked {} PDF(s).", results.len()),
            Err(error) => format!("Error: {error}"),
        };
    }
}
