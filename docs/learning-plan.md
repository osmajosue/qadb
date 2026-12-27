# Learning plan

Companion to [CLAUDE.md](../CLAUDE.md). CLAUDE.md is the project context; this file is the study plan
that goes with it. Claude acts as tutor: point to the right chapter or lecture when a topic comes up,
quiz during weekly reviews, and raise the optional ideas at the weeks listed.

## Method

1. Build right after reading; every chapter feeds qadb.
2. Claude is the tutor, not the author: explain, quiz, review. I write the core.
3. Treat compiler errors as lessons; read the full message before asking.
4. Weekly: rebuild something small from memory (hash map, checksummed log).
5. Measure with criterion (and a latency histogram for percentiles).
6. Pace at 15–20 h/week: ~60% building, 30% reading/lectures, 10% review.

If time is tight, cut in this order: CS:APP labs → MIT 6.5840 → Rust for Rustaceans.
Never cut: Mini-LSM, CMU 15-445, OSTEP persistence, building qadb.

Language strategy: Rust is the main systems language; learn to *read* C (months 3–6, ~2–3 weeks
alongside OSTEP); Go/C++ only when a concrete job or project needs it; Python stays the work/evals
language (PyO3 bridges them).

## Top 5

1. [Comprehensive Rust](https://google.github.io/comprehensive-rust/) (Google, free 4-day course)
2. [Mini-LSM](https://skyzh.github.io/mini-lsm/) (skyzh): an LSM storage engine in Rust, close to qadb's storage layer
3. CMU 15-445/645 (Andy Pavlo, lectures on YouTube)
4. [OSTEP](https://pages.cs.wisc.edu/~remzi/OSTEP/): memory, concurrency, file systems, crash consistency
5. [Crafting Interpreters](https://craftinginterpreters.com/): scanning and parsing, Pratt parsing (ch. 4–8, 17)

## Sequence, matched to the roadmap

| When | Read / watch | Build |
|---|---|---|
| Weeks 1–2 | [Rust book](https://doc.rust-lang.org/book/) ch. 1–10 (or Comprehensive Rust days 1–4; book ch. 4, 8, 9 for depth) + [Rustlings](https://github.com/rust-lang/rustlings) | csvstat exercise, then CSV import, row format, `qadb scan` |
| Weeks 3–6 | Learn Rust With Entirely Too Many Linked Lists; **Mini-LSM week 1** (memtable, SSTs, merge iterators); CS:APP ch. 6 or CMU 15-213 memory lectures. Reference only: 100 Exercises to Learn Rust, Command Line Applications in Rust | Storage v0, branching v0 |
| Weeks 7–11 | Crafting Interpreters ch. 4–8 + 17 (ch. 17 is in C: take the algorithm); CMU 15-445 (storage, indexes, execution); How Query Engines Work | SQL front end, executor with nondeterminism tracking |
| Weeks 12–17 | Read toydb alongside your executor | Bridge mode v0, deterministic mode, determinism report polish, diff on extracts → first user-facing release |
| After the first release | Rest of Mini-LSM (compaction, WAL, MVCC); CMU 15-445 concurrency and recovery; Rust Atomics and Locks; OSTEP concurrency + persistence | GitHub Action, cross-engine divergence report, production storage, MVCC, DST |
| Later (month 6+) | Rust for Rustaceans; CS:APP labs (malloc, cache); DDIA (**replication and partitioning chapters required**); FoundationDB DST talk (Will Wilson, 2014) + TigerBeetle DST posts; MIT 6.5840 or PingCAP Talent Plan (Raft in Rust) | Optimizer, `qadb serve`, Python bindings, v0.1 |

Note: the week numbers follow CLAUDE.md's roadmap, which is the source of truth. Mini-LSM is split so
its first part lands before storage and branching (weeks 3–6), not after.

## Reference shelf

- Rust: Rust by Example, [std docs](https://doc.rust-lang.org/std/), Crust of Rust (Jon Gjengset), Exercism Rust track, [interactive Rust book with quizzes](https://rust-book.cs.brown.edu)
- Reading C: Beej's Guide to C, [SQLite architecture](https://sqlite.org/arch.html)
- DB internals: Database Internals (Petrov), [Red Book](http://www.redbook.io/)
- Performance: What Every Programmer Should Know About Memory (Drepper), Systems Performance (Gregg)
- Papers: The Tail at Scale (Dean & Barroso, 2013), Dynamo (2007), Calvin
- Books: Release It! (Nygard)
- Guided builds (paid, optional): CodeCrafters

## System design concepts

Goal: explain each in one sentence, with an example from work or qadb. Quizzed in weekly reviews.

| Concept | One-line definition | When / where |
|---|---|---|
| Write amplification | Bytes physically written per byte logically written | **Weeks 3–6**: log + segment flush already writes data twice; measure it. Deepens with production storage (compaction, after the first release), Mini-LSM, CMU 15-445 |
| Idempotency | Doing it twice has the same effect as once | **Now**: re-running `qadb import` on the same CSV, or after a crash halfway; dlt merge/rerun at work. Weeks 3–4: WAL replay. DDIA stream processing |
| Backpressure | A slow consumer makes the producer slow down instead of buffering forever | Now: ingestion batching. **Weeks 9–11**: the pull-based (Volcano) executor. Later: bounded channels |
| Tail latency | The slowest requests (p99, p99.9) | Benchmarks: record per-operation latencies in a histogram (`hdrhistogram`); criterion compares averages. After the first release: block cache, then `qadb serve`. The Tail at Scale |
| Thundering herd | Many waiters wake or retry at once and overwhelm a resource | OSTEP condition variables (broadcast vs signal); cache stampede; block cache misses (production storage, after the first release). Fixes: jitter, request coalescing |
| Head-of-line blocking | The first item in a queue blocks everything behind it | `qadb serve` (after production storage); HTTP/2 over TCP vs QUIC |
| Fan-out | One request becomes many downstream calls; cost and tail latency multiply | Month 6+: DDIA ch. 1 (timeline example), distributed query execution |
| Hot partition | Skewed keys send most traffic to one partition | Work: Snowflake clustering skew. **Weeks 9–11**: key skew in hash join / hash aggregate. DDIA partitioning |
| Consistent hashing | Keys and nodes on a ring, so adding or removing a node moves only ~1/N of keys | Month 6+: DDIA partitioning, Dynamo |
| Quorum | An operation succeeds when enough replicas agree (W + R > N, so reads and writes overlap) | Month 6+: DDIA replication, Raft labs |
| Read repair | On read, detect stale replicas and write back the latest value | Month 6+: DDIA leaderless replication, Dynamo |
| Circuit breaker | Stop calling a failing dependency for a while, fail fast, then probe to recover | Release It!; agent tool calls in agent-gate |

## Optional ideas (not roadmap commitments; decide when they come up)

- **Weeks 3–4: SQLite file-format reader.** Pure-Rust reader for pages, B-tree pages, cells and overflow
  pages; print tables and rows from a real `.db`, with the `sqlite3` CLI as test oracle. Learning B-trees
  on a real format; not a product.
- **Weeks 8–9: property-based testing for SQL models ("Hypothesis for SQL").** Use qadb's parser to find
  edge-case targets (NULL join keys, ORDER BY ties, empty groups, duplicate keys, each WHERE branch),
  generate small datasets, check properties (determinism, uniqueness, keys), shrink failures, and emit dbt
  unit tests. Prior work: EvoSQL, XData, SQLFpc. Validate first on 3–5 team models, check KumoSQL, ask in
  dbt Slack. Possible v0 in weeks 9–16.
- **With production storage (after the first release): tiered storage.** Immutable segments move between memory, local SSD and S3, fetched and
  cached on read. Benefits: large extracts on small machines, cheap long-lived snapshots for re-running old
  backfills. References: SlateDB, tsink, Rivven.
