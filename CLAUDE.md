# qadb: project context

## Who I am
- Data engineer with strong QA and automation experience. Daily tools: Postgres (main), Snowflake, SQL Server.
- Learning Rust and systems programming. Goal: become a strong systems / database engineer, and build something that adds real value to me and my team. Not aiming for a $1M product.
- Time: 15–20 hours a week.

## What qadb is
**The reproducible database: same input, same output, or it tells you exactly why not.**

An embedded SQL database for developing and testing data pipelines. Its defining property is determinism:
1. **Execution that tracks nondeterminism (the core idea):** every operator (sort, window, limit, aggregate, join) records when its output depended on an arbitrary choice: ties in ORDER BY / ROW_NUMBER / LIMIT, unordered ARRAY_AGG / STRING_AGG, order-dependent float sums, now() / random(). Queries return results **plus a determinism report** with the actual tied rows as evidence.
2. **Deterministic mode:** canonical tie-breaking, seeded now() / random(), order-independent float sums.
3. **Fork and diff:** branch a dataset, run old vs new pipeline SQL, diff row by row (noise-free in deterministic mode).
4. **Bridge mode:** analyze pipeline SQL with qadb's own parser and planner, find tie-sensitive operations, and **generate check SQL that runs inside Snowflake or Postgres on the full data**. No data leaves the warehouse.
5. Postgres SQL dialect and wire protocol; Python bindings.

It is **not** a Snowflake emulator (fakesnow, SnowDuck, LocalStack exist), not faster than DuckDB, and not a production replacement for Postgres or Snowflake.

Why it needs its own engine: only the engine sees ties as they happen, and tracking must be designed into every operator. Postgres extensions can't do it; Snowflake is closed.

## How people would use it
- Laptop: `qadb run model.sql --data ./extract/` → results + determinism report
- CI (main use): GitHub Action on dbt PRs: `dbt compile` → run changed models on fixtures/extracts → report + diff vs main → PR comment → fail on NEW nondeterminism. Complements Recce / SQLMesh table_diff
- Warehouse: bridge mode; generated tie checks run in Snowflake/Postgres on full data, scheduled or in CI
- Migrations: legacy SQL vs new SQL on the same extract in deterministic mode → only real differences remain
- Python / notebooks: `qadb.run(sql, data=..., deterministic=True).report()` for ML datasets, Airflow/Dagster
- Incidents: reproduce backfill drift ("why did Q3 revenue change?")

Strongest scenarios: (1) dedup with real ties that dbt tests don't catch, (2) unexplained backfill drift, (3) SQL Server → Snowflake migration validation without noise. Also: flaky data tests, flipping top-N dashboards, ML training data rebuilds.
Weak fit: Snowflake performance testing, Snowflake-specific SQL, terabyte-scale data, pipelines already keyed everywhere, live schema migrations (pgroll/Reshape).

Likely users: dbt teams, migration/platform teams, ML data engineers, regulated finance/insurance/healthcare data teams, and **my own team first**.

Adoption obstacles and answers:
- Moving data out of the warehouse, and the Snowflake dialect → bridge mode first; small fixtures in CI.
- Different engine than production (NULL ordering, collation, floats, timestamps) → core findings are **ties in the data itself** (engine-independent); clearly label engine-dependent findings.
- Trust → correctness focus, test suites, GUARANTEES.md.
- Time to first value → one command, Parquet/CSV in, report out, under 10 minutes.

## Rules
- **I write all of qadb's core myself:** row format, storage engine, compaction, branching, MVCC, SQL lexer and parser, planner, optimizer, executor, nondeterminism tracking, bridge-mode SQL generation, Postgres wire protocol, CSV parser.
- Crates only for things outside the core: `clap`, `crc32fast`, `thiserror`/`anyhow`, `proptest`, `criterion`, a sqllogictest runner, `parquet` (import only), `tempfile`, `pyo3` (bindings).
- **Claude acts as a tutor:** explain concepts, review my code, help with borrow-checker errors, write test cases and specs. **Don't write the core logic for me** unless I ask explicitly.
- Test first: sqllogictest files, property tests, fuzzing, crash tests, deterministic simulation testing.
- Correct first, fast later. Learn Rust by building qadb, reading each Rust book chapter when it's needed.

## Roadmap
Full scope realistically takes **9–12 months** at 15–20 h/week. Week numbers are targets, not promises.
- 1–2: Rust through qadb: own CSV parser, `qadb import`, binary row format with CRC32, `qadb scan`
- 3–4: Storage v0: append-only log, `fsync`, in-memory index, put/get/scan, crash tests
- 5–6: Branching v0: memtable → immutable sorted segments, per-branch manifests, O(1) fork, `qadb diff`
- 7–8: SQL front end: own lexer, recursive-descent + Pratt parser, AST, catalog. Postgres dialect plus the Snowflake constructs bridge mode needs (e.g. QUALIFY)
- 9–11: Binder, logical plan, Volcano executor (scan, filter, project, sort, limit, window, hash aggregate, joins), **with nondeterminism tracking in every operator**
- ~12: **Bridge mode v0:** tie-sensitivity analysis → generated check SQL for Postgres and Snowflake. First users: my team
- 13–16: **Local mode:** determinism report + diff on extracts. Production storage: compaction, bloom filters, block cache, torture tests
- 17–20: Deterministic mode (canonical ties, seeded now/random, order-independent float sums), MVCC, deterministic simulation testing, **GitHub Action**
- 21–24: Optimizer (pushdown, pruning, statistics, join ordering, EXPLAIN), `qadb serve` (own Postgres wire protocol), Python bindings
- 25+: **v0.1:** benchmarks, docs, GUARANTEES.md, design write-up, blog post, public launch

Later possibilities: deterministic production workload replay for Postgres (capture + commit-order replay + result/plan diff; no open-source equivalent of Oracle's Real Application Testing found), and a reusable crash/isolation testing crate run against real Rust engines. Throughout: aim for at least one merged contribution to an open-source database.

## Foundation decisions (make these deliberately; flag them when we reach them)
- Key encoding (table, row, version → bytes), weeks 3–4: byte order must match scan order
- Value format: typed fields AND flexible JSON-like values, format version in file header, weeks 2–4
- Versioned segment format (row now, columnar later), weeks 5–6
- Operator interface carries determinism metadata, weeks 9–11
- Secondary indexes behind a trait, weeks 9–11
- Determinism: inject clock, randomness and I/O, from day one

## How qadb stands out
1. Determinism as the defining property: reports real nondeterminism with evidence; deterministic mode.
2. Correctness you can prove: deterministic simulation testing, published test reports, GUARANTEES.md, fuzzing, sqllogictest in CI.
3. Embedded, nothing to operate.
4. Meets users where they are: bridge mode in their warehouse, dbt CI, Python.

## Validate before committing to the direction (about a week of evenings)
1. My own team: collect 3–5 real cases of pipelines giving different results on re-run, or dedups picking the wrong row.
2. Check KumoSQL (static tie detection with example databases, in progress) and search for runtime approaches.
3. Ask dbt Slack, r/dataengineering, Databricks forums whether a "reproducibility report" would help them.
4. Decision rule: real team cases + a few outside "yes" → commit. Otherwise fall back to deterministic Postgres workload replay.

## Research notes (checked Dec 2026; earlier claims corrected)
- Taken or crowded: data branching/diff for dbt (Recce, SQLMesh table_diff, warehouse clones, Dolt, lakeFS); agent run record/fork/replay (LangGraph time travel, DBOS fork-from-step, several OSS agent-replay tools); branchable DBs for agents (Tiger Data Agentic Postgres, Neon, Turso AgentFS); shared-SST compaction (SlateDB clones); Snowflake emulators (fakesnow, SnowDuck, snowflake-emulator, LocalStack, UniverSQL); IVM for DuckDB (OpenIVM) and Postgres (pg_ivm); online schema migrations (pgroll, Reshape).
- Appears open: runtime nondeterminism reporting in a query engine (no mainstream engine found; KumoSQL is static); deterministic, result-comparing Postgres workload replay (pgreplay is timing/performance only); IVM for standard SQLite.
- Rust crash/isolation testing tools exist but are young and fragmented (turmoil fs, outage, crash_sim, adya); LazyFS is proven but not Rust.

## Key resources
Rust book and Rustlings · Rust Atomics and Locks · Mini-LSM (skyzh) · Database Internals · Crafting Interpreters ch. 4–6 · How Query Engines Work (Andy Grove) · CMU 15-445 · toydb (Erik Grinaker) · Calvin paper (deterministic databases) · Jepsen / Elle · TigerBeetle and FoundationDB simulation-testing talks · PostgreSQL Frontend/Backend Protocol docs.

## Open source
Apache-2.0, public from day one marked "experimental", announced at v0.1. Career value is the primary return; real users (starting with my team) are the measure of success.
