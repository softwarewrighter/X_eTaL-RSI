//! The page's program, run natively with the same pinned X_eTaL the
//! browser runs: its answers against the command-line experiment's.

use self_improving_memory_web::micro::{program, recalled, results, tool_name, Params, DEFAULT};

fn all(p: &Params) -> Vec<i64> {
    results(p).unwrap().totals.iter().map(|t| t.all()).collect()
}

#[test]
fn a_change_of_work() {
    // experiments/11-self-improving-memory/README.md, A change of work:
    // fixed, cold, transfer, full, blind.
    let r = results(&DEFAULT).unwrap();
    let a: Vec<i64> = r.totals.iter().map(|t| t.all()).collect();
    assert_eq!(a, vec![468000, 534360, 536280, 447400, 447400]);
    assert_eq!(r.inherited, 4);
    assert_eq!(r.record.len(), 8);
    assert_eq!(r.from, vec![-1, 1, -1, -1, -1, 1, -1, -1, -1, -1, 0, -1, -1, 1, -1, -1]);
    for g in 0..5 {
        assert_eq!(r.per_batch[g].iter().sum::<i64>(), a[g]);
    }
    // The three recalls each light the source's route for the problem.
    let lit = recalled(&r);
    assert_eq!(lit, vec![2, 0, 3]);
    assert_eq!(tool_name(r.record[0][2]), "forest > wood > mine > ore > workshop > make");
}

#[test]
fn a_change_of_world() {
    // Learned at 20, used at 200: full uses nothing, blind saves.
    let a = all(&Params { target: 1, ..DEFAULT });
    assert_eq!(a, vec![468000, 699600, 718800, 728900, 598600]);
    // Learned at 2000, used at 20: retained harm.
    let b = all(&Params { source: 2, ..DEFAULT });
    assert_eq!((b[3], b[4]), (545960, 576240));
}

#[test]
fn the_simulation_notice() {
    assert!(program(&DEFAULT).contains("simulation"));
}
