use indoc::indoc;
use crate::cli::ProjectType;
use std::fmt::Write;

pub fn gitignore() -> &'static str {
    indoc! { "
        /build/
        .clangd
        .cache/
        compile_commands.json
    " }
}

pub fn readme(name: &str, project_type: ProjectType) -> String {
    format!(
        indoc! { "
            # {}

            Type: {:?}

            ## Build
            bash build.sh
        " },
        name, project_type
    )
}

pub fn main_c(project_type: ProjectType) -> &'static str {
    match project_type {
        ProjectType::Native => indoc! { "
            #include <stdio.h>

            int main(void) {
                printf(\"Native project initialized.\\n\");
                return 0;
            }
        " },
        ProjectType::Web => indoc! { "
            #include <stdint.h>

            __attribute__((used))
            uint32_t calculate(uint32_t a, uint32_t b) {
                return a + b;
            }
        " },
        ProjectType::Kernel => indoc! { "
            #include <stdint.h>

            void _start(void) {
                while (1) {
                    __asm__ volatile (\"nop\");
                }
            }
        " },
    }
}

pub fn build_sh(name: &str, project_type: ProjectType) -> String {
    match project_type {
        ProjectType::Native => format!(
            indoc! { "
                #!/usr/bin/env bash
                set -euo pipefail

                CC=\"${{CC:-clang}}\"
                CFLAGS=\"-Wall -Wextra -std=c11 -O2\"

                mkdir -p build
                $CC $CFLAGS src/main.c -o build/{}
            " },
            name
        ),
        ProjectType::Web => indoc! { "
            #!/usr/bin/env bash
            set -euo pipefail

            mkdir -p build
            emcc -O3 --no-entry -s EXPORTED_FUNCTIONS=['_calculate'] \\
                src/main.c -o build/module.wasm
        " }.to_string(),
        ProjectType::Kernel => indoc! { "
            #!/usr/bin/env bash
            set -euo pipefail

            CC=\"${CC:-clang}\"
            CFLAGS=\"-ffreestanding -nostdlib -nostdinc -O2\"

            mkdir -p build
            $CC $CFLAGS src/kernel.c -o build/kernel.elf
        " }.to_string(),
    }
}

pub fn clangd(name: &str, project_type: ProjectType, clang_resource_dir: Option<String>) -> String {
    let mut s = String::with_capacity(512);
    
    let _ = writeln!(s, "CompileFlags:");
    let _ = writeln!(s, "  Add: [");
    let _ = writeln!(s, "    \"-I{}/include\",", name);
    let _ = writeln!(s, "    \"-I{}/src\",", name);
    let _ = writeln!(s, "    \"-Wall\",");
    let _ = writeln!(s, "    \"-Wextra\",");
    let _ = writeln!(s, "    \"-std=c11\",");

    if let Some(res_dir) = clang_resource_dir {
        let _ = writeln!(s, "    \"-isystem\", \"{}\",", res_dir);
    }

    match project_type {
        ProjectType::Kernel => {
            let _ = writeln!(s, "    \"-ffreestanding\",");
            let _ = writeln!(s, "    \"-nostdlib\",");
            let _ = writeln!(s, "    \"-nostdinc\"");
        }
        ProjectType::Web => {
            let _ = writeln!(s, "    \"-DEMSCRIPTEN\",");
            let _ = writeln!(s, "    \"--target=wasm32-unknown-emscripten\"");
        }
        ProjectType::Native => {
            let _ = writeln!(s, "    \"-O2\"");
        }
    }

    s.push_str("  ]\n");
    s.push_str(indoc! { "
          Remove: [\"-mllvm\", \"--sysroot=*\", \"-isysroot*\"]

        Diagnostics:
          UnusedIncludes: Strict
          MissingIncludes: Strict

        Index:
          Background: Build

        InlayHints:
          Enabled: Yes
    " });

    s
}
