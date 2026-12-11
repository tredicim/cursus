# AGENTS.md

Cursus builds a tailored CV from YAML files. The tool never calls an LLM: you
read the job posting and edit the files, `cursus` validates and renders them.

## Layout

```
data/**/*.yaml     one entry per file (experience, project, education, ...)
targets/*.yaml     one CV per file: which entries, which variants, in what order
```

- A target includes entries by their `id` field, not by file name.
- Each entry has named `variants` (framings of the same work). An include
  without `variant` uses `default`.
- The target's file name is its command-line name: `targets/acme-swe.yaml` is
  `acme-swe`.
- Output goes to `output/`.

Fields and rules are in [docs/data-model.md](docs/data-model.md). `schema.json`
describes both file types.

## Commands

Run from a project root. In this repository, try them in `examples/valid/`.

```sh
cargo run -p cursus-cli -- list
cargo run -p cursus-cli -- list --tag backend
cargo run -p cursus-cli -- validate
cargo run -p cursus-cli -- build acme-swe --tex-only
cargo run -p cursus-cli -- build acme-swe
```

The last one needs Tectonic, `latexmk` or `pdflatex`; see
[docs/building.md](docs/building.md).

Add `--json` to read results reliably, and check `ok` and `error.code` instead
of matching messages. `schema` prints the JSON Schema itself.

## Tailoring a CV

1. `list --json` to see entry ids, tags and variants.
2. Edit a file in `targets/`. Add a variant to an entry if none fits.
3. `validate`, and fix every reported issue.
4. `build <target>`.

Only describe work the person actually did. Do not invent entries, numbers or
skills to match a posting.
