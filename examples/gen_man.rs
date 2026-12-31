// Copyright © 2026 LibMake. All rights reserved.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Writes the manual pages of `libmake` from the definition of its command
//! line, so that they always say what `--help` says.
//!
//! Nothing that it writes is committed; `make man` runs it.
//!
//! ```text
//! cargo run --example gen_man -- [DIRECTORY]
//! ```
//!
//! The pages are `libmake.1` and one for each command, such as
//! `libmake-manual.1`. The default directory is `target/man`.

use clap::Command;
use clap_mangen::Man;
use libmake::cli::command;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// What the definition of the command line does not say about `libmake`.
const PROGRAM: &str = r#".SH EXIT STATUS
.TP
.B 0
.B libmake
ran to its end.
A file that could not be read or a library that could not be written is
only a message on the standard error; the status is 0 all the same.
.TP
.B 1
An argument is wrong, a value of
.B libmake manual
is not valid, or
.I libmake.log
could not be written.
.SH FILES
All of these are in the current directory.
.TP
.I template/
The templates of the files that
.B libmake
writes.
It downloads some of those that are missing from the repository of
.B libmake
on GitHub, but not those for GitHub Actions, and without them it cannot
finish a library.
Run it in a clone of that repository, which has them all.
.TP
.I libmake.log
A log of the last run.
.SH EXAMPLES
Write the library that a file describes, in a clone of the repository:
.PP
.EX
$ libmake file \-\-yaml tests/data/mylibrary.yaml
.EE
.PP
Write the library
.B hello
into the directory
.IR hello :
.PP
.EX
$ libmake manual \-\-name hello \-\-output hello \e
    \-\-rustversion 1.89.0 \e
    \-\-repository https://github.com/example/hello.git
.EE
.SH REPORTING BUGS
Report a bug at <https://github.com/sebastienrousseau/libmake/issues>.
.SH SEE ALSO
.BR cargo (1),
.BR libmake\-file (1),
.BR libmake\-manual (1)
.PP
The documentation of the library: <https://docs.rs/libmake>
"#;

/// What stands at the end of the page of each command of `libmake`.
const COMMAND: &str = r#".SH SEE ALSO
.BR libmake (1)
for the exit status, the files, examples and where to report bugs
"#;

/// Writes the page of `cmd` into `out`, with `sections` at its end.
fn write_page(
    cmd: Command,
    sections: &str,
    out: &Path,
) -> io::Result<()> {
    let has_commands = cmd.has_subcommands();
    let man = Man::new(cmd)
        .source(concat!("libmake ", env!("CARGO_PKG_VERSION")))
        // clap_mangen does not quote an empty date, and man would take the
        // source for it.
        .date(" ")
        .manual("User Commands");
    let mut page = Vec::new();
    man.render_title(&mut page)?;
    man.render_name_section(&mut page)?;
    man.render_synopsis_section(&mut page)?;
    man.render_description_section(&mut page)?;
    man.render_options_section(&mut page)?;
    if has_commands {
        man.render_subcommands_section(&mut page)?;
    }
    page.extend_from_slice(sections.as_bytes());

    let path = out.join(man.get_filename());
    fs::write(&path, page)?;
    println!("wrote {}", path.display());
    Ok(())
}

fn main() -> io::Result<()> {
    let out = env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/man"), PathBuf::from);
    fs::create_dir_all(&out)?;

    let mut program = command().disable_help_subcommand(true);
    program.build();
    for command in program.get_subcommands().cloned() {
        write_page(command, COMMAND, &out)?;
    }
    write_page(program, PROGRAM, &out)
}
