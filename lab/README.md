# Lab 01 · The missing tick

**Time** — about five minutes. **Tools** — Rust compiler and a terminal. No dependencies or downloads beyond Rust.

A synthetic instrument emits one letter per tick, starting at tick zero. A complete run contains exactly the positive number of ticks requested by the experiment. Every tick must appear once, in order. Repeating a letter is fine. Repeating a tick number is an error.

From the repository root on Linux or macOS, run

```sh
work=$(mktemp -d)
rustc --edition 2021 --test lab/check.rs -o "$work/check" && "$work/check"
```

All seven starter tests should pass. The tests include demonstrations of a deliberately flawed implementation. Passing them leaves an open question.

1. Open [check.rs](check.rs). Predict how many pairs `zip` will yield when the inputs have four and three elements.
2. Write a test where the two runs contain different letters at the same tick. Which checker sees the change?
3. Imagine the experiment requested four ticks. Both runs end after the same three ticks. What information is missing from the function signature?
4. Design a test that distinguishes that failure from a legitimate three-tick run. A concrete input and expected verdict are enough for an issue.

**Extension.** A run emits every requested tick and then exits abnormally. Decide which evidence belongs to the process runner and which belongs to the sequence checker. Record both outcomes. A failed process alone cannot establish a state mismatch.

Tests here establish properties of these toy functions only. [Return to the task list](../CONTRIBUTING.md).
