# Phantom

Run a small agent-generated shell task in a disposable, resource-limited Docker workspace.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run -- plan 'echo hello > note'
docker pull alpine:3.22
cargo run -- run 'echo hello > note; cat note'
```

Inspect the launch policy with plan. Run requires Docker and a local Alpine image. The scratch space starts empty. Review the printed file inventory before the container disappears. No host mounts, networking or package downloads. Output goes directly to your terminal. Use reviewed tasks only and keep secrets out of arguments. Containers share a kernel and are unsuitable for hostile code.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.

## Community

[Join the Discord](https://discord.gg/yzRuSd8bgT) for setup help, troubleshooting and ideas. Mention **Phantom** in **#app-support**. Use GitHub Issues for reproducible bugs and report security concerns privately.
