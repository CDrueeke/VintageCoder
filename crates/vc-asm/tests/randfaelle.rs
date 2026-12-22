// SPDX-License-Identifier: GPL-3.0-or-later
//! Randfälle des Assemblers, die das heutige Verhalten festhalten (0.4.0, ohne Änderung der Sprache): Makro-Rekursion, doppeltes `.else`, Makroargumente mit Kommas
//! (W8), `.ifdef`-Randfälle, Zeropage bei Vorwärtsreferenzen, mehrstufige anonyme Labels (W20, Gegenprüfung) und die bitgleiche Wiederholung eines Builds.
use std::path::PathBuf;
use vc_asm::{assemble, listing, to_prg, Options, Policy};
use vc_target::load_cpu;

fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }
fn cpu_von(id: &str) -> vc_target::Cpu { load_cpu(&data(), id).unwrap() }
fn bytes(src: &str) -> Vec<u8> {
    let out = assemble(&format!(".org $0801\n{src}\n"), &cpu_von("6510"), &Options::new("t.asm", Policy::Warn)).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    out.segments.first().map(|s| s.bytes.clone()).unwrap_or_default()
}
fn fehlercodes(cpu: &str, src: &str) -> Vec<String> {
    match assemble(&format!(".org $0801\n{src}\n"), &cpu_von(cpu), &Options::new("t.asm", Policy::Warn)) { Err(d) => d.iter().filter(|x| x.is_error()).map(|x| x.code.to_string()).collect(), Ok(_) => vec![] }
}

#[test]
fn makro_rekursion_ist_e211() {
    assert_eq!(fehlercodes("6510", ".macro rek\n rek\n.endmacro\n rek"), ["E211"]);
    assert_eq!(fehlercodes("6510", ".macro a\n b\n.endmacro\n.macro b\n a\n.endmacro\n a"), ["E211"], "gegenseitige Rekursion");
}

#[test]
fn bedingte_uebersetzung_fehler_und_doppeltes_else() {
    assert_eq!(fehlercodes("6510", ".endif"), ["E210"]);
    assert_eq!(fehlercodes("6510", ".if 1\n nop"), ["E210"]);
    // ein zweites .else wird ignoriert und der Zweig bleibt ausgeschaltet; seit 0.4.0 meldet der Assembler dazu die Warnung W221 (Test unten)
    assert_eq!(bytes(".if 1\n nop\n.else\n inx\n.else\n iny\n.endif"), [0xEA]);
    assert_eq!(bytes(".if 0\n nop\n.else\n inx\n.else\n iny\n.endif"), [0xE8]);
}

#[test]
fn makroargumente_mit_kommas_werden_am_komma_getrennt_w8() {
    // W8 (Verhalten festhalten, nicht ändern): Argumente trennt jedes Komma, auch eines hinter einer Klammer
    assert_eq!(fehlercodes("6510", ".macro m a,b\n lda a\n sta b\n.endmacro\n m ($10),y,$20"), ["E209"]);
    assert_eq!(fehlercodes("6510", ".macro m a,b\n lda a\n sta b\n.endmacro\n m $10,$20,$30"), ["E209"]);
    assert_eq!(bytes(".macro m a,b\n lda a\n sta b\n.endmacro\n m $10,$20"), [0xA5, 0x10, 0x85, 0x20]);
    assert!(fehlercodes("6510", ".macro m a\n lda a\n.endmacro\n m ($10),y").iter().any(|c| c == "E202" || c == "E209"), "ein Argument mit „,y“ gelingt nicht");
}

#[test]
fn ifdef_zaehlt_nur_vorher_definierte_symbole() {
    assert_eq!(bytes(".ifdef spaeter\n nop\n.endif\nspaeter = 1"), Vec::<u8>::new(), "später definiert: heute nicht definiert");
    assert_eq!(bytes("frueh = 1\n.ifdef frueh\n nop\n.endif"), [0xEA]);
    assert_eq!(bytes(".ifndef nie\n nop\n.endif"), [0xEA]);
    assert_eq!(bytes("frueh = 1\n.ifndef frueh\n nop\n.endif"), Vec::<u8>::new());
    assert_eq!(bytes("a = 1\n.ifdef a\n.ifdef b\n inx\n.else\n iny\n.endif\n.endif"), [0xC8], "verschachtelt");
}

#[test]
fn zeropage_bei_vorwaertsreferenzen_folgt_dem_endgueltigen_wert() {
    // der erste Durchlauf plant absolut, der letzte Durchlauf nimmt die Größe des Wertes aus dem vorigen: Zeropage bleibt Zeropage (laut Hilfe „asm-expr“ nur im ersten Durchlauf absolut)
    assert_eq!(bytes("lda tab\ntab = $20"), [0xA5, 0x20]);
    assert_eq!(bytes("lda tab,x\ntab = $20"), [0xB5, 0x20]);
    assert_eq!(bytes("lda tab\ntab = $2000"), [0xAD, 0x00, 0x20]);
    // erzwungen bleibt erzwungen
    assert_eq!(bytes("lda.a tab\ntab = $20"), [0xAD, 0x20, 0x00]);
    assert_eq!(bytes("lda.z tab\ntab = $20"), [0xA5, 0x20]);
}

#[test]
fn mehrstufige_anonyme_labels_verweise_funktionieren_definition_mit_mehreren_zeichen_nicht() {
    // W20 Gegenprüfung: `bne ++`, `bne +++`, `bne --`, `jmp ++` verweisen auf das 2. / 3. nächste `+` bzw. das 2. vorige `-`
    assert_eq!(bytes("- inx\n- iny\n bne -\n bne --\n beq +\n beq ++\n+ nop\n+ nop\n rts"), [0xE8, 0xC8, 0xD0, 0xFD, 0xD0, 0xFA, 0xF0, 0x02, 0xF0, 0x01, 0xEA, 0xEA, 0x60]);
    assert_eq!(bytes(" jmp ++\n nop\n+ nop\n+ rts")[0], 0x4C);
    assert_eq!(bytes(" bne +++\n+ nop\n+ nop\n+ rts")[..2], [0xD0, 0x02]);
    // fehlt das Ziel: E214 (nicht E205)
    assert_eq!(fehlercodes("6510", " bne ++\n nop\n nop\n rts"), ["E214"]);
    assert_eq!(fehlercodes("6510", " bne ++\n+ nop\n rts"), ["E214"]);
    // eine Definition „++ nop“ gibt es nicht: der Befehl `++` ist unbekannt (E205); das ist die Meldung, die in Issue 22 unter W20 steht
    assert!(fehlercodes("6510", " bne ++\n nop\n++ nop\n+ rts").contains(&"E205".to_string()));
}

#[test]
fn wiederholter_bau_ist_bitgleich() {
    let src = ".org $0801\n.macro m a\n lda #a\n sta $d020\n.endmacro\nstart: m 1\n jsr spaeter\n- inx\n bne -\n beq +\n nop\n+ rts\nspaeter: m 2\n rts\ntab: .byte 1,2,3\n";
    let cpu = cpu_von("6510");
    let (a, b) = (assemble(src, &cpu, &Options::new("t.asm", Policy::Warn)).unwrap(), assemble(src, &cpu, &Options::new("t.asm", Policy::Warn)).unwrap());
    assert_eq!(to_prg(&a).unwrap(), to_prg(&b).unwrap());
    assert_eq!(listing(&a), listing(&b));
    assert_eq!(a.symbols, b.symbols);
    assert_eq!(a.passes, b.passes);
    assert_eq!(vc_asm::vice_labels(&a), vc_asm::vice_labels(&b));
}

#[test]
fn zweites_else_und_elseif_nach_else_ergeben_w221_und_lassen_sich_abschalten() {
    let warn = |src: &str, aus: &[&str]| -> Vec<(String, usize)> {
        let mut o = Options::new("t.asm", Policy::Warn); o.no_warn = aus.iter().map(|s| s.to_string()).collect();
        let out = assemble(&format!(".org $0801\n{src}\n"), &cpu_von("6510"), &o).unwrap();
        out.warnings.iter().filter(|w| w.code == "W221").map(|w| (w.code.to_string(), w.line)).collect()
    };
    assert_eq!(warn(".if 1\n nop\n.else\n inx\n.else\n iny\n.endif", &[]), [("W221".to_string(), 6)]);
    assert_eq!(warn(".if 0\n nop\n.else\n inx\n.elseif 1\n iny\n.endif", &[]), [("W221".to_string(), 6)]);
    assert!(warn(".if 1\n nop\n.elseif 0\n inx\n.else\n iny\n.endif", &[]).is_empty(), "regulär: kein W221");
    assert!(warn(".if 1\n nop\n.else\n inx\n.else\n iny\n.endif", &["W221"]).is_empty(), "abschaltbar");
    assert_eq!(warn(".macro m\n.if 1\n nop\n.else\n inx\n.else\n iny\n.endif\n.endmacro\n m\n m", &[]).len(), 1, "je Zeile nur einmal, auch bei mehrfacher Makroexpansion");
}

#[test]
fn pc_zuweisung_warnt_und_aendert_keine_bytes() {
    let cpu = vc_target::load_cpu(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")), "6510").unwrap();
    let bauen = |src: &str, aus: &[&str]| { let mut o = vc_asm::Options::new("t.asm", vc_asm::Policy::Warn); o.no_warn = aus.iter().map(|s| s.to_string()).collect(); vc_asm::assemble(src, &cpu, &o).unwrap() };
    let mit = bauen(" .org $1000\n .pc = $2000\n rts\n", &[]);
    let ohne = bauen(" .org $1000\n rts\n", &[]);
    assert_eq!(mit.segments.iter().map(|s| (s.start, s.bytes.clone())).collect::<Vec<_>>(), ohne.segments.iter().map(|s| (s.start, s.bytes.clone())).collect::<Vec<_>>());
    assert_eq!(mit.warnings.iter().map(|w| (w.code.to_string(), w.line)).collect::<Vec<_>>(), [("W223".to_string(), 2)]);
    // auch ohne Leerzeichen, in Großschreibung, mit += und in einer Schleife nur einmal je Zeile
    for src in [" .org $1000\n.PC=$2000\n rts\n", " .org $1000\n .for i = 0, i < 3, i += 1\n .pc = $2000\n .endfor\n rts\n"] {
        assert_eq!(bauen(src, &[]).warnings.iter().filter(|w| w.code == "W223").count(), 1, "{src}");
    }
    assert!(bauen(" .org $1000\n .pc = $2000\n rts\n", &["W223"]).warnings.is_empty(), "abschaltbar");
    // `.pc` als Label und die richtigen Schreibweisen bleiben still
    assert!(bauen(" .org $1000\nstart:\n.pc: rts\n jmp .pc\n *= $2000\n rts\n", &[]).warnings.is_empty());
}

/// Regression dev#66 (öffentlich #37): `.basicstub` ohne Argument stürzte ab. Jede Direktive ohne Argument (und mit leerem Argument nach Komma)
/// darf höchstens eine Meldung liefern, nie eine Panik.
#[test]
fn direktiven_ohne_argument_paniken_nicht() {
    let namen = ".addr .align .assert .atascii .bank .basicstub .be16 .be32 .branchlong .break .byte .cartridge .const .continue .cpu .cycles .db .dw .dword .else .elseif .encoding .endcycles .endenum .endfor .endif .endmacro .endrelocate .endrepeat .endstruct .enum .error .exitmacro .fill .for .function .hex .if .ifdef .ifndef .incbin .lohitable .long .macro .org .petscii .relocate .repeat .retaddr .run .screencode .segment .set .struct .target .text .textlen .textnull .textshift .var .warning .word";
    let mut panik = vec![];
    for n in namen.split_whitespace() {
        for arg in ["", " ,", " ,,", " \"\"", " 1,"] {
            let src = format!(".org $0801\n{n}{arg}\n nop\n");
            let r = std::panic::catch_unwind(|| assemble(&src, &cpu_von("6510"), &Options::new("t.asm", Policy::Warn)).map(|_| ()).map_err(|d| d.len()));
            if r.is_err() { panik.push(format!("{n}{arg}")); }
        }
    }
    assert!(panik.is_empty(), "Panik bei: {panik:?}");
}

#[test]
fn basicstub_ohne_argument_ist_fehler() {
    let f = fehlercodes("6510", ".basicstub");
    assert_eq!(f, ["E202"], "{f:?}");
}
