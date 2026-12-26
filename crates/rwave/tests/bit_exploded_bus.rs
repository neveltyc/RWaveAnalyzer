// A bus dumped one bit per `$var` (Questa/ModelSim style) is reassembled by
// wellen into a derived signal. It must read its own bits, not another
// signal's, and not be grouped as an alias of one (here `a`).

use std::process::Command;

fn rwave() -> &'static str {
    env!("CARGO_BIN_EXE_rwave")
}

fn write_vcd(path: &std::path::Path) {
    std::fs::write(
        path,
        "$timescale 1ns $end\n$scope module top $end\n\
         $var wire 1 # a $end\n\
         $var wire 1 ! d [0] $end\n$var wire 1 \" d [1] $end\n$var wire 1 $ d [2] $end\n\
         $upscope $end\n$enddefinitions $end\n\
         #0\n1#\n0!\n0\"\n0$\n#10\n1!\n1\"\n#20\n0#\n0!\n0\"\n1$\n",
    )
    .unwrap();
}

fn run(args: &[&str]) -> String {
    let out = Command::new(rwave()).args(args).output().expect("spawn rwave");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn bit_exploded_bus_keeps_its_data() {
    let vcd = std::env::temp_dir().join("rwave_bit_exploded_bus.vcd");
    write_vcd(&vcd);
    let f = vcd.to_str().unwrap();

    let out = run(&["--json", "dump", f, "--filter", "d[2:0]", "--exact"]);
    let vals: Vec<&str> = out
        .split("\"value\":\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .collect();
    assert_eq!(vals, ["0x0", "0x3", "0x4"], "{out}");

    // The scalar `a` is its own signal, not an alias of the derived bus.
    let out = run(&["--json", "snapshot", f, "--at", "15ns"]);
    assert!(out.contains("\"path\":\"top.a\""), "{out}");
    assert!(out.contains("\"path\":\"top.d[2:0]\""), "{out}");
    assert!(!out.contains("aliases"), "{out}");

    let out = run(&["search", f, "--condition", "d[2:0]=3", "--exact"]);
    assert!(out.contains("10ns"), "{out}");

    let _ = std::fs::remove_file(&vcd);
}

/// `(time_ticks, value)` of every change of `top.bus`, whose two bits are the
/// ids `!` (bit 1) and `"` (bit 0); `#` is an unrelated clock.
fn bus_changes(name: &str, body: &str) -> Vec<(u64, String)> {
    let vcd = std::env::temp_dir().join(name);
    std::fs::write(
        &vcd,
        format!(
            "$timescale 1ns $end\n$scope module top $end\n\
             $var wire 1 ! bus [1] $end\n$var wire 1 \" bus [0] $end\n\
             $var wire 1 # clk $end\n$upscope $end\n$enddefinitions $end\n{body}"
        ),
    )
    .unwrap();
    let out = run(&["--json", "dump", vcd.to_str().unwrap(), "--filter", "bus"]);
    let _ = std::fs::remove_file(&vcd);
    out.split("\"time_ticks\":")
        .skip(1)
        .map(|s| {
            let t = s.split(',').next().unwrap().parse().unwrap();
            let v = s.split("\"value\":\"").nth(1).unwrap().split('"').next().unwrap();
            (t, v.to_string())
        })
        .collect()
}

fn owned(v: &[(u64, &str)]) -> Vec<(u64, String)> {
    v.iter().map(|(t, s)| (*t, s.to_string())).collect()
}

#[test]
fn bus_that_starts_after_another_signal_keeps_its_first_values() {
    let got = bus_changes(
        "rwave_bus_late.vcd",
        "#0\n0#\n#1\n0!\n0\"\n#2\n1!\n1\"\n#3\n0!\n0\"\n#4\n1#\n",
    );
    assert_eq!(got, owned(&[(1, "0x0"), (2, "0x3"), (3, "0x0")]));
}

#[test]
fn bits_that_start_at_different_times_read_x_until_then() {
    let got = bus_changes(
        "rwave_bus_staggered.vcd",
        "#0\n1!\n#1\n1\"\n#2\n0!\n#3\n0\"\n#4\n1\"\n",
    );
    assert_eq!(got, owned(&[(0, "b1x"), (1, "0x3"), (2, "0x1"), (3, "0x0"), (4, "0x1")]));
}

#[test]
fn a_bit_that_is_never_dumped_leaves_the_others_readable() {
    let got = bus_changes("rwave_bus_missing_bit.vcd", "#0\n0#\n#5\n1!\n#6\n0!\n");
    assert_eq!(got, owned(&[(5, "b1x"), (6, "b0x")]));
}
