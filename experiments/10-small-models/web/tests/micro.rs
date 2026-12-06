//! The page's program, run natively with the same pinned X_eTaL the
//! browser runs: its answers against the command-line experiment's.

use small_models_web::micro::{program, recordings, results, tail, tool_name, Params, DEFAULT};

fn all(p: &Params) -> Vec<i64> {
    results(p).unwrap().totals.iter().map(|t| t.all()).collect()
}

#[test]
fn the_recordings() {
    // experiments/10-small-models/README.md: usable answers of 11.
    let recs = recordings();
    let usable: Vec<usize> = recs.iter().map(|r| r.usable()).collect();
    assert_eq!(usable, vec![0, 0, 7, 10, 10, 11, 4, 11, 9, 7, 10]);
    assert!(recs.iter().all(|r| r.answers.len() == 11));
    assert_eq!(tool_name(&recs[4].table()[2]), "forest > wood > mine > ore > workshop > make");
}

#[test]
fn guarded_and_unguarded() {
    // The README's table: fixed, synth, the model; all six layers.
    assert_eq!(all(&DEFAULT), vec![336000, 382880, 410960]);
    let r = results(&DEFAULT).unwrap();
    assert_eq!(r.totals[2].production, 197280);
    for g in 0..3 {
        assert_eq!(r.per_batch[g].iter().sum::<i64>(), r.totals[g].all());
    }
    // Accepted if they build.
    assert_eq!(all(&Params { layers: 1, ..DEFAULT }), vec![336000, 179880, 203280]);
    // Qwen3: guarded, the most expensive; unguarded, eight tools run.
    assert_eq!(all(&Params { model: 5, layers: 6 })[2], 945100);
    // Sampled, Ouro-2.6B at 4 loops: worse tools than greedy.
    assert_eq!(results(&Params { model: 9, layers: 6 }).unwrap().totals[2].production, 282000);
    let q = results(&Params { model: 5, layers: 1 }).unwrap();
    assert_eq!(q.totals[2].all(), 307560);
    assert_eq!(q.model.iter().filter(|&&v| v == 0).count(), 8);
}

#[test]
fn the_simulation_notice_and_the_tail() {
    assert!(program(&DEFAULT).contains("simulation"));
    assert_eq!(tail("thinking\nTOOL: make make", 100), "thinking\nTOOL: make make");
    assert!(tail(&"x".repeat(50), 10).starts_with("..."));
}
