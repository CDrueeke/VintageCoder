// SPDX-License-Identifier: GPL-3.0-or-later
//! `vcc basic` mit `#include … loader` je System (Commodore und Atari)
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn vcc_basic_haengt_die_loader_an() {
    let d = std::env::temp_dir().join(format!("vc-loadercmd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("graphics")).unwrap();
    std::fs::copy(root().join("examples/c64/figur/graphics/bit.vcsprite"), d.join("graphics/bit.vcsprite")).unwrap();
    std::fs::copy(root().join("examples/atari/figur/graphics/bit1.vcpmg"), d.join("graphics/bit1.vcpmg")).unwrap();
    for (system, medium, ext) in [("c64", "bit.vcsprite", "prg"), ("c128", "bit.vcsprite", "prg"), ("mega65", "bit.vcsprite", "prg"), ("atari8", "bit1.vcpmg", "bas")] {
        let name = medium.split('.').next().unwrap();
        std::fs::write(d.join("a.bas"), format!("GOSUB @load_{name}\n#include \"graphics/{medium}\" loader\n")).unwrap();
        let out = d.join(format!("{system}.{ext}"));
        let o = Command::new(env!("CARGO_BIN_EXE_vcc")).env("VC_TEST_ISOLATION", "1").env("VC_LANG", "de").env("VC_DATA", root().join("data"))
            .current_dir(&d).args(["basic", "a.bas", "--target", system, "-o", out.to_str().unwrap()]).output().unwrap();
        assert!(o.status.success(), "{system}: {}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(std::fs::read(&out).unwrap().len() > 200, "{system}: Loader samt DATA fehlt");
    }
    std::fs::remove_dir_all(&d).ok();
}
