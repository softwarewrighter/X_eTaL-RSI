//! The page's program, run natively with the same pinned X_eTaL the
//! browser runs: its answers against the command-line experiment's.

use merge_web::micro::{joined, program, results, term_name, Params, DEFAULT};

#[test]
fn child_by_child_as_experiment_24() {
    // experiments/24-merge/reg/24-merge.out, seed 0, 8 leaves at random,
    // child by child.
    let r = results(&DEFAULT).unwrap();
    assert_eq!(r.report.len(), 6);
    assert_eq!(r.report[1], [1, 28, 11, 27, 34, 12, 0, 1, 25, 0, 223833, 0]);
    assert_eq!(r.report[2], [2, 32, 12, 23, 13, 1, 0, 0, 0, 0, 589827, 1]);
    assert_eq!(r.report[5], [5, 36, 12, 24, 0, 0, 0, 0, 0, 0, 582300, 0]);
    // Every term entry carries a source task and an epoch.
    assert!(r.entries.iter().filter(|e| e[0] == 1).all(|e| e[3] >= 1 && (1..=5).contains(&e[4])));
    assert_eq!(r.memory, 0);
}

#[test]
fn union_as_experiment_24() {
    let r = results(&Params { merge: 1, ..DEFAULT }).unwrap();
    assert_eq!(r.report[1], [1, 28, 11, 27, 34, 12, 0, 1, 25, 0, 212105, 0]);
    assert_eq!(r.report[3], [3, 36, 12, 25, 9, 1, 0, 0, 4, 3, 188166, 0]);
}

#[test]
fn perfect_diagnoses_join_nothing() {
    // Never wrong, one learner keeping every edit: experiment 22's
    // perfect learner, which answers everything; no label is shared by
    // two concepts.
    let r = results(&Params { leaves: 0, way: 0, wrong: 0, ..DEFAULT }).unwrap();
    assert_eq!((r.report[5][1], r.report[5][2]), (36, 12));
    assert!(joined(&r).is_empty());
}

#[test]
fn names_and_notice() {
    assert_eq!(term_name(9), "term 9 (concept 3, form 3)");
    assert!(program(&DEFAULT).contains("simulation"));
}
