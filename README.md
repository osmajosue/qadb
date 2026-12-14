# qadb

> ⚠️ **Experimental.** Under active development as a learning project. Nothing works yet; nothing is stable.

**The reproducible database: same input, same output, or it tells you exactly why not.**

qadb is an embedded SQL database for developing and testing data pipelines. Its defining
property is determinism:

- **Nondeterminism tracking.** Every operator (sort, window, limit, aggregate, join) records when
  its output depended on an arbitrary choice: ties in `ORDER BY` / `ROW_NUMBER` / `LIMIT`,
  unordered `ARRAY_AGG` / `STRING_AGG`, order-dependent float sums, `now()` / `random()`.
  Queries return results plus a **determinism report** with the tied rows as evidence.
- **Deterministic mode.** Canonical tie-breaking, seeded `now()` / `random()`, order-independent float sums.
- **Fork and diff.** Branch a dataset, run old and new pipeline SQL, and diff the results row by row.
- **Bridge mode.** Analyze pipeline SQL and generate check SQL that runs inside Snowflake or
  Postgres on the full data, so no data leaves the warehouse.

qadb is not a Snowflake emulator, not faster than DuckDB, and not a production replacement for
Postgres or Snowflake.

## Status

| Stage | Status |
|---|---|
| CSV import, binary row format with CRC32, `qadb scan` | 🚧 in progress |
| Storage v0 (append-only log, crash tests) | planned |
| Branching v0 (immutable segments, O(1) fork, diff) | planned |
| SQL front end and executor with nondeterminism tracking | planned |
| Bridge mode v0 | planned |

## Principles

- Correct first, fast later.
- Test first: sqllogictest, property tests, fuzzing, crash tests, deterministic simulation testing.
- The core (storage, SQL, executor, wire protocol) is written from scratch in Rust.

## License

Apache-2.0. See [LICENSE](LICENSE).
