# teams light

Reads the Teams log file on Windows and tells a esp32c3 to light up accordingly.


```sh
cd firmware
nix develop
cargo run --release
```


```sh
cd service
nix develop
cargo-xwin build --release --target x86_64-pc-windows-msvc
```


And run on startup.
