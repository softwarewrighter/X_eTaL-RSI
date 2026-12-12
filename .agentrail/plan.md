# Saga 7 -- compile

Beyond Recursa, from docs/research2.pdf and what Saga 6 left open (see
docs/plan.md, Saga 7): split learners did not pay without a context
limit, a memory that never forgets locked out correct edits, a check
that only forbids regressions protected a latent error, and the gate
grew slow. The user (2026-12-11): the full gate may run after a push,
earlier than nightly; a fast check runs before each commit.

1. budget: the fast check before commit, the full gate after push;
   a learner that reads at most n failures a diagnosis (a context
   limit), and split learners against one under it.
2. learning to learn: experiment 25.
3. knowledge compilation: experiment 26.
4. four-way and hybrid: experiments 40 and 41.
5. X_eTaL coding: experiment 27.
6. page and report.
