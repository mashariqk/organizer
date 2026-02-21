# Organizer

A simple CLI that organizes files in a directory into subfolders named by their creation date (`YYYY-MM-DD`).

## Usage

```bash
cargo run --release -- <directory>
```

### Options

- `--dry-run`: Show what would be moved without touching files.
- `--include-hidden`: Include dotfiles.
- `--no-recursive`: Only organize files directly inside the target directory.
- `--group <mode>`: Choose how to group folders (`yyyy`, `yyyy-mm`, default `yyyy-mm-dd`).

The program will create subdirectories in the target directory based on each file's creation date and move files accordingly.
