
Add new lib (crate) into project.

1. modified the Cargo.toml

```toml
[package]
name = "guess_game"
version = "0.1.0"
edition = "2021"

[dependencies]
rand = "0.8.5" <--add lib here-->

```

- Run `cargo build` or `cargo run` to fetch the `crate`


2. use `cargo add ...` command to add  `crate`

-> the latest version

```
cargo add rand 
```

-> With the target version 

```
cargo add rand@0.8.5
```

By default, the `crate` is from `crates.io`

3. use `cargo update` to update the crate version locked on `Cargo.lock`





