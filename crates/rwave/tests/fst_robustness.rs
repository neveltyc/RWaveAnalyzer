// FST files whose payload or hierarchy a reader can trip over. Each is read
// twice: `dump` decodes the whole file, `snapshot` seeks (backend/fst_window.rs).

use std::path::Path;
use std::process::Command;

fn run(fixture: &str, args: &[&str]) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verify/fixtures").join(fixture);
    let out = Command::new(env!("CARGO_BIN_EXE_rwave"))
        .args(args)
        .arg(path)
        .output()
        .expect("spawn rwave");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A double whose eight bytes are all ASCII '0'/'1' is stored bit-packed.
#[test]
fn packed_reals_decode() {
    let out = run("packed_real.fst", &["--json", "dump"]);
    assert!(out.contains("1398043286095289\""), "{out}"); // 0x3030303030303030
    let out = run("packed_real.fst", &["--json", "snapshot", "--at", "0ns"]);
    assert!(out.contains("1398043286095289\""), "{out}");
}

/// A real parameter declared as a 64-bit vector but stored as raw f64 bytes
/// reads as x, and the signals next to it keep their values.
#[test]
fn malformed_bit_vector_reads_as_x() {
    let x = format!("\"path\":\"top.WINDOW\",\"value\":\"b{}\"", "x".repeat(64));
    for args in [&["--json", "dump"][..], &["--json", "snapshot", "--at", "7ns"]] {
        let out = run("malformed_bitvec.fst", args);
        assert!(out.contains(&x), "{out}");
        assert!(out.contains("\"path\":\"top.WIDTH\",\"value\":\"0x8\""), "{out}");
        assert!(out.contains("\"path\":\"top.clk\",\"value\":\"1\""), "{out}");
    }
}

/// `grid[0][0]`: an inner index equal to its parent's is not dropped.
#[test]
fn two_dimensional_array_elements_keep_their_names() {
    let out = run("verilator_2d_array.fst", &["--json", "list"]);
    for p in ["[0].[0]", "[0].[1]", "[1].[0]", "[1].[1]"] {
        assert!(out.contains(&format!("\"path\":\"top.grid.{p}[3:0]\"")), "{out}");
    }
}
