- build release binary

```shell
cargo build --release
```

- build release wasm binary

```shell
rustup target add wasm32-wasip1
## wasm32-wasip1-threads and wasm32-wasip2 does not work
```

```shell
cargo build --target wasm32-wasip1 --release
```
