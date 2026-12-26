# Local patches to vendored code

Changes applied to vendored sources after import. Re-apply (or re-check) each
entry when updating a vendor copy.

## wellen (`vendor/wellen`, upstream ekiwi/wellen v0.25.7)

### 1. Malformed values read as x / NaN instead of panicking

- **Files:** `vendor/wellen/src/vcd.rs` (`decode_vcd_bit_vec_change`, id
  lookups); `vendor/wellen/src/wavemem.rs` (real and string encoding,
  undeclared ids); `vendor/wellen/src/signal/map.rs` (`get_index`); `vendor/wellen/src/stream.rs`;
  `vendor/wellen/src/hierarchy.rs` (`SignalRef::from_index`).
- **Change:** on a logic id, an invalid character (a real `rnan`/`r1` written
  to it) or a 1/x/z beyond the declared width reads as x (all-`x` for a
  vector); extra leading zeros are dropped (`b01` on 1 bit is 1); an empty
  body (`b !`) is 0. A real that does not parse is NaN; a string value
  without its `s` prefix is kept as written. A 1-bit value takes pymtl3's
  `0b` prefix like a vector does, a bare `b`/`B` is 0, and a stray letter
  (`bb`, `b0b`) is x, as on a vector. A value change on an id no `$var` declared (`1!!`) is skipped
  with one warning per process, on both the dense-id path (`wavemem.rs`) and
  the id-map path (`vcd.rs`, `lookup.get`, which hands the miss on as
  `u64::MAX`). `SignalRef::from_index` (`hierarchy.rs`) returns None for an
  index that does not fit, and `signal/map.rs` `get_index` and `stream.rs`
  treat it as absent (only `wellen::stream`, which rwave does not use, reaches
  them).
  Upstream panics on each (or, for a 1-bit id, reads the last character).
  (NaN and -0 are canonicalized on the rwave side, `backend::canon_real`, for
  every backend; wellen is not patched for that.)
- **On next sync:** re-apply. Upstream main (bf7ac6c, not in 0.25.7) fails the
  whole file on an undeclared id; keep skipping such lines. The rest still
  panics there.

### 2. UTF-8 BOM before the header

- **File:** `vendor/wellen/src/vcd.rs`, `read_command`.
- **Change:** a leading `EF BB BF` is skipped; upstream rejects the file as
  not a VCD.
- **On next sync:** re-apply.

### 3. Parse-time warnings go to stderr

- **Files:** `vendor/wellen/src/{stream.rs,wavemem.rs,fst.rs}`.
- **Change:** `println!` → `eprintln!` for the "time decreased" warning and
  the FST VHDL type notes; on stdout they broke `--json` output. The
  warnings rwave moved or added ("time decreased" here, the undeclared-id one
  in patch 1) use rwave's `Warning:` prefix and print once per process. The
  statistics printers stay on stdout (rwave never calls them).
- **On next sync:** re-apply.

### 4. Reassembled buses keep every input's changes

- **File:** `vendor/wellen/src/signal/transform.rs` (`transform_bv_signal`,
  `on_change`).
- **Change:** each input of a derived signal is walked from its own first
  change; its bits are x until then. Upstream used a time index as a change
  index (wrong values, or a panic, on a bus that starts after another signal)
  and never advanced an input that starts later than the first one.
- **Upstream:** the first half is [ekiwi/wellen#149][w149], open.
- **On next sync:** re-apply unless both are fixed; #149 alone is not enough.

### 5. FST bit vectors that are not a bit string read as x

- **File:** `vendor/wellen/src/fst.rs` (`SignalWriter::add_change`).
- **Change:** [ekiwi/wellen#147][w147] as is. `backend/fst_window.rs` applies
  the same rule.
- **On next sync:** drop once #147 is merged.

### 6. Verilator 2-D array elements with equal indices

- **File:** `vendor/wellen/src/hierarchy.rs`.
- **Change:** [ekiwi/wellen#154][w154] as is: `grid[0][0]` is
  `grid.[0].[0]`, not `grid.[0].grid.[0].`.
- **On next sync:** drop once #154 is merged.

[w147]: https://github.com/ekiwi/wellen/pull/147
[w149]: https://github.com/ekiwi/wellen/pull/149
[w154]: https://github.com/ekiwi/wellen/pull/154

## fst-reader (`vendor/fst-reader`, upstream ekiwi/fst-reader v0.17.1)

### 1. Include mask covers every requested handle

- **File:** `vendor/fst-reader/src/reader.rs`, `read_signals`.
- **Change:** the mask is sized by the largest handle, not by the number of
  signals; VCS writes handles past the latter, which panicked.
- **On next sync:** re-apply.
