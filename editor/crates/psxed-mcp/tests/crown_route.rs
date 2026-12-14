//! Replay a saved Cortex diagnostic disc through the real MCP transport.
mod common;

#[test]
#[ignore = "requires a Cortex diagnostic disc and reference emulator"]
fn crown_route() {
    let root = std::env::var_os("CORTEX_CROWN_TEST_ROOT").expect("set CORTEX_CROWN_TEST_ROOT");
    let root = std::path::PathBuf::from(root);
    let route = std::env::var("CORTEX_TEST_ROUTE").unwrap_or_else(|_| "crown".into());
    assert!(matches!(route.as_str(), "crown" | "assay" | "plunge"));
    let project = if route == "plunge" {
        "projects/cortex-gallery"
    } else {
        "projects/cortex-cleft"
    };
    let mut client = common::Client::start(
        &[
            "--project",
            project,
            "--frontend",
            "./frontend",
            "--scratch",
            "./scratch",
        ],
        &[],
        &root,
    );
    let req = std::fs::read_to_string(root.join(format!("{route}-playtest.json"))).unwrap();
    let mut args: serde_json::Value = serde_json::from_str(&req).unwrap();
    args["skip_build"] = true.into();
    args["cpu_cycles"] = true.into();
    let report = client.ok("playtest", args.clone());
    println!("{}", report.text);
    assert!(report.text.contains("Grapple passed"));
    if route == "plunge" {
        assert!(report.text.contains("Charged drop connected at tick"));
    }
    assert!(report.text.contains("CPU budget over"));
    args["cpu_cycles"] = false.into();
    assert_eq!(
        std::fs::read(root.join("scratch/playtest/tape.csv")).unwrap(),
        std::fs::read(root.join(format!("{route}.csv"))).unwrap()
    );
    args["grapple_landing"][1] = 0.into();
    assert!(client
        .call("playtest", args)
        .err()
        .unwrap()
        .contains("Outside landing"));
}
