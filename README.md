# SM64Rust

**How do you move a game to Rust without changing how it feels?**

[Try the five-minute Rust lab](lab/README.md) · [Pick a first task](CONTRIBUTING.md) · [Send a replay](docs/replay-challenge.md) · [Read the AI workflow](docs/workflow.md) · [See the evidence](docs/evidence.md)

SM64Rust is an independent project translating Super Mario 64 gameplay into Rust, one small piece at a time. We want to preserve the details a player can feel, including the strange ones. If a collision happens one frame late, a route that worked yesterday can stop working today.

It is a learning project: Rust, AI-assisted development and review, and running a project in the open, in service of understanding a game almost thirty years old.

This is the public workshop for the project's testing methods, research and contributor guides. The engine and its development history are private for now. Finished modules will be released as a separate, clean copy of their code, each reviewed before publication. None has been released yet. Everything in the workshop can be explored without a ROM or game assets.

## What a check looks like

![Mario's height over frames 240 to 719 of a run in Bob-omb Battlefield. The C build and the build with Rust in it trace the same line on all 720 frames. The same run with one input changed at frame 300 departs from frame 300 on.](docs/img/bob-height.svg)

A 720-frame run in Bob-omb Battlefield: run, jump, triple jump, turn. Each frame we compare Mario's action, position, velocity and speed, and hashes of every object, the camera, collision and sound. The C build and the build with Rust in it matched on every frame. The second line is the control: one button press changed at frame 300, so a comparison that cannot see that difference proves nothing. Measured on 14 December 2026, with 7 game files in Rust and 280 still in C. By 21 December 2026, 37 game files were in Rust, each one checked by planting errors in it and replaying 162 recorded runs. Most of the game is still C.

## Can you spot the false pass?

Two runs produce these made-up observations. Each letter represents a state measured at the end of a tick.

| Tick | 0 | 1 | 2 | 3 |
|---|:---:|:---:|:---:|:---:|
| Reference | A | A | B | C |
| Candidate | A | A | B | — |

A checker that compares pairs until either run ends reports a perfect match. The candidate quietly lost the last tick.

**Your first contribution could be a test that catches a mistake like this.** The [Rust lab](lab/README.md) includes a broken checker, a stricter checker and small synthetic cases. Try to find a pair of runs they both accept incorrectly. Explain the missing rule and show the smallest example.

## What we're testing

| Question | How we investigate it |
|---|---|
| Did a translated function make the same decision? | Give both implementations the same carefully chosen inputs. |
| Would the test catch a mistake? | Plant one deliberate error and look for the first changed observation. |
| Does the difference survive a full update? | Replay the same inputs and compare the recorded state frame by frame. |
| Can someone else verify the claim? | Identify the build, inputs, checks, exclusions and first difference. |

Our translation reference is a PC build of the C code. Cartridge behavior is a separate research question. A [worked example and dated status report](docs/evidence.md) explain how much a passing test tells us.

## Where you can help

- **New to Rust?** Add a two-line test for a missing tick or explain why a comparison stops early.
- **Played it for years, never programmed?** [Tell us a weird trick](https://github.com/sm64rs/sm64rust-community/issues/new?template=weird-trick.md) in plain words: where, what you do, what happens.
- **Know the game?** [Send a replay](docs/replay-challenge.md) of a tricky moment. We play it on both builds and post the first difference. The [wanted list](docs/wanted.md) names situations our tests do not reach yet. No recording? Describe the edge case precisely instead.
- **Build testing tools?** Improve [tracediff or plant](tools/README.md), our open test tools.
- **Like breaking checkers?** Challenge one with synthetic data. Include a case that should still pass.
- **Work with AI?** Try the [separate author and reviewer prompts](docs/workflow.md). Document a wrong assumption that survived the first review.

The tools need Rust 1.78 or newer. Check with `cargo --version`, and run `rustup update` if it is older.

Start with [one small task](CONTRIBUTING.md). A reproducible counterexample is useful even if you have no fix. Public contributions can be reviewed and merged here. If a finding informs a private test, the maintainer can report the outcome here without sharing private artifacts.

## Project boundaries

This repository contains original educational examples and documentation. It does not distribute the game, engine, decompilation, ROMs, extracted data, save states or screenshots. Charts are drawn from our own measurements. Please keep those materials out of issues, commits and attachments. This independent, non-commercial project is unaffiliated with Nintendo. If the rights holders ask us to take something down, we will.

## Licence

Code in this repository (the `lab` and `tools` folders and any other source files) is under the [MIT licence](LICENSE). Documentation and other text are under [Creative Commons Attribution 4.0](LICENSE-docs). Copyright belongs to the SM64Rust contributors.
