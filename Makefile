# SPDX-License-Identifier: Apache-2.0 OR MIT
#
#   make            - build the program
#   make test       - run all tests
#   make man        - write the manual pages to target/man
#   make install    - install libmake and its manual pages under PREFIX
#   make uninstall  - remove what install put there
#   make man-check  - install into an empty folder, check the pages there

PREFIX  ?= /usr/local
BINDIR  ?= $(PREFIX)/bin
MANDIR  ?= $(PREFIX)/share/man/man1
INSTALL ?= install

.PHONY: all test man install uninstall man-check

all:
	cargo build --release --bin libmake

test:
	cargo test

# The pages come from the definition of the command line
# (examples/gen_man.rs); nothing generated is committed.
man:
	rm -rf target/man
	cargo run --quiet --example gen_man -- target/man

install: all man
	$(INSTALL) -d "$(DESTDIR)$(BINDIR)" "$(DESTDIR)$(MANDIR)"
	$(INSTALL) -m 755 target/release/libmake "$(DESTDIR)$(BINDIR)/libmake"
	$(INSTALL) -m 644 target/man/*.1 "$(DESTDIR)$(MANDIR)"

uninstall:
	rm -f "$(DESTDIR)$(BINDIR)/libmake" "$(DESTDIR)$(MANDIR)/libmake.1" \
	  "$(DESTDIR)$(MANDIR)/libmake-file.1" \
	  "$(DESTDIR)$(MANDIR)/libmake-manual.1"

man-check:
	rm -rf target/stage
	$(MAKE) DESTDIR=target/stage PREFIX=/usr install
	./scripts/check-man.sh target/stage/usr
