//! Synthetic trace lab. Each observation holds a zero-based tick and a toy state.
type Observation = (u32, char);

fn pairs_agree(left: &[Observation], right: &[Observation]) -> bool {
    left.iter().zip(right).all(|(a, b)| a == b)
}

// Known limitation: this checker gets no independent statement of the expected duration.
fn same_trace(left: &[Observation], right: &[Observation]) -> bool {
    !left.is_empty()
        && left.len() == right.len()
        && left
            .iter()
            .enumerate()
            .all(|(i, &(tick, _))| tick as usize == i)
        && pairs_agree(left, right)
}

#[test]
fn identical_complete_runs_pass() {
    let run = [(0, 'A'), (1, 'A'), (2, 'B'), (3, 'C')];
    assert!(same_trace(&run, &run));
}

#[test]
fn missing_tail_fools_the_pairwise_checker() {
    let run = [(0, 'A'), (1, 'A'), (2, 'B'), (3, 'C')];
    let short = &run[..3];
    assert!(pairs_agree(&run, short));
    assert!(!same_trace(&run, short));
    assert!(!same_trace(short, &run));
}

#[test]
fn empty_runs_are_inconclusive() {
    assert!(pairs_agree(&[], &[]));
    assert!(!same_trace(&[], &[]));
}

#[test]
fn equal_lengths_can_hide_a_state_change() {
    assert!(!same_trace(&[(0, 'A')], &[(0, 'B')]));
}

#[test]
fn two_identical_gaps_still_fail() {
    let run = [(0, 'A'), (2, 'B')];
    assert!(!same_trace(&run, &run));
}

#[test]
fn repeated_tick_in_identical_runs_is_rejected() {
    let run = [(0, 'A'), (1, 'B'), (1, 'C')];
    assert!(!same_trace(&run, &run));
}

#[test]
fn repeated_letters_on_distinct_ticks_are_valid() {
    let run = [(0, 'A'), (1, 'A'), (2, 'A')];
    assert!(same_trace(&run, &run));
}
