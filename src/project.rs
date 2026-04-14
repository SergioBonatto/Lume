use anyhow::{Result, Context, anyhow};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use colored::*;
use crate::cli::{Args, ProjectType};
use crate::templates;

pub struct ProjectBuilder<'a> {
    args: &'a Args,
    project_path: PathBuf,
}

impl<'a> ProjectBuilder<'a> {
    pub fn new(args: &'a Args) -> Self {
        Self { 
            args,
            project_path: PathBuf::from(&args.name),
        }
    }

    fn validate_project_name(&self) -> Result<()> {
        let path = Path::new(&self.args.name);

        if path.is_absolute() {
            return Err(anyhow!("Absolute paths are not allowed: {}", self.args.name));
        }

        for component in path.components() {
            match component {
                std::path::Component::Normal(_) => {},
                std::path::Component::CurDir => {},
                _ => return Err(anyhow!("Invalid project name: path traversal not allowed")),
            }
        }

        let name = self.args.name.as_str();
        if name.chars().any(|c| matches!(c, ';' | '&' | '|' | '$' | '`' | '>' | '<' | '(' | ')' | '\"' | '\'')) {
            return Err(anyhow!("Project name contains illegal characters"));
        }

        Ok(())
    }

    pub fn run(&self) -> Result<()> {
        self.validate_project_name()?;

        if self.args.dry_run {
            println!("{}", "DRY RUN: No changes will be made".yellow().bold());
        }

        if self.project_path.exists() && !self.args.force && !self.args.dry_run {
            return Err(anyhow!("Directory exists: {} (use --force to overwrite)", self.args.name));
        }

        println!("{} Init: {} ({:?})", "INFO ".blue(), self.args.name, self.args.project_type);

        let src_path = self.project_path.join("src");
        let include_path = self.project_path.join("include");

        self.make_dir(&src_path)?;
        self.make_dir(&include_path)?;

        self.generate_common(&include_path)?;
        self.generate_specific(&src_path)?;

        println!("{} Done.", "INFO ".blue());
        Ok(())
    }

    fn make_dir(&self, path: &Path) -> Result<()> {
        if self.args.dry_run {
            println!("--- DRY RUN: mkdir -p {:?} ---", path);
        } else {
            fs::create_dir_all(path).with_context(|| format!("Failed to create directory {:?}", path))?;
        }
        Ok(())
    }

    fn write_file(&self, path: &Path, content: &str) -> Result<()> {
        if self.args.dry_run {
            println!("\n--- DRY RUN: write {:?} ---", path);
            println!("{}", content);
        } else {
            fs::write(path, content).with_context(|| format!("Failed to write file {:?}", path))?;
        }
        Ok(())
    }

    fn make_executable(&self, path: &Path) -> Result<()> {
        if self.args.dry_run {
            println!("--- DRY RUN: chmod +x {:?} ---", path);
        } else {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(path)?.permissions();
                perms.set_mode(0o755);
                fs::set_permissions(path, perms).with_context(|| format!("Failed to set executable permissions on {:?}", path))?;
            }
        }
        Ok(())
    }

    fn generate_common(&self, include_path: &Path) -> Result<()> {
        self.write_file(&self.project_path.join(".gitignore"), templates::gitignore())?;
        self.write_file(&include_path.join(".gitkeep"), "")?;
        self.write_file(
            &self.project_path.join("README.md"),
            &templates::readme(&self.args.name, self.args.project_type)
        )?;

        let clang_res = self.get_clang_resource_dir();
        self.write_file(
            &self.project_path.join(".clangd"),
            &templates::clangd(&self.args.name, self.args.project_type, clang_res)
        )?;

        Ok(())
    }

    fn generate_specific(&self, src_path: &Path) -> Result<()> {
        let (file_name, source_content) = match self.args.project_type {
            ProjectType::Kernel => ("kernel.c", templates::main_c(ProjectType::Kernel)),
            _ => ("main.c", templates::main_c(self.args.project_type)),
        };

        self.write_file(&src_path.join(file_name), source_content)?;

        let build_sh_path = self.project_path.join("build.sh");
        self.write_file(&build_sh_path, &templates::build_sh(&self.args.name, self.args.project_type))?;
        self.make_executable(&build_sh_path)?;

        Ok(())
    }

    fn get_clang_resource_dir(&self) -> Option<String> {
        let output = Command::new("clang")
            .arg("-print-resource-dir")
            .output()
            .ok()?;

        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if path.is_empty() {
                None
            } else {
                Some(format!("{}/include", path))
            }
        } else {
            None
        }
    }
}
