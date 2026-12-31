//! Prints openapi.json for `cargo xtask openapi`.

fn main() {
    print!("{}", adapter_http::openapi());
}
