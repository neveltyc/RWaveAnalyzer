# verify/ — correctness regression net

One harness over committed stimulus, plus spare edge-case fixtures.
Together they form the project's "does it still do the right thing"
baseline. Performance lives in [`bench/`](../bench).

## Harness

| script | what it checks | reference required |
|---|---|---|
| `run.sh` | every command runs on both VCD and FST without error, the value-bearing commands produce identical output across the two formats for the same design, `search`'s three modes agree across formats (and `changed()` selects event mode), and batch mode frames and isolates results | no — only needs the built `rwave` |

Run:

```sh
cargo build --release
bash verify/run.sh
```

Expected: `RESULT: PASS=N FAIL=0`. `N` depends on the stimulus set, so the
count is not pinned here.

## Stimulus sets

| dir | how it was made | who consumes it |
|---|---|---|
| `fixtures/` | hand-crafted small VCDs (≤1 KB) targeting one edge case each: bus ranges, escaped identifiers, search predicate fodder, handshake protocol, a minimal baseline; `packed_real`, `malformed_bitvec` and `verilator_2d_array` are FSTs from the wellen and fst-reader test suites (BSD-3-Clause) | spare edge-case stimulus, kept for ad-hoc checks and future integration tests |
| `stimulus/` | iverilog-generated VCD+FST pairs from `stimulus_src/`; `$date`/`$version` blocks are normalized at generation so committed bytes are host-independent | `run.sh` (smoke + VCD/FST parity) |
| `stimulus_src/` | the SystemVerilog testbenches behind `stimulus/`. Five designs, each isolating one source of subtle behavior: `counter_fsm` (params and statics), `handshake_proto` (search-friendly valid/ready), `hier_deep` (nested scopes), `real_event` (non-logic value kinds), `xz_tristate` (4-state x/z handling) | `scripts/gen-stimulus.sh` reproduces `stimulus/` from these |

## Regenerating `stimulus/`

Only when a `.v` testbench is intentionally changed:

```sh
scripts/gen-stimulus.sh
```

Requires `iverilog`, `vvp`, `vcd2fst`. The script normalizes `$date` and
`$version` so the committed VCDs/FSTs are byte-identical across machines.

## Adding a new design

1. Drop `verify/stimulus_src/<name>.v` (Verilog or SystemVerilog).
2. Append `<name>` to the `tbs=(…)` list in `scripts/gen-stimulus.sh`.
3. Append `<name>` to the `designs=(…)` list in `verify/run.sh`.
4. Run `scripts/gen-stimulus.sh` to populate `verify/stimulus/<name>.{vcd,fst}`.
5. Run `verify/run.sh` to confirm parity. Commit the new `.v` plus the
   generated waveform pair.

## Manual NPI checks

`trace` needs a Verdi install, a licence, and a design database, so it cannot be
covered here. `npi/` holds a fixture and the checks to run by hand on a machine
that has them.
