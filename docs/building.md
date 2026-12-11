# Building a PDF

`cursus build <target>` renders a target to LaTeX, writes the `.tex` file, then
compiles it to PDF. Pass `--tex-only` to stop after the first step.

```sh
cd examples/valid
cargo run -p cursus-cli -- build acme-swe
```

```
built acme-swe -> output/acme-swe.pdf
```

Both files stay in the output directory: `acme-swe.tex` for inspection and
`acme-swe.pdf` for the application. Auxiliary files (`.aux`, `.log`, `.fls`,
`latexmk` state) are removed after a successful build.

## Output path

- Default: `output/<target>.pdf` next to the project root.
- `--output <directory>`: writes `<directory>/<target>.pdf`.
- `--output <file>.pdf` or `--output <file>.tex`: writes `<file>.pdf`.

The `.tex` file uses the same path with a `.tex` extension. Parent directories
are created. `--json` reports both paths:

```json
{
  "ok": true,
  "command": "build",
  "data": {
    "target": "acme-swe",
    "tex": "output/acme-swe.tex",
    "pdf": "output/acme-swe.pdf"
  }
}
```

## LaTeX without a PDF

`cursus build <target> --tex-only` renders the document and writes the `.tex`
file, then stops before looking for a LaTeX compiler. It succeeds on a machine
with no TeX distribution installed, which is useful for inspecting or diffing
the source, for an external pipeline, and for CI:

```sh
cd examples/valid
cargo run -p cursus-cli -- build acme-swe --tex-only
```

```
rendered acme-swe -> output/acme-swe.tex
```

The file is byte-identical to the one a normal build writes. Output paths keep
the same rules as a PDF build, with a `.tex` extension:

- Default: `output/<target>.tex`.
- `--output <directory>`: writes `<directory>/<target>.tex`.
- `--output <file>.tex`: writes exactly that file.
- `--output <file>.pdf`: writes the sibling `<file>.tex`.

Machine output reports `target` and `tex` only; there is no `pdf` field in this
mode:

```json
{
  "ok": true,
  "command": "build",
  "data": {
    "target": "acme-swe",
    "tex": "output/acme-swe.tex"
  }
}
```

`--tex-only` bypasses compiler detection entirely, so `CURSUS_LATEX` is not
read in this mode.

## Compiler choice

Cursus does not bundle a TeX distribution. It finds, in order:

1. `tectonic`
2. `latexmk -pdf`
3. `pdflatex`

`CURSUS_LATEX=tectonic`, `CURSUS_LATEX=latexmk` or `CURSUS_LATEX=pdflatex`
pins one when several are installed. When the variable is set, Cursus never
falls back to another engine:

- An unknown value fails with
  `CURSUS_LATEX=foo is invalid; use tectonic, latexmk or pdflatex`.
- A known value whose binary is not on `PATH` fails with
  `CURSUS_LATEX=pdflatex is set but pdflatex was not found on PATH`.

Both are build failures (exit code `4`), so a pinned compiler is either the one
that runs or the build stops.

This is a deliberate trade-off:

- **Tectonic first.** It is a single executable that downloads a pinned bundle,
  so the toolchain is easy to install and does not depend on a system TeX
  layout. A user who already has it gets reproducible builds without extra
  configuration.
- **TeX Live and MiKTeX next.** Most LaTeX users already have `pdflatex` or
  `latexmk`; requiring Tectonic anyway would duplicate hundreds of megabytes.
- **No library dependency.** Linking a TeX engine into Cursus would make the
  binary and the dependency tree much larger, and the desktop app can reuse a
  system compiler just as easily.
- **The `.tex` is the contract.** Rendering is independent of the compiler, so
  golden tests cover the deterministic document and the PDF step is a thin
  adapter.

Install one of:

```sh
# macOS
brew install tectonic
# or a full TeX distribution
brew install --cask mactex-no-gui

# Debian/Ubuntu
sudo apt install texlive-latex-recommended latexmk
# or
cargo install tectonic

# Windows
winget install tectonic  # or install MiKTeX/TeX Live
```

The classic template only needs `fontenc`, `geometry` and `hyperref`, all part
of every standard distribution and the default Tectonic bundle.

## Failures

- Exit code `4` (`build_failed`) means the compiler was missing, `CURSUS_LATEX`
  was invalid or named an engine that is not installed, or LaTeX failed. The
  error includes the tail of the compiler output when a compiler ran.
- Exit code `1` (`invalid_data` or `target_not_found`) means the project did not
  validate, or the target name does not exist. Nothing is written in that case.
- Exit code `3` (`io_error`) means a file or directory could not be read or
  written.

The `.tex` file is written before compilation, so if LaTeX fails you can inspect
the exact source and run the compiler by hand:

```sh
pdflatex -interaction=nonstopmode -halt-on-error output/acme-swe.tex
```

## Determinism and tests

Rendering contains no timestamps, absolute paths or environment-dependent
ordering. `crates/render/tests/classic.rs` checks:

- the ten LaTeX special characters are escaped;
- rendering the same target twice is byte-identical;
- the output matches `crates/render/tests/golden/acme-swe.tex`;
- a PDF starts with `%PDF` when a compiler is available.

CI does not install LaTeX. The golden `.tex` test always runs; the PDF test
skips with a message when no compiler is present. Run it locally with any engine
installed to cover the whole pipeline.

To update the golden file after an intentional template change:

```sh
UPDATE_GOLDEN=1 cargo test -p cursus-render classic_template_matches_the_golden_file
```
