# Your first pull request, step by step

Never sent a pull request? This walks through one from nothing. It takes about twenty minutes the first time. If you get stuck at any step, open an issue saying which step. That helps us improve this page.

## 1. Install Rust

Follow the instructions at [rustup.rs](https://rustup.rs). When it finishes, open a new terminal and check:

```sh
cargo --version
```

You need Rust 1.78 or newer. An older Cargo cannot read the tools' `Cargo.lock` files and stops with an error about the lock file version. If your version is older, run `rustup update`. If Rust came from your system's package manager instead, install it from rustup.rs as above.

You also need [Git](https://git-scm.com/downloads) and a free GitHub account.

## 2. Fork the repository

On [github.com/sm64rs/sm64rust-community](https://github.com/sm64rs/sm64rust-community), press **Fork**. This makes your own copy, which you can change freely.

## 3. Clone your fork

```sh
git clone https://github.com/YOUR-NAME/sm64rust-community.git
cd sm64rust-community
```

## 4. Run the tests before changing anything

```sh
cargo test --manifest-path tools/tracediff/Cargo.toml
cargo test --manifest-path tools/plant/Cargo.toml
```

Both should end with `test result: ok`. If they do not, stop and open an issue with the output. That is a useful report in itself.

## 5. Make your change on a branch

```sh
git switch -c repeated-tick-test
```

Pick a small task from [CONTRIBUTING.md](../CONTRIBUTING.md), make the change, and run the tests again. A good first change is one new test.

## 6. Commit and push

```sh
git add -A
git commit -m "tracediff: test that a repeated tick is refused"
git push -u origin repeated-tick-test
```

## 7. Open the pull request

GitHub shows a **Compare & pull request** button on your fork. Press it, fill in the template (what changed, how you checked it, what is still uncertain) and submit.

## 8. What happens next

- A reviewer runs the same tests on your pull request and posts the result.
- A reviewer may ask for a smaller example or a change. Push more commits to the same branch and the pull request updates itself.
- When it meets the task's done check, it is merged and you are credited in the history and the issue.

Replies from the `sm64rust` account are written by the project's automation and approved by a maintainer. A person decides what is merged.

[Back to the workshop](../README.md)
