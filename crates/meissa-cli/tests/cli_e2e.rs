use std::path::Path;
use std::process::Command;

use serde_json::Value;
use tempfile::tempdir;

#[path = "../../meissa-core/tests/common/mod.rs"]
mod common;

use common::{validate_linear_dng_bytes, write_synthetic_cfa_dng, SyntheticCfaDngParams};
use meissa_core::BayerPattern;

fn meissa_bin() -> &'static str {
    env!("CARGO_BIN_EXE_meissa")
}

#[test]
fn cli_inspect_process_and_batch_json() {
    let dir = tempdir().unwrap();
    let in_dir = dir.path().join("in");
    let out_dir = dir.path().join("out");
    std::fs::create_dir_all(&in_dir).unwrap();

    let std_file = in_dir.join("normal.dng");
    let dual_file = in_dir.join("dual.dng");

    write_synthetic_cfa_dng(
        &std_file,
        &SyntheticCfaDngParams {
            width: 96,
            height: 96,
            pattern: BayerPattern::Rggb,
            ..Default::default()
        },
        |_y, _x, ch| [0.4, 0.3, 0.2][ch],
    )
    .unwrap();

    write_synthetic_cfa_dng(
        &dual_file,
        &SyntheticCfaDngParams {
            width: 128,
            height: 128,
            pattern: BayerPattern::Rggb,
            dual_iso: Some((1, 2.5)),
            ..Default::default()
        },
        |y, x, _ch| 0.015 + 0.08 * (x as f32 / 128.0) + 0.03 * (y as f32 / 128.0),
    )
    .unwrap();

    // 1. inspect --json on dual ISO file
    let inspect_out = Command::new(meissa_bin())
        .args(["inspect", dual_file.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(
        inspect_out.status.success(),
        "inspect failed: {}",
        String::from_utf8_lossy(&inspect_out.stderr)
    );
    let inspect_json: Value = serde_json::from_slice(&inspect_out.stdout).unwrap();
    assert_eq!(inspect_json["dual_iso"]["is_dual_iso"], true);
    assert_eq!(inspect_json["dual_iso"]["phase"], 1);

    // 2. process --json on single file
    let single_out = dir.path().join("single_out.dng");
    let proc_out = Command::new(meissa_bin())
        .args([
            "process",
            dual_file.to_str().unwrap(),
            "-o",
            single_out.to_str().unwrap(),
            "--mode",
            "auto",
            "--bit-depth",
            "f32",
            "--compression",
            "none",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        proc_out.status.success(),
        "process failed: {}",
        String::from_utf8_lossy(&proc_out.stderr)
    );
    let proc_json: Value = serde_json::from_slice(&proc_out.stdout).unwrap();
    assert_eq!(proc_json["effective_mode"], "DualIsoFullRes");
    assert_eq!(proc_json["output_width"], 128);
    assert_eq!(proc_json["output_height"], 128);
    let bytes = std::fs::read(&single_out).unwrap();
    validate_linear_dng_bytes(&bytes, 128, 128, 32, 1, true, true);

    // 3. batch --json across both files
    let batch_out = Command::new(meissa_bin())
        .args([
            "batch",
            in_dir.to_str().unwrap(),
            "-o",
            out_dir.to_str().unwrap(),
            "--jobs",
            "2",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        batch_out.status.success(),
        "batch failed: {}",
        String::from_utf8_lossy(&batch_out.stderr)
    );
    let batch_json: Value = serde_json::from_slice(&batch_out.stdout).unwrap();
    assert_eq!(batch_json["total"], 2);
    assert_eq!(batch_json["succeeded"], 2);
    assert_eq!(batch_json["failed"], 0);
    assert!(Path::new(&out_dir.join("normal.dng")).exists());
    assert!(Path::new(&out_dir.join("dual.dng")).exists());

    // 4. process --mode raw-denoise --lensfun --lensfun-db
    let xml_path = dir.path().join("lensfun.xml");
    std::fs::write(
        &xml_path,
        r#"<lensdatabase version="2">
            <lens>
                <maker>Canon</maker>
                <model>EF 50mm f/1.4 USM</model>
                <cropfactor>1.0</cropfactor>
                <calibration>
                    <vignetting model="pa" focal="50" aperture="2.8" distance="1000" k1="-0.2" k2="0.0" k3="0.0" />
                    <tca model="linear" focal="50" kr="1.002" kb="0.998" />
                </calibration>
            </lens>
        </lensdatabase>"#,
    )
    .unwrap();
    let dn_out = dir.path().join("dn_lensfun.dng");
    let dn_res = Command::new(meissa_bin())
        .args([
            "process",
            std_file.to_str().unwrap(),
            "-o",
            dn_out.to_str().unwrap(),
            "--mode",
            "raw-denoise",
            "--demosaic",
            "rcd",
            "--lensfun",
            "--lensfun-db",
            xml_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        dn_res.status.success(),
        "raw-denoise+lensfun failed: {}",
        String::from_utf8_lossy(&dn_res.stderr)
    );
    let dn_json: Value = serde_json::from_slice(&dn_res.stdout).unwrap();
    assert_eq!(dn_json["effective_mode"], "RawDenoise");
    assert_eq!(dn_json["lensfun"]["vignetting_applied"], true);
    assert_eq!(dn_json["lensfun"]["tca_applied"], true);

    // 5. Reject conflicting Dual ISO + Super Pixel flags.
    let conflict_res = Command::new(meissa_bin())
        .args([
            "process",
            std_file.to_str().unwrap(),
            "-o",
            dir.path().join("conflict.dng").to_str().unwrap(),
            "--mode",
            "superpixel",
            "--force-dual-iso",
        ])
        .output()
        .unwrap();
    assert!(!conflict_res.status.success());
    let stderr = String::from_utf8_lossy(&conflict_res.stderr);
    assert!(
        stderr.contains("Dual ISO and Super Pixel"),
        "expected mutual exclusion error, got: {stderr}"
    );
}
