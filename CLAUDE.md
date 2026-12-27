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

## Polish priorities (top 3)
1. **Harmful vs harmless ties, with suggested fixes.**
   - Report ties that can change the result: tied rows differ in a column that is in the output **or is used after the tie** by a filter, join, grouping, sort, window or limit. Example: a dedup picks one of two tied rows, then `WHERE status = 'active'` runs; `status` decides whether the row appears even if it is not in the output.
   - Suppress a tie only when the tied rows are identical in all of those columns. If that can't be shown, report it as "possibly harmful".
   - Quantify impact: keys affected, % of output rows that could change, max difference in key columns (e.g. revenue).
   - Suggest a unique tiebreaker found in the data (e.g. `ORDER BY updated_at DESC, order_id DESC`), rerun, and confirm the result is now deterministic. Label it "unique in this data" unless a declared key or unique constraint proves it; new data can break it.
2. **Cross-engine divergence report (migrations):** flag where SQL Server and Snowflake semantics give different results on the same data.
   - Verified in SQL Server 2022 (`SQL_Latin1_General_CP1_CI_AS`): `'A' = 'A '` (trailing spaces ignored), `'abc' = 'ABC'` (case-insensitive), `COUNT(DISTINCT)` of `'A','A ','a'` = 1 (Snowflake: 3), datetime `...00.002` stored as `...00.003`.
   - Example finding: "under SQL Server rules these 3 keys are one; under Snowflake they are three; your dedup behaves differently after migration."
   - Cheap first version inside bridge mode: generated SQL that finds keys distinct in Snowflake but equal under SQL Server rules.
3. **Scope cut for earlier user value:** first user-facing release = bridge mode + determinism report + deterministic mode + diff on extracts, targeted for months 3–4 (month 4–5 realistic). MVCC, Postgres wire protocol, optimizer and Python bindings come after it. Learning still covers the full roadmap; only the order of user-facing value changes.

## Roadmap
Full scope realistically takes **9–12 months** at 15–20 h/week. Week numbers are targets, not promises.
- 1–2: Rust through qadb: own CSV parser, `qadb import`, binary row format with CRC32, `qadb scan`. Store strings exactly as imported (never trim or case-fold): the divergence report needs `'A'` vs `'A '`
- 3–4: Storage v0: append-only log, `fsync`, in-memory index, put/get/scan, crash tests. Decide key encoding
- 5–6: Branching v0: memtable → immutable sorted segments, per-branch manifests, O(1) fork, `qadb diff`
- 7–8: SQL front end: own lexer, recursive-descent + Pratt parser, AST, catalog. Postgres dialect plus the Snowflake constructs bridge mode needs (e.g. QUALIFY). Decide the comparison-semantics trait and sketch the operator determinism metadata before writing operators
- 9–11: Binder, logical plan, Volcano executor (scan, filter, project, sort, limit, window, hash aggregate, joins), **with nondeterminism tracking in every operator** (tie groups, so harmful vs harmless can be decided)
- ~12: **Bridge mode v0:** tie-sensitivity analysis → generated check SQL for Postgres and Snowflake, plus collation-collision checks. First users: my team
- 13–16: **Deterministic mode** (canonical ties, seeded now/random, order-independent float sums), determinism report polish (impact, tiebreaker suggestion + rerun), diff on extracts → **first user-facing release (~weeks 15–17)**
- Next: **GitHub Action**, full cross-engine divergence report
- Then: production storage (compaction, bloom filters, block cache, torture tests), MVCC, deterministic simulation testing, optimizer (pushdown, pruning, statistics, join ordering, EXPLAIN), `qadb serve` (own Postgres wire protocol), Python bindings
- **v0.1:** benchmarks, docs, GUARANTEES.md, design write-up, blog post, public launch

Crash tests and injected clock/randomness/I/O stay from day one even though production storage moves later.

Later possibilities: deterministic production workload replay for Postgres (capture + commit-order replay + result/plan diff; no open-source equivalent of Oracle's Real Application Testing found), and a reusable crash/isolation testing crate run against real Rust engines. Throughout: aim for at least one merged contribution to an open-source database.

## Foundation decisions (make these deliberately; flag them when we reach them)
- Key encoding (table, row, version → bytes), weeks 3–4: byte order must match scan order. Storage keys stay dialect-independent (plain byte order); row ids are stable, because tie evidence points back to source rows
- Value format: typed fields AND flexible JSON-like values, format version in file header, weeks 2–4. Strings stored exactly as imported
- **Comparison semantics per dialect**, decided weeks 7–8, built weeks 9–11 (storage doesn't depend on it): a trait with `eq`, `cmp` and `hash` that always agree (case-insensitive hash joins and GROUP BY must hash `'abc'` and `'ABC'` alike). Applied in the executor (sort, group, join, distinct), not in storage. A dialect profile covers case, trailing spaces, accents, NULL ordering, and conversion rules (e.g. SQL Server `datetime` rounding to 1/300 s)
- Versioned segment format (row now, columnar later), weeks 5–6
- Operator interface carries determinism metadata, sketched weeks 7–8, built weeks 9–11. Operators record tie events (key values, refs to tied rows, which columns differ, min/max of numeric columns, per-group distinct counts); harmful vs harmless is judged at the root, using column lineage: the output columns plus every column used after the tie (filter, join, group, sort, window, limit). Exact counts, capped row samples. LIMIT matters only when a tie straddles the cut-off; float-sum order is harmful only beyond a tolerance
- Secondary indexes behind a trait, weeks 9–11
- Analysis (parser → planner → findings) as a library crate with no storage dependency, weeks 7–8, so the CLI, GitHub Action and any future service share it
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

## Service options (possibility, not a plan)
- Best fit: an analysis service, i.e. bridge mode as a service. The customer sends SQL only and gets risky operations plus check SQL to run in their own warehouse. No data leaves the customer.
- Others: CI service (GitHub App/Action on small fixtures), Snowflake Native App inside the customer's account (later), hosted engine with data uploads (weakest: trust/compliance).
- Path: internal service for my team first → optional sqlglot prototype of bridge mode in Python to test demand (not qadb's core; time-boxed; qadb's own engine replaces it) → open-source CLI + GitHub Action → paid service only if outside teams ask.

## Open source
Apache-2.0, public from day one marked "experimental", announced at v0.1. Career value is the primary return; real users (starting with my team) are the measure of success.
