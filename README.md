# rlpenc-cli

Encodes nested byte arrays with Ethereum RLP and prints lowercase hex. Tokens are
comma-separated hex strings; brackets group nested lists.

```sh
cargo run --quiet -- 0x01,0x02,0x03
```

Output:

```text
c3010203
```

Invalid hex exits with status 1; missing arguments exit with status 2.

Run the unit tests with `cargo test`.
