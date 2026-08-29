# Rust-cliqsolve
A quadratic equation solver written in Rust.
Solves equations in the form `ax² + bx + c = 0` and outputs exact results using fractions, square roots, and complex numbers.
## Usage
```sh
cargo run -p qsolve -- <a> <b> <c>
```
Inputs can be integers, fractions (`1/2`), or decimals (`5.34`).
## Examples
```sh
$ cargo run -p qsolve -- 1 -5 6
```
```text
this quadratic has two real solutions:
      3 ± 1
```
```sh
$ cargo run -p qsolve -- 4 -4 5
```
```text
this quadratic has complex solutions:
      1/2 ± 1i
```
```sh
$ cargo run -p qsolve -- 1/2 -1/3 5/6
```
```text
this quadratic has complex solutions:
      1/3 ± (1/3)i√14
```
