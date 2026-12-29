# Contributing

Thanks for helping. Barre is small and free, so keep changes small too.

## Report or suggest

[Open an issue](https://github.com/leifiyoo/Barre/issues/new/choose). Everything
there is public: leave out passwords, addresses and mail content. Security
problems go [privately](SECURITY.md).

## Change the code

1. For anything bigger than a fix, open an issue first.
2. Fork the repository and make a branch.
3. Build it as the [README](README.md#build-it) says.
4. Before you open the pull request, both must pass:

   ```sh
   cargo test --workspace
   cargo clippy --workspace --all-targets
   ```

5. For anything visible, run `cargo build -p barre-worker`, then
   `cargo run -p barre -- --demo`, and look at it in light and dark.

One commit per step, with a subject that names the result. Everything is in
English. Text on screen has to be in every language file, see
[AGENTS.md](AGENTS.md), which also has the code rules. Agents follow it too.

## Who can do what

| | Anyone | Maintainer (`@leifiyoo`) |
| --- | --- | --- |
| Open issues and pull requests | yes | yes |
| Review and comment | yes | yes |
| Push to `main`, merge | no | yes |
| Make releases | no | yes |

Nobody can force-push or delete `main`. Release tags cannot be moved or deleted
without the maintainer.

## License

Your contribution is under [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at the user's choice, like the rest of Barre.
