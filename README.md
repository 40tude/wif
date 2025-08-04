## Intro
wif = Word in Files

Search for a word in files with a specific extension.

Usage: wif.exe [OPTIONS] --word <WORD> --ext <EXT>

Options:
* -w, --word <WORD>  Word to search for
* -x, --ext <EXT>    Extension to filter files by (e.g. rs, txt)
* -a, --all          Show all matching lines (default: only the first one)
* -i, --ignore-case  Ignore case when searching (default: case-sensitive)
* -h, --help         Print help
* -V, --version      Print version



## Notes
```
cargo add clap --features derive
cargo add walkdir

```

Review
```
src/main.rs
src/lib.rs
src/search.rs
```







## First execution
cargo run -- -w fn -x rs
cargo run -- -w Fn -x rs -a -i

## First Test
```Powershell
cargo test
```


## Install
```Powershell
cargo install --path .
```









## About contributions
This project is developed for personal and educational purposes. Feel free to explore and use it to enhance your own learning in Rust and algorithm.

Given the nature of the project, external contributions are not actively sought nor encouraged. However, constructive feedback aimed at improving the project (in terms of speed, accuracy, comprehensiveness, etc.) is welcome. Please note that this project is being created as a hobby and is unlikely to be maintained once my initial goal has been achieved.