//! Runs the validator over the fictitious invoices in `samples/`.

use nfe_core::{validate, Report, Severity};
use std::path::PathBuf;

fn sample(name: &str) -> Report {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../samples")
        .join(name);
    let xml = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    validate(&xml)
}

fn codes(report: &Report, severity: Severity) -> Vec<&'static str> {
    report
        .checks
        .iter()
        .filter(|c| c.severity == severity)
        .map(|c| c.code)
        .collect()
}

fn errors(name: &str) -> (bool, Vec<&'static str>) {
    let r = sample(name);
    let e = codes(&r, Severity::Error);
    // Every sample is marked as a test-environment invoice, so this warning is always present.
    assert!(
        codes(&r, Severity::Warning).contains(&"xml.homologation"),
        "{name}"
    );
    (r.valid, e)
}

#[test]
fn valid_nfe_passes_every_check() {
    let r = sample("01-nfe-valid.xml");
    assert!(r.valid);
    assert!(codes(&r, Severity::Error).is_empty());
    for code in [
        "key.check_digit_ok",
        "key.fields_match",
        "key.protocol_ok",
        "issuer.cnpj_ok",
        "recipient.cnpj_ok",
        "items.lines_ok",
        "totals.ok",
        "payment.ok",
    ] {
        assert!(codes(&r, Severity::Ok).contains(&code), "missing {code}");
    }
}

#[test]
fn valid_nfce_without_recipient_passes() {
    let (valid, e) = errors("02-nfce-valid.xml");
    assert!(valid, "{e:?}");
}

#[test]
fn wrong_totals_are_reported() {
    let (valid, e) = errors("03-nfe-wrong-totals.xml");
    assert!(!valid);
    assert_eq!(e, ["items.line_total", "totals.invoice_total"]);
}

#[test]
fn bad_access_key_is_reported() {
    let (valid, e) = errors("04-nfe-bad-access-key.xml");
    assert!(!valid);
    assert_eq!(e, ["key.check_digit"]);
}

#[test]
fn invalid_cnpj_and_number_mismatch_are_reported() {
    let (valid, e) = errors("05-nfe-invalid-cnpj.xml");
    assert!(!valid);
    assert_eq!(e, ["key.field_mismatch", "recipient.cnpj_invalid"]);
}

#[test]
fn hostile_or_foreign_input_never_panics() {
    let xxe = r#"<?xml version="1.0"?><!DOCTYPE x [<!ENTITY e SYSTEM "file:///etc/passwd">]><NFe>&e;</NFe>"#;
    let cases = ["", "not xml", "<a><b></a>", xxe, "<html><body/></html>"];
    for input in cases {
        let r = validate(input);
        assert!(!r.valid, "{input:?} should fail");
        assert!(r.errors >= 1);
    }
    let r = validate(xxe);
    assert_eq!(codes(&r, Severity::Error), ["xml.unreadable"]);
}

#[test]
fn oversized_input_is_refused() {
    let big = format!("<NFe>{}</NFe>", " ".repeat(nfe_core::MAX_BYTES));
    assert_eq!(codes(&validate(&big), Severity::Error), ["xml.unreadable"]);
}
