# Changelog

All notable changes to this project are documented here. The format is loosely
based on [Keep a Changelog](https://keepachangelog.com/); this project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- `rwave --help --verbose` prints the full manual (`skill/SKILL.md`, compiled in).

### Changed
- `--help` is one page of per-command syntax; SKILL.md is restructured as the manual.
- `/` and `.` are interchangeable in path patterns.
- A glob, and a full path that bypasses selection, may leave the bus range off
  (`*data` finds `data[7:0]`).
- `-o` lifts the default 500-row limit; an explicit `--limit` still applies.
- `list` header counts signals and alias paths apart.
- Vendored wellen 0.23.0 → 0.25.7 and fst-reader 0.16.6 → 0.17.1; the local
  patches are listed in `vendor/PATCHES.md`.
- Text `list --verbose` rows end in `id=`, so alias rows group by signal.
- README, `--help` and SKILL.md trimmed to usage; output details live in `docs/JSON.md`.

### Fixed
- A bus dumped one bit per `$var` read wrong values, lost changes or panicked
  when it started after another signal, or when its bits started at different
  times. Bits not dumped yet read as x.
- An FST real whose bytes are all ASCII `0`/`1` no longer panics.
- An FST bit vector that is not stored as a bit string (a real parameter
  written as raw f64 bytes) reads as x instead of panicking.
- Verilator 2-D unpacked array elements with equal indices keep their names
  (`grid.[0].[0]`, not `grid.[0].grid.[0].`).
- `snapshot`/`compare` note an `--at` past the last event.
- A name with no match suggests `list --filter`.

## [0.3.2] — 2026-11-11

Correctness fixes ported from VcdAnalyzer 1.5.3–1.6.2 (its index work aside),
plus fixes for problems found while comparing the two.

### Highlights
- **Bit-exploded buses had no data.** A bus dumped one bit per `$var`
  (Questa/ModelSim, in VCD and FST) is reassembled as `bus[N:0]`, and every
  query on it reported "never written to the dump". The sid dropped wellen's
  derived-signal flag; the bus could also be grouped as an alias of an
  unrelated signal. GHW slices took the same path.
- **A name selects that signal.** A wildcard-free pattern that is a signal's
  whole name selects only the signals with that name: `--filter top.sig3` no longer lists
  `top.sig30`, `--filter req` no longer brings `req_strobe`. The bus range is
  optional (`state` names `state[2:0]`) and a path may start at any segment
  (`u_dma.req` names `top.u_dma.req`). A pattern that is no signal's name
  still matches as a substring. Judged within `--scope`/`--depth`.
- **Exit status says who can fix it.** 0 answered (an empty result too), 1 the
  file or environment, 2 the request, 3 terminal output cut.

### Changed
These can change what an existing script gets back:
- Request errors exit 2, not 1: a bad condition, unknown name or bad time,
  `trace` on a file that is not an NPI-opened FSDB, a `--kdb` that holds no
  design library. 1 is left for the file or environment. A failed
  `--batch --json` line carries the same number as `exit`.
- The whole-name rule applies to `--filter`, `--exclude`, `search`'s
  `--condition`/`--show`, `tree --of` and `trace`: `--exclude clk` keeps `pclk` and
  `clk_div`; write `'*clk*'` for every clock. `--exact` only drops the
  substring fallback.
- Output to an interactive terminal stops after 1 MiB with an `>> OUTPUT CUT`
  notice and exit 3; pipes, redirects and files get everything.
- `summary` no longer counts a signal's first in-window value as a change; see
  Fixed.
- Times print every tick digit; see Fixed.

### Added
- `-o/--output FILE` on every command and on the `--batch` line (not inside a
  batch line): the whole result goes to FILE (only on success), stdout gets a
  receipt (JSON under `--json`). A symlink is written through; a device, FIFO
  or descriptor path (`/dev/null`, `/dev/stdout`, `/dev/fd/3`) is written in
  place, keeping a redirect's append mode. A terminal target is cut at 1 MiB
  like stdout; a target that is stdout itself gets no receipt.
- Negative `search` targets: two's complement in the signal's width on logic
  signals (`cnt=-1`), outside the signed range an error.
- Real signals compare numerically: `temp=-1.5`, `dac=100` (same as
  `dac=100.0`, and folded with it as one term), `1e-3`. Before, no target
  could match a real. On a string signal a number or bit literal compares as
  text (`s=5`, `s=0b101`); it never matched.
- `summary` rows carry `defined_at_ticks`/`defined_at_h` (text `defined@T`).
- `info --json` carries `timescale_assumed`.

### Fixed
- A `search` target the signal cannot hold is an error instead of a confident
  "No interval": more bits than the width (`state=99` on 4 bits, `bit=2` on 1
  bit), a 1/x/z above the width, a bit pattern or hex/binary spelling on a
  real, a real number on a logic signal, a level term on an event.
- `summary` counted a signal's first value inside the window as a change, so
  `chg` disagreed with `search changed()`. It is `defined_at` now; events
  still count every trigger.
- Distinct ticks printed alike: six significant digits made 17534712ns and
  17534713ns both `17.5347ms`. Times now print every digit (`17.534712ms`),
  and unit times convert by integer arithmetic, warning on stderr when one
  falls between ticks.
- Malformed VCD values panicked (exit 134): a real written to a logic id
  (`rnan !`), an invalid character, a 1/x/z beyond the declared width, an
  empty body on a vector id (`b "`), a real that does not parse (`rfoo`), a change on
  an undeclared id (`1!!`), a non-string value on a string id (`b101 +`).
  They read as x, 0 for an empty body, NaN for a real, the text for a
  string; extra leading zeros are dropped; an undeclared id is skipped with a
  warning. A multi-bit value on a 1-bit id (`b10 !`) read its last
  character; it is x.
- A failed write to stdout (a full disk) is an error, exit 1; it panicked.
  Any failed result write ends the run at once, a file-size limit included
  (SIGXFSZ killed the process, exit 153).
- A real that a WLF/FSDB plugin pads with spaces reads correctly; one that
  does not parse is NaN, not 0.
- `nan` and `-nan` (glibc's spelling of x86's default NaN) were two values,
  and so were `0` and `-0`: `summary` and `dump` reported changes between
  them that `compare` and `changed()` did not. On every format each is one
  value (a `-0` prints as `0`).
- The "time decreased" stderr notice prints once per run, as `Warning: time
  decreased from A to B; skipping such time steps` (was `WARN: … Skipping!`
  for every backward timestamp).
- A VCD starting with a UTF-8 BOM was "unknown file format".
- wellen's "time decreased" warning and FST VHDL notes printed on stdout,
  breaking `--json`; they go to stderr.
- A VCD with no `$timescale` warns on stderr and `info` says 1ps is assumed.

### Internal
- Every result line goes through one sink (`out.rs`); pipe output is buffered,
  and a panic flushes it and removes an unfinished `--output` file.
- Vendored wellen patches 2–4 in `vendor/PATCHES.md`.

## [0.3.1] — 2026-10-02

### Added
- **Don't-care bits in `search` targets.** A condition compares a whole value,
  so "bit 2 of `status` is 1" — 128 distinct values on an 8-bit bus — could not
  be asked; the only route was dumping the bus and decoding it outside the
  tool, which runs into `--limit` on long traces. A `?` in a binary literal now
  matches any bit value, like `?` in a Verilog `casez` item: `status=b?????1??`
  tests one bit, `state=b10??` a field. Unlike Verilog, a leading `?` does not
  extend, and `z` is an ordinary cared bit, so a pattern can still look for
  `z`. Both sides are left-extended by the VCD rule first, so a short literal still pads with `0` (write every bit to leave the
  high bits free), and a mask runs against compressed dumps such as iverilog's
  `b1xxxx`. Under `!=`, only the cared bits must be known: an `x` under a `?`
  does not block the match. `?` needs the `b`/`0b` prefix (a bare `1??0` is
  rejected with a hint), and a mask on a real, string or event signal is an
  error rather than a term that can never hold. A plain 4-state literal is now
  the same comparison with every bit cared, which changes two edge cases: extra
  leading zeros beyond the signal width are harmless (`b00x1` on a 2-bit signal
  used to match nothing), and a malformed value longer than its declared width
  reads as all-`x`, as it already displays. A `1`/`x`/`z` above the width still
  never matches.

### Fixed
- **A binary target and a decimal one with the same digits were de-duplicated
  as one term.** `search` folds repeated terms and clauses by the target as
  written, but a binary target was keyed on its digits with the `b` dropped, so
  `--condition bus=b10 --condition bus=10` (2 and 10) answered only the clause
  written first, and the AND clause `bus=b10,bus=10` reported the intervals of
  one term instead of none. The key now keeps the base (`b10` and `0b10`, one
  spelling of one base, still fold).

## [0.3.0] — 2026-09-06

`--json` output has a fixed shape now, and `trace` is on by default. Both are
breaking changes; migration notes are on each entry below.

### Added
- **[docs/JSON.md](docs/JSON.md): the output schema, written down.** Every
  command's key set, in order, with types and meanings, plus the rules the
  shape follows.
- **`--exact`** makes a wildcard-free `--filter`/`--exclude` pattern match the
  whole name instead of a substring. Without it, `--filter DtsmTrainVal0Min`
  also selects `DtsmTrainVal0Min_strobe` — and a strobe that never moves then
  shows up as a `static` row that reads as the wanted signal's. Patterns
  carrying `*`/`?` are anchored already, so the flag does not change them; it
  applies to both pattern gates, and to `search`'s `--condition`/`--show` name
  resolution. Also available as a `--batch` default (additive, like
  `--verbose`).
- **`dump`, `summary`, `snapshot` and `compare` report what the selection
  caught**, above the rows in text mode (`Matched N signals: …`, a count alone
  past 10) and as `matched: {count, paths}` in JSON. Where a signal is declared
  under several names, the matched name and the canonical name the rows carry
  are both shown (`A -> B`), with a `hint` saying so — previously a query for
  one name came back labelled with another and nothing marked the substitution.
- **`dump` echoes the window it resolved** as `window` in JSON and a
  `Window: …` line in text, matching `summary`. A fractional `--begin` that
  rounded to a neighbouring tick, or landed past the end of the trace, is now
  visible rather than showing up only as an empty result.
- **An empty result says which kind of empty it is**, in `hint` and in text.
  `dump` printed `(no changes in range)` for four different situations; they
  are now told apart: the selection matched nothing; the signals carry no
  recorded data anywhere in the file (present in the hierarchy, never written
  to the dump — no window will help); the window starts after the last event;
  or the signals genuinely held still. A mixed selection reports both halves.
  `summary` says the same when a window past the end of the trace leaves
  everything looking static, and `list`, `snapshot`, `compare`, `search` and
  `tree` each name their own reason: a pattern that missed, a file whose
  hierarchy is empty, an instant before any signal had a value, two instants
  that agree, a condition that never held.
- `summary` rows carry `"unknown": true` when the signal had an x/z bit at any
  point in the window (the baseline value counts, so a signal stuck at `x` is
  reported). The top-level `unknown` count gives the number of such rows. Text
  mode marks the same rows with `unknown`.

### Fixed
- **A time could print in a unit its own rule had ruled out.** `fmt_time`
  picks the smallest unit where the scaled value is under 1000, but tested the
  raw quotient rather than the digits it was about to print: at a 1ps
  timescale, 1us is exactly 1e-6 s, and `1e-6 / 1e-9` is 999.9999999999999 —
  under 1000, then rounded to `"1000ns"`. Which side of the boundary the
  quotient landed on depended on how the seconds were arrived at, so the same
  instant rendered differently from different timescales (`1000ns` from 1ps,
  `1us` from 1ns). Every boundary is now decided on the printed value.

### Changed
- **`--help`'s batch paragraph shows a line instead of only describing one.**
  It now says what batch is for (a large waveform is slow to open, and batch
  pays that once), gives two example lines, and states the one behaviour
  that silently loses results: a failed line is `ok:false` and does not stop
  the run, which still exits 0. One line longer than what it replaced.
- **`--json` output has a fixed shape.** For a given command and set of flags
  the key set is fixed and always present, carrying `null`/`0`/`[]`/`{}` when
  there is nothing to say: shape follows the invocation, never the data.
  Migration:
  - **Duplicate time keys are gone.** Each timestamp was written twice under
    different names — `time`/`time_ticks`, `at`/`at_h`, `begin`/`begin_h`,
    `t1`/`t1_h`, `first_at`/`first_at_h` — and the bare key did not agree with
    itself across commands: `time` was an integer where `at`, `begin` and `t1`
    were strings. Only `<name>_ticks` (int) and `<name>_h` (string) remain.
    Replace `e["time"]` with `e["time_ticks"]`, `d["at"]` with `d["at_h"]`.
  - **One payload key per command, whatever the mode.** `search` answers under
    `rows` in all three modes (was `intervals`/`segments`/`events`) and the row
    shape is shared: an event row fills `begin_*` and leaves `end_*` null.
    `search`'s `events[]` used to collide with `dump`'s under the same name and
    a different shape. `tree` answers under `scopes` in both modes (was
    `scopes`/`chain`), `trace` under `endpoints` in both directions (was
    `drivers`/`loads`); `mode` and `dir` already said which.
  - **`dump`, `summary` and `search` carry `window`** instead of loose
    `begin_*`/`end_*` keys.
  - **Keys no longer come and go with the data.** `hint`, `matched`,
    `total_is_exact`, `changed`, `values`, and the summary row's `unique`,
    `unknown`, `first_at_*` and `last_at_*` are always present; snapshot rows
    always carry `undefined`. Stop testing for a key's presence — test its
    value.
  - **Every result carries `command`**, and the counts `shown`, `truncated`,
    `total`, `total_is_exact` in that order on every command.
  - **New keys**: `window` on `dump`; `matched` and `selected` on `dump` and
    `compare` (`summary` and `snapshot` already had `selected`); `unchanged`
    on `compare`; `total_is_exact` on `list`, `summary`, `snapshot`, `compare`
    and `tree`; `undefined` on every `snapshot` row.
  - **Failures are JSON under `--json`**: `{"command":…,"ok":false,"error":…}`
    on stderr, exit code unchanged. stdout still carries results only.
- **`trace` is on by default** wherever the built-in Verdi NPI backend is, and
  is no longer described as experimental. It used to refuse unless
  `RWAVE_TRACE_EN=1` was set, which only hid a working command behind a
  variable nobody sets. The switch is kept as a kill switch — the command reads
  the elaborated design library, which costs a licence checkout — so
  `RWAVE_TRACE_EN=0` (or `off`/`no`/`false`) refuses outright. An empty value
  reads as "not given", as everywhere else in the CLI, and leaves it on.
- **A flag a command does not read is now an error.** `list --begin 1ns`,
  `dump --at 1ns`, `snapshot --end 1ns`, `info --filter clk` and the like used
  to be accepted and ignored — which also meant a *malformed* value on such a
  flag was ignored, so `list --begin banana` exited 0. They now exit 2 naming
  the flag and what to reach for instead. `--begin`/`--end` belong to `dump`,
  `summary` and `search`; `--at` to `snapshot`, `compare` and `trace`; the
  pattern options to everything but `info`, `tree` and `trace`. Unchanged for
  `--batch` defaults: a session-wide flag still reaches the lines that can use
  it and is ignored by the rest.
- **`search` no longer blames `--end` for a `--begin` past the trace.** With no
  `--end` given the bound is the trace's own last event, so the old
  `end time must be >= begin time` named a flag the user had not written; the
  message now names `--begin` and the last event. An explicitly inverted pair
  still reports the original message.
- **1-bit `x`/`z` print as `bx`/`bz`.** Buses already printed unknowns as
  `b<bits>`; the 1-bit case was the one exception, which left `'x' in value` as
  the only common test — and that matches every `0x` hex value. Now
  `value.startswith('b')` is exactly "has an unknown bit", and no clean value
  (`0`, `1`, `0x…`) starts with `b`. Clean values are unchanged. Migration:
  replace `value in ('x', 'z')` with `value.startswith('b')`; `bx`/`bz` are
  also accepted `--condition` targets, so output still pastes back in.

## [0.2.0] — 2026-09-03

Reading FSDB now takes nothing but a Verdi install: point `VERDI_HOME` at it and
`.fsdb` — and `trace` — just work, with no `LD_LIBRARY_PATH` and no
`RWAVE_FSDB_LIB` to set.

### Changed
- **FSDB (NPI) libraries are auto-discovered from `$VERDI_HOME`.** With a Verdi
  install pointed at by `VERDI_HOME`, `.fsdb` reading and `trace` need nothing
  else — rwave locates `libNPI.so`/`libnpiL1.so` under it, and no
  `LD_LIBRARY_PATH` is required (`libNPI` carries its own `RPATH`, and `npi_init`
  finds the Verdi tree from `$VERDI_HOME`). `RWAVE_FSDB_LIB` / `RWAVE_NPI_L1_LIB`
  stay as overrides for a non-standard layout.
- README is now Chinese ([README.md](README.md)); the English version moves to
  [README_en.md](README_en.md). The two are maintained together.

## [0.1.9] — 2026-08-24

`trace` answers who drives a signal and what reads it — the one question a
waveform alone cannot answer. It reads a second input, so it is opted into
rather than merely available.

### Added
- `trace <file> SIGNAL [--load] [--at T] [--control] [--top NAME] [--kdb DIR]`,
  **off unless `$RWAVE_TRACE_EN` is set**. Drivers and loads come back with the
  statement's source text and `file:line`, `--at T` gives each endpoint its value
  then, and `--control` adds the `if`/`case`/clock-edge conditions that gate the
  assignment. Experimental.

  Connectivity is not in a waveform, so this needs Verdi's elaborated design
  database beside it: an `.fsdb` opened through the built-in NPI backend, whose
  header names the design library (`--kdb` overrides it, and is taken literally
  — there is no directory scan). Every other format, and an `.fsdb` served by
  `$RWAVE_PLUGIN_FSDB`, says so and stops. rwave is a waveform tool; the switch
  keeps that the default reading of what it does.
- `$RWAVE_NPI_L1_LIB`, for a Verdi install whose `libnpiL1.so` does not sit next
  to `libNPI.so`.

### Changed
- **`--kdb`, `--top`, `--driver`, `--load`, and `--control` are `trace`'s,** and
  `trace` refuses the selection and time options it does not use; either is a
  usage error rather than silently ignored. The seven original commands keep
  their existing tolerance for the flags they ignore.
- `trace` takes a second positional argument (the signal), as `tree` does.

### Fixed
- **An external plugin built before 0.1.5 no longer crashes rwave.**
  `snapshot --at` and `compare` segfaulted on one: 0.1.5 appended
  `load_traces_windowed` to the vtable without bumping `abi_version`, so a
  plugin predating the slot passed the version check and then had the slot
  read off the end of its shorter struct — whatever followed it in memory,
  taken for a function pointer and called. 0.1.5's note that such a plugin
  "leaves it NULL" and falls back was wrong: the field is not part of it.
- **A WLF's date is rendered, not printed as a Unix timestamp.** `info` reported
  `1787574929` where every other format shows a date, because a WLF header
  carries seconds since the epoch while VCD and FST carry a date string. It now
  reads `2026-08-24 12:35:29 UTC` — UTC, and labelled, since the timestamp
  carries no zone and the same file must not describe a different instant
  depending on where it is opened.

### Compatibility
- **Plugin ABI is version 2, and rwave requires an exact match.** The vtable
  carries no length, so the version is the only thing that says where it ends;
  appending a field now bumps it. An external plugin built against v1 is
  refused with a rebuild hint instead of being misread — rebuild it against
  `include/rwave_backend.h`, which is already how a plugin is installed. No
  field was removed or reordered, so a rebuild is all it takes.
- Design connectivity stays a Rust trait reached through a defaulted method
  rather than a vtable slot, so `trace` adds nothing to the ABI.

## [0.1.8] — 2026-08-24

A new command for the question a signal list cannot answer — where am I in the
hierarchy — and WLF point queries that seek instead of replaying the run.

### Added
- `tree <file> [SCOPE] [--depth N] [--of SIGNAL]`, on every format. It builds its
  own scope index rather than reusing the flat scope list, so a module of nothing
  but sub-modules is not invisible; `--of` prints a signal's ancestor chain.
  `--depth` counts scopes where `list` counts signals, and is the one command
  that accepts it without `--scope`, measured from the root.

### Changed
- **`--of` is scoped to `tree`,** and `tree` refuses the selection and time
  options it does not use; either is a usage error rather than silently ignored.
  The seven original commands keep their existing tolerance for the flags they
  ignore.
- `tree` takes a second positional argument (its starting scope); other commands
  still reject extra positionals.

### Performance
- **WLF point queries seek.** `snapshot --at` and `compare` on a `.wlf` scan only
  the window rather than the run before it: ~2 ms where a full decode took
  ~600 ms, on a 48 MB capture of 20 M time steps. The carried value is tagged one
  tick before the window, because libwlf cannot report when it last changed.
- **`compare` on a seeking backend reads two instants, not the span between
  them.** A far-apart pair no longer re-reads everything in between (WLF, 20 M
  steps: ~5.5 s → ~0.05 s). Non-seeking backends keep the single pass.

### Fixed
- **Plugin traces are folded to one net entry per tick**, last write wins, with
  consecutive duplicates suppressed; events are exempt. The vendor libraries
  report transport granularity rather than user-visible writes — libwlf delivers
  a wide vector one 32-bit word per callback, which made a 256-bit bus count
  eight `summary` changes per real transition — and its end-of-scan marker
  appended a fake trailing change to every signal.
- WLF scans pass `endDelta = WLF_LAST_DELTA`, so captures logged with
  `-nowlfcollapse` keep their end-tick delta events.
- `--batch` ended a command at the first unquoted `#`, taking the rest as the
  result's label, which made every signal under an unnamed generate block
  unaskable.

### Compatibility
- Plugin ABI unchanged (still version 1). The windowed vtable slot is appended
  per the header's rule; a backend that leaves it NULL falls back to a full
  `load_traces`.

## [0.1.7] — 2026-08-06

Signal selection grows from one option into four that compose: `--scope` picks a
subtree, `--depth` bounds how far below its root to go, `--filter` picks names,
`--exclude` drops them. Behind that, `--filter` changes meaning. It matched a
substring of the whole hierarchical path, so a bare signal name also matched
every *scope* named after it — and RTL names scopes after signals as a matter of
course, a CDC synchronizer instance being conventionally `u_sync_<sig>`, so
asking for one status bit returned it plus every net inside the synchronizer
named for it. A pattern with no separator now matches the leaf name; one
containing a `.` or `/` matches the path.

### Added
- **`--scope`, `--depth`, and `--exclude`** — on every command but `info`, and as
  `--batch` defaults. `--scope` matches segment by segment, never by substring, so
  `u_fifo` cannot select `u_fifo_ctrl`: a bare name selects one instance (`*` and
  `?` allowed) with its descendants, a dotted value matches as a segment-aligned
  suffix. `--depth` is counted from the matched scope, a signal directly in it at
  depth 1, and requires `--scope`. `--exclude` shares `--filter`'s pattern
  language, is applied last, and works on its own.
- **Selection is decided per alias path**: a signal is kept when any one of its
  paths clears every option. That is what makes exclusion safe on a net visible at
  several points in the hierarchy — excluding a synchronizer hides the path inside
  it and keeps the status bit wired through it, while the synchronizer's own nets,
  having no path outside, drop out. `list` prints only the paths that survived
  `--scope`, `--depth`, and `--exclude`; `--filter` hides none. An empty value
  (`--filter ''`) reads as "not given", which is how a `--batch` line lifts an
  inherited default.

### Changed
- **BREAKING: a `--filter` pattern without a separator now matches the leaf
  name.** To keep whole-path matching, put a `.` or `/` in the pattern:
  `--filter 'u_dma.'`. Dropping a *subtree* likewise means naming a path —
  `--exclude 'u_sync_status.'`, not `--exclude u_sync_status`. Plain names are
  unaffected: `clk` and `*_valid` mean what they always did. Leaf names come from
  each signal's scope, never from splitting a path on its last separator, so a VCD
  escaped identifier survives whole (`\foo.bar` in scope `tb` is matched by `bar`,
  not by `tb`).
- **`search` resolves `--condition` and `--show` names within the selection.** It
  has no row filter — those names *are* its selection — so the options narrow the
  lookup, which is usually what turns `matches N signals` into a unique hit; a
  full path bypasses selection entirely. Note for existing `--batch` plans: a
  top-line `--filter` used to be ignored by `search` lines and now narrows them;
  pass `--filter ''` on a line to lift it.
- **The default `--limit` is 500, up from 200,** and a clipped result says so
  plainly: the text notice stands off by a blank line, leads with `TRUNCATED`, and
  names both `--limit N` and `--limit 0`. Under `--json` it gains a `hint` field,
  since `truncated: true` among a dozen keys is easy to skim past; it appears only
  when something was clipped, so no existing key changed.

## [0.1.6] — 2026-08-05

`search`'s event mode moves out of a flag and into the condition itself:
`changed(SIG)` is an edge predicate term, true at exactly the ticks where SIG
transitions. It was the one part of a search that could not be written as a
condition, and being a flag it applied to the whole query — so an edge could
not be scoped to one OR clause, and two signals could not be required to
transition together. Both now fall out of the existing grammar. The
`--changed` flag is removed. Also fixes a VCD correctness bug: mid-file
`$dumpall` checkpoints were parsed as time flowing backwards and their values
dropped.

### Changed
- **`search` event mode is now spelled inside the condition: `changed(SIG)`.**
  `--condition "changed(req),ready=0"` fires at the ticks where `req`
  transitions while `ready=0` holds (level terms evaluated post-update, as
  before; t=0 initialization is not a transition). `changed(a),changed(b)`
  requires both to transition on the same tick — previously inexpressible, as
  was scoping an edge to one OR clause. A `changed()` term may appear in any
  clause, but then every clause must carry one (event ticks and level spans
  cannot merge into one result shape). With no `--show`, event mode defaults
  to showing the `changed()` signals. The JSON `changed` echo field is now an
  array of paths.

### Removed
- **The `--changed` flag.** Its event mode was a variant of `--condition`
  wearing a flag's clothes, and it could not compose with OR clauses. Using it
  now fails with a pointer to the `changed(SIG)` syntax.

### Fixed
- **VCD: mid-file `$dumpall` checkpoints are no longer dropped.** The vendored
  wellen parser treated `$dumpall` as timestep zero; per IEEE 1364-2005
  §18.2.3.9 it is a checkpoint of current values at the *current* time. A
  mid-file checkpoint parsed as time flowing backwards, so its values were
  skipped with a `WARN: time decreased` message, and later redundant
  re-statements of the lost values could register as transitions at wrong
  times. Patched in `vendor/wellen` (see `vendor/PATCHES.md`).

## [0.1.5] — 2026-07-18

A performance point release: `snapshot` and `compare` confined to a single
instant now **seek by time** instead of decoding every selected signal's full
change history. On backends that can seek — the built-in FSDB (NPI) reader and
FST — a point query reads only the data around the instant rather than the whole
run, an order of magnitude or more faster and lighter on large traces.
Whole-file (unbounded) reads are unchanged.

### Performance
- **FSDB seeks with `npi_fsdb_goto_time`.** `snapshot --at T` and `compare` read
  each selected signal's value entering the window plus the changes inside it,
  touching the blocks around `T` instead of streaming the run.
- **FST seeks by data section.** FST files are time-partitioned, so the windowed
  decode reads only the sections overlapping the query. FST frames cannot supply
  each signal's value entering the window (real writers never emit them where it
  would help), so a second narrow pass recovers it for just the signals that did
  not change nearby. Values are canonicalized and duplicate-suppressed exactly
  as in the full decode.
- **`dump` seeks only for wide selections.** It takes the windowed path when a
  query selects more than `STREAMING_SIGNAL_THRESHOLD` (8192) signals and so
  already routes through the memory-bounded collector; narrower `dump`, and
  `summary` and `search` at any width, still decode full histories.
- VCD (no on-disk index — the body is parsed at open) and GHW (section positions
  unused by wellen) cannot seek by time and keep the full decode.

### Internal
- The backend contract gained an optional, appended `load_traces_windowed`
  vtable entry (C ABI in `include/rwave_backend.h`; `abi_version` unchanged, per
  the header's append rule). Backends that leave it NULL — WLF, and any external
  plugin predating it — transparently fall back to a full `load_traces`, so
  their behavior is untouched.

### Compatibility
- Output is byte-for-byte unchanged for every backend and command: the windowed
  path returns exactly the values the full decode did, covered by windowed-vs-
  full equivalence tests for `snapshot`, `compare`, and `dump` (FST additionally
  over every bundled fixture and a multi-section trace).

## [0.1.4] — 2026-06-22

`search --condition` can now express OR. Repeating the flag adds clauses, and
the search holds wherever **any** clause holds (OR-of-ANDs). The canonical use
is multi-channel protocols — one clause per channel to find when *any* channel
handshakes — with no in-string boolean syntax.

### Added
- **Repeatable `--condition` (OR-of-ANDs).** Each `--condition` is one
  comma-separated AND clause; repeating it ORs the clauses. The interval,
  segment, and event modes are unchanged — OR only widens *when* the condition
  holds (the union of each clause's true times); cost scales with the distinct
  signals referenced, not the clause count. Clauses that are identical, only
  term-reordered, or alias-equivalent fold silently (first occurrence kept); the
  same value in different bases (`5` vs `0x5`) does not fold. The echoed
  condition (`condition` / `condition_resolved`, in both text and JSON) renders
  multiple clauses as `(…) OR (…)`; a single clause is unchanged. In `--batch`,
  `--condition` is a repeatable default that a line overrides as a whole group.

### Compatibility
- Every single-`--condition` invocation is byte-for-byte unchanged in text and
  JSON output; no existing JSON key changed name, type, or meaning.

## [0.1.3] — 2026-06-17

### Fixed
- `search --condition` on a real- or string-valued signal no longer matches by
  sniffing the rendered value characters. A real valued `100.0` renders as
  `"100"`, which the old heuristic read as the binary vector `100` (= 4) — so
  `dac=4` spuriously matched and `dac=100` missed. Condition values are now
  classified by the signal's declared kind; non-logic signals (real/string/
  event) never satisfy a numeric or bit-pattern target.
- De-flaked the `batch_fatal_exit_codes` integration test: it now tolerates the
  expected `BrokenPipe` from writing stdin to an rwave that has already exited on
  a fatal or usage error. This surfaced as an intermittent CI failure under the
  `--release` test build, where the child exits fast enough to win the race.

### Performance
- Collapsed the three near-identical value enums (`RawValue`, `ValueRef`,
  `OwnedValue`) into a single `RawValue`. Value-change replay
  (`Wave::for_each_event`) now hands back a borrowed `&RawValue` instead of
  allocating a fresh `String` per change, removing 1–2 heap allocations per
  emitted change on the `dump`/`search` hot path (logic values keep `BitStr`'s
  inline, no-alloc storage). `compare` keeps identical value-equality semantics
  by comparing canonical raw strings; all output is byte-for-byte unchanged —
  the verify-suite parity and byte-identical batch tests still pass.

### Internal
- Split the ~2,300-line `commands.rs` into a `commands/` module: one file per
  subcommand (`info`, `list`, `dump`, `snapshot`, `compare`, `summary`,
  `search`), a shared `common` helpers module, and the dispatch in `mod`. Pure
  code movement — command bodies are byte-for-byte unchanged.
- Deduplicated the built-in WLF/FSDB backends: the identical error-string
  helpers were merged into `plugin/builtin/diag.rs` (the `bridge_err` prefix is
  now a parameter), and the identical self-locating `dladdr` /
  `GetModuleHandleEx` logic into `plugin/builtin/self_path.rs`. Removed an
  unused `parent_dir` helper.
- Documented two long-standing design intents to forestall future regressions:
  the deliberate `< t0` (edge) vs `<= t0` (level) `--begin` boundary split
  between `search` event and interval modes, and that the vendored `fst-reader`
  include-mask sizing — not a guard in `is_set`, which indexes unchecked — is
  what keeps sparse VCS-handle lookups in bounds.

## [0.1.2] — 2026-06-15

A batch-mode point release: load a waveform **once** and run many queries
against it, collapsing N cold loads into one — most valuable for large FSDB/WLF
databases, where each open re-initializes a vendor runtime and re-indexes the
whole hierarchy.

### Added
- **`--batch` mode.** `rwave --batch [--json] <file> [global-opts]` loads the
  waveform once, then reads one command per line from stdin and emits one result
  per command, in input order. Each line is a normal command minus the leading
  `rwave` (e.g. `list --filter clk,state`); a trailing `#label` sets that
  result's id, blank and `#`-comment lines are skipped, and `[global-opts]`
  become per-command defaults that a line may override. With `--json` each result
  is one NDJSON object `{"id","ok","result"|"error"}`; without it, each result is
  a `#label` header line followed by that command's normal text output. Intended
  for pre-planned multi-step debugging — CI gates, scripted extraction, AI
  agents — not adaptive interaction.

### Behavior
- A batch `result` is **byte-for-byte identical** to the equivalent
  `rwave --json <cmd> <file> …` call: single-command and batch share the same
  compute and serialization code. A command's success or failure in batch
  matches single-command mode exactly — only genuinely failing commands (signal
  not found, illegal time, missing required argument, bad condition, …) are
  marked `ok:false`, and a failed command no longer aborts the run: the batch
  continues and exits `0`. Failing to load the file or read the command stream is
  fatal (exit `1`); a usage error such as `--batch` together with a subcommand is
  exit `2`. Every single-command invocation behaves exactly as before.

## [0.1.1] — 2026-06-15

A token-economy and independence point release: compact hex values, a
self-contained test suite, and a documented license-free FSDB path.

### Added
- **Documented the source-only [`rwave-open-fsdb-plugin`](https://github.com/neveltyc/rwave-open-fsdb-plugin)**
  FSDB backend (Synopsys FsdbReader via `$RWAVE_PLUGIN_FSDB`): a second `.fsdb`
  path that, unlike the built-in NPI backend, needs no Verdi-Ultra license at
  runtime, and overrides the built-in when set. The README now organizes WLF /
  FSDB / environment-variable docs into clear subsections. (The external-plugin
  mechanism itself shipped in 0.1.0; this release documents the public, cleaned
  plugin.)

### Changed
- **Multi-bit logic values now print as `0x<hex>`** (lower-case, leading zeros
  stripped) instead of `<decimal> (0x<hex>)`. 1-bit (`0`/`1`/`x`/`z`),
  unknown-bit buses (`b<bits>`), and real/string values are unchanged. Hex is
  the compact, agent-facing representation for hardware values and avoids
  re-encoding the (already-known) signal width as padding; decimal is trivially
  derivable and would overflow a JSON number on wide buses. Affects every
  value-bearing command (`dump`, `snapshot`, `compare`, `summary`, `search
  --show`) in both text and `--json` output. `verify/run.sh` (VCD↔FST parity)
  is unaffected.

### Removed
- **The differential harness against the Python reference tool is gone**
  (`verify/differential.sh`), and the source comments framing rwave as a
  field-for-field reimplementation of `vcd_analyzer.py` are dropped. The port is
  validated; rwave is now developed on its own terms, with `cargo test` plus
  `verify/run.sh` (both reference-free) as the regression net. This frees the
  output to diverge from the reference where a better agent-facing shape exists
  — the hex value format above is the first such change.

## [0.1.0] — 2026-06-13

Folds the WLF and FSDB waveform formats into the main binary and
ships multi-platform binaries with the experimental backends gated per target.

### Added
- **Built-in WLF backend** (Mentor/Questa), experimental, linux-amd64: `.wlf`
  read via `libwlf`, located at runtime through `$RWAVE_WLF_LIB`.
- **Built-in FSDB backend** (Synopsys Verdi NPI), experimental, linux-amd64:
  `.fsdb` read via `libNPI` (`$RWAVE_FSDB_LIB`); needs a Verdi install with a
  **Verdi-Ultra** license at runtime. An external backend set via
  `$RWAVE_PLUGIN_FSDB` overrides it.
- Vendor backends bundle no proprietary binaries or EDA-vendor code and link
  nothing at build time — they `dlopen` a user-supplied, user-licensed vendor
  `.so` located via env var. See the README disclaimer.
- `wlf` / `fsdb` Cargo features (default-on; target-gated to amd64 linux); a
  `--no-default-features` build is pure VCD/FST/GHW with no proprietary
  surface.

### Changed
- **External-plugin discovery is now env-var-only.** A non-native
  extension `<ext>` is served by the cdylib named in `$RWAVE_PLUGIN_<EXT>`;
  the wheel / site-packages scan is gone. Built-in and external backends
  share one C-ABI vtable + adapter, and an external override wins over a
  built-in of the same extension.
- **Releases ship four binaries** (`linux-amd64`, `windows-amd64`,
  `linux-arm64`, `macos-arm64`). The experimental WLF/FSDB backends are
  linux-amd64 only, so the windows / arm64 / macOS binaries are pure
  VCD/FST/GHW core.

### Removed
- The pip-wheel / site-packages plugin install path, and its
  `<format> support not installed … wheel …` error.

## [0.0.4] — 2026-06-08

### Fixed

- **Windows plugin discovery.** `pip install`ed plugins were never
  auto-discovered on Windows — only the `$RWAVE_PLUGIN_<F>` env var
  worked. rwave probed the wrong filename and the wrong paths:
  - The probed cdylib name carried a bogus `lib` prefix. Windows
    cdylibs are `rwave_<f>_backend.dll`, not `librwave_<f>_backend.dll`.
  - A venv keeps packages in `…\Lib\site-packages` (no `pythonX.Y`
    level); the scan assumed the Unix `lib/pythonX.Y/site-packages`
    shape and missed them.
  - `pip install --user` lands in
    `%APPDATA%\Python\Python3XX\site-packages`, which was never
    scanned. It now is.
  Linux discovery is unchanged.

### Changed

- `linux-amd64` release binaries are pinned to the glibc 2.17
  (manylinux2014) baseline again. A native-build shortcut on the CI
  runner had bypassed the zigbuild `.2.17` pin and shipped a binary
  requiring glibc 2.34. `release.yml` now also asserts the baseline
  with `objdump` and fails if any symbol needs glibc > 2.17.

### Docs

- `docs/PLUGIN.md` and `README.md`: corrected the Windows plugin
  filename (no `lib` prefix) and documented the per-platform
  site-packages layouts.

## [0.0.3] — 2026-06-02

### Highlights

- **External-format plugins.** rwave can now load waveform formats
  beyond the built-in VCD/FST/GHW by `dlopen`ing a plugin shared
  library at runtime — see [`docs/PLUGIN.md`](docs/PLUGIN.md) and the
  C header [`crates/rwave/include/rwave_backend.h`](crates/rwave/include/rwave_backend.h)
  for the protocol. rwave itself ships no plugin implementation; the
  C ABI is the public contract.

### Added

- `crates/rwave/include/rwave_backend.h` — public C ABI. One exported
  symbol per plugin: `rwave_backend()` returning a const vtable.
  Versioning lives in the vtable's `abi_version` field, not the symbol
  name. `RWAVE_BACKEND_ABI_VERSION = 1`.
- `crates/rwave/src/plugin/` — discovery (`$RWAVE_PLUGIN_<FORMAT>`
  env var, then site-packages scan) keyed on the file extension, and
  the four user-facing error variants (`PlatformUnsupported`,
  `NotInstalled`, `AbiMismatch`, `LoadFailed`). No format registry —
  the convention "extension `<ext>` is served by the plugin packaged
  as `rwave_<ext>`" is the whole protocol; adding a new format is a
  plugin-side concern with no rwave change required.
- `crates/rwave/src/backend/plugin_backend.rs` — generic
  `WaveformBackend` forwarder that talks to the vtable and adapts
  streamed (`sid`, `time`, `value`) emit calls into per-signal
  `SignalTrace`s.
- `Wave::open` now dispatches by extension: `.vcd` / `.fst` / `.ghw`
  (or no extension) → built-in `wellen` backend; any other extension
  → plugin loader path.
- README gains a "Plugin formats" section.

### Versioning model (three independent counters)

| Counter | Owner | Bumps when |
|---|---|---|
| rwave version | rwave | any rwave change |
| plugin version | plugin author | any plugin change (vendor lib update, decoder fix) |
| ABI version | this protocol | breaking vtable changes only |

The wheel filename in the "not installed" hint is intentionally
version-agnostic — coupling rwave's version into it would falsely
imply that bumping rwave forces a plugin rebuild, which it does not
unless the ABI itself bumps.

### Platform support for the plugin path

Compile-time gated to `linux x86_64` and `windows x86_64`. On other
targets (linux-arm64, macos) opening a non-built-in extension produces
a clean "extension is not supported on this platform" error without
attempting any filesystem or process work. Built-in VCD/FST/GHW paths
are unaffected.

### Changed

- `Cargo.toml` — version bump to `0.0.3`.
- New dependency: `libloading 0.8` (used only on platforms where the
  plugin path is enabled; the stub on other targets does not call it).
- `rwave-linux-amd64` switched from musl-static to glibc-dynamic
  (manylinux2014 baseline) so it can `dlopen` plugins; static musl
  libc does not implement `dlopen`. `rwave-linux-arm64` stays static
  (plugins are compile-time gated off on aarch64). Alpine / musl-only
  x86-64: build from source.
- Release binaries are now built with `--remap-path-prefix` for
  `$HOME`, cargo, and rustup paths, so third-party crate source paths
  no longer leak the build host's user and directory layout.

### Internal

- `cargo test`: +3 unit tests covering `LoadError` text shapes
  (`error_platform_unsupported_message`,
  `error_not_installed_message_is_version_agnostic`,
  `error_abi_mismatch_message_mentions_both_versions`).
- Defensive bound on `Vec::set_len` after the plugin's `var_decls`
  call: clamp `written` to the previously-queried `total` so a
  misbehaving plugin cannot drive `set_len` past capacity.

## [0.0.2] — 2026-05-31

### Highlights

- **New build target: macOS Apple Silicon** (`rwave-macos-arm64`). Built
  natively on `macos-latest` CI runners; Intel macOS deliberately not
  shipped.
- **Cross-version performance baseline** (`bench/`) on a real Verilator
  capture of [VeeRwolf](https://github.com/chipsalliance/Cores-VeeR-EL2)
  RISC-V EL2 core + [Zephyr RTOS](https://github.com/zephyrproject-rtos)
  boot — 10 k signals, 20 µs of simulation, ~63 MB FST. A new GitHub
  Actions workflow (`bench.yml`) runs the harness on every `v*` tag and
  appends the results to the release body.

### Changed

- Truncation messages on `list` / `dump` / `summary` / `search` now end
  with `(use --limit 0 to see all)`.
- `list` reports `no match; try a broader filter or run without --filter
  to browse` when the filter selects zero signals.
- `list --help` row now reads `[--filter K1,K2]  List signals (filter
  matches any alias path)` to reflect what the filter actually does.
- README + agent skill clarify that `--filter` matches *any alias path*
  of a signal — one logical signal can surface many alias rows, and
  `--verbose` lets the consumer collapse them by `id`.

### Artifacts

- `rwave-linux-amd64` — static musl
- `rwave-linux-arm64` — static musl
- `rwave-macos-arm64` — Apple Silicon native
- `rwave-windows-amd64.exe` — MinGW, no extra DLLs
- One `.sha256` per binary

### Internal

- Stimulus cleanup: `verify/stimulus/{edge_cases,wide_bus}` removed —
  their coverage overlapped; the remaining 5 designs each isolate one
  unique source of subtle behavior. Case counts: `verify/run.sh`
  150 → 106, `verify/differential.sh` 150 → 136 (both still
  `PASS=N FAIL=0`).
- `verify/differential.sh` now tolerates the new truncation hint via a
  normalize rule rather than scoring it as a real divergence.
- Agent skill (`skill/SKILL.md`): substantial agent-driven refinements
  from field use — decision-tree, JSON field names, condition semantics,
  multi-signal dump for timeline correlation, event-driven workflow
  pattern.
- `bench/`, `verify/`: new `README.md` in each describing the directory's
  role; the synthetic generator (`bench/gen.py`) is gone — the committed
  dataset is a real run, not procedurally-built.
- `scripts/build-release.sh`: cleanly refuses when asked to build a
  `macos-*` target from a non-Darwin host (cross-compile to Darwin needs
  the Apple SDK and is intentionally out of scope) instead of failing
  partway with a cryptic linker error.

## [0.0.1] — 2026-05-30

First public release. See the [README](README.md) for the command surface,
install, and known differences from the Python reference; this entry only
records what is unique to 0.0.1.

### Highlights

- Seven `--json`-aware commands: `info`, `list`, `dump`, `summary`,
  `snapshot`, `compare`, `search` (interval / segment / event modes).
- VCD and FST input via vendored `wellen`; pure-Rust, zero runtime deps.
- Binary-heap k-way merge replay (`O(n log k)`), per-signal binary search
  for `snapshot`/`compare`, memory-bounded streaming for whole-file commands.

### Artifacts

- `rwave-linux-amd64` — static musl
- `rwave-linux-arm64` — static musl
- `rwave-windows-amd64.exe` — MinGW, no extra DLLs
- One `.sha256` per binary

### Fixed (pre-tag bug scan vs. the Python reference)

- `parse_time`: silent saturation at the `i64::MAX as f64 == 2^63`
  boundary; tightened `>` to `>=`.
- `search` interval/segment: emitted nothing when conditions held throughout
  `[--begin, --end]` and no events fell past `--begin`. Now emits the full
  `[t0, t1)` interval; zero-width windows stay silent (`t0 < t1` guard).
- `cli`: `--version` / `--help` pre-scan no longer hijacks the value of a
  preceding flag (e.g. `--filter --version`).
- `pyrepr`: escape `\\`, `\n`, `\r`, `\t`, ASCII `C0` + `DEL` +
  Latin-1 `C1` + `NBSP` to match CPython `unicode_repr`.
- `condition`: weak-strength `h`/`l` handled consistently across `==`/`!=`
  (rwave maps `h→1`, `l→0` per VCD spec; differs from Python's `val_to_int`
  which rejects them — see README "Known differences").
- `condition`: `Op::Ne` on non-logic (real/string/event) signals no longer
  always returns false.

### Vendored

- `wellen` (BSD-3-Clause) — parser front-end.
- `fst-reader` (BSD-3-Clause) — plus a local fix for an out-of-bounds crash
  on FSTs with sparse/aliased signal handles (observed with VCS output).
