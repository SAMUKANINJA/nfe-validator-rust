//! Offline checks for Brazilian electronic invoices (NF-e model 55 and NFC-e model 65).
//!
//! [`validate`] reads the XML and returns a [`Report`] with one entry per check. Each entry
//! has a stable `code` and plain `params`, so any interface can translate it. Nothing is
//! sent anywhere: this crate has no network or file system access.

pub mod doc;
pub mod key;
mod xml;

use rust_decimal::Decimal;
use serde::Serialize;
use std::collections::BTreeMap;
use std::str::FromStr;
use xml::Node;

pub use xml::MAX_BYTES;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Ok,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    /// Group the check belongs to: xml, key, issuer, recipient, items, totals, payment.
    pub group: &'static str,
    /// Stable identifier such as `key.check_digit`.
    pub code: &'static str,
    pub severity: Severity,
    pub params: BTreeMap<&'static str, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub access_key: Option<String>,
    pub model: Option<String>,
    pub series: Option<String>,
    pub number: Option<String>,
    pub issued_at: Option<String>,
    pub environment: Option<String>,
    pub issuer_name: Option<String>,
    pub issuer_doc: Option<String>,
    pub recipient_name: Option<String>,
    pub recipient_doc: Option<String>,
    pub items: usize,
    pub total: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// True when no check failed (warnings allowed).
    pub valid: bool,
    pub errors: usize,
    pub warnings: usize,
    pub summary: Summary,
    pub checks: Vec<Check>,
}

#[derive(Default)]
struct Checks(Vec<Check>);

impl Checks {
    fn add(
        &mut self,
        group: &'static str,
        code: &'static str,
        severity: Severity,
        params: &[(&'static str, String)],
    ) {
        self.0.push(Check {
            group,
            code,
            severity,
            params: params.iter().cloned().collect(),
        });
    }
    fn ok(&mut self, group: &'static str, code: &'static str, params: &[(&'static str, String)]) {
        self.add(group, code, Severity::Ok, params);
    }
    fn warn(&mut self, group: &'static str, code: &'static str, params: &[(&'static str, String)]) {
        self.add(group, code, Severity::Warning, params);
    }
    fn err(&mut self, group: &'static str, code: &'static str, params: &[(&'static str, String)]) {
        self.add(group, code, Severity::Error, params);
    }
    fn errors_in(&self, group: &str) -> usize {
        self.0
            .iter()
            .filter(|c| c.group == group && c.severity == Severity::Error)
            .count()
    }
}

fn finish(summary: Summary, checks: Checks) -> Report {
    let errors = checks
        .0
        .iter()
        .filter(|c| c.severity == Severity::Error)
        .count();
    let warnings = checks
        .0
        .iter()
        .filter(|c| c.severity == Severity::Warning)
        .count();
    Report {
        valid: errors == 0,
        errors,
        warnings,
        summary,
        checks: checks.0,
    }
}

/// Money and quantities as exact decimals. Missing fields count as zero.
fn dec(node: &Node, path: &[&str]) -> Result<Decimal, String> {
    match node.text_at(path) {
        None => Ok(Decimal::ZERO),
        Some(t) => Decimal::from_str(t).map_err(|_| t.to_string()),
    }
}

fn money(d: Decimal) -> String {
    format!("{:.2}", d.round_dp(2))
}

/// One cent, the tolerance the tax authority applies to rounding.
fn cent() -> Decimal {
    Decimal::new(1, 2)
}

/// Validates an NF-e or NFC-e XML document (`<nfeProc>` or `<NFe>`).
pub fn validate(xml_text: &str) -> Report {
    let mut checks = Checks::default();
    let mut summary = Summary::default();

    let root = match xml::parse(xml_text) {
        Ok(root) => root,
        Err(e) => {
            let detail = match e {
                xml::XmlError::TooLarge => "too_large".to_string(),
                xml::XmlError::TooDeep => "too_deep".to_string(),
                xml::XmlError::DoctypeNotAllowed => "doctype".to_string(),
                xml::XmlError::Empty => "empty".to_string(),
                xml::XmlError::Malformed(m) => m,
            };
            checks.err("xml", "xml.unreadable", &[("detail", detail)]);
            return finish(summary, checks);
        }
    };

    let Some(inf) = (if root.name == "infNFe" {
        Some(&root)
    } else {
        root.find("infNFe")
    }) else {
        checks.err("xml", "xml.not_nfe", &[("root", root.name.clone())]);
        return finish(summary, checks);
    };
    checks.ok("xml", "xml.readable", &[]);

    let ide = inf.child("ide");
    let get = |path: &[&str]| inf.text_at(path).map(str::to_string);
    summary.model = get(&["ide", "mod"]);
    summary.series = get(&["ide", "serie"]);
    summary.number = get(&["ide", "nNF"]);
    summary.issued_at = get(&["ide", "dhEmi"]).or_else(|| get(&["ide", "dEmi"]));
    summary.environment = get(&["ide", "tpAmb"]);
    summary.issuer_name = get(&["emit", "xNome"]);
    summary.issuer_doc = get(&["emit", "CNPJ"]).or_else(|| get(&["emit", "CPF"]));
    summary.recipient_name = get(&["dest", "xNome"]);
    summary.recipient_doc = get(&["dest", "CNPJ"])
        .or_else(|| get(&["dest", "CPF"]))
        .or_else(|| get(&["dest", "idEstrangeiro"]));

    if ide.is_none() {
        checks.err("xml", "xml.missing_field", &[("field", "ide".into())]);
    }
    if summary.environment.as_deref() == Some("2") {
        checks.warn("xml", "xml.homologation", &[]);
    }

    check_key(inf, &root, &mut checks, &mut summary);
    check_parties(inf, &mut checks, summary.model.as_deref());
    check_values(inf, &mut checks, &mut summary);

    finish(summary, checks)
}

fn check_key(inf: &Node, root: &Node, checks: &mut Checks, summary: &mut Summary) {
    let id = inf.attr("Id").unwrap_or("");
    let Some(raw) = id.strip_prefix("NFe") else {
        checks.err("key", "key.missing", &[("id", id.to_string())]);
        return;
    };
    summary.access_key = Some(raw.to_string());
    let k = match key::parse(raw) {
        Ok(k) => k,
        Err(key::KeyError::Format) => {
            checks.err("key", "key.format", &[("key", raw.to_string())]);
            return;
        }
        Err(key::KeyError::CheckDigit { expected, found }) => {
            checks.err(
                "key",
                "key.check_digit",
                &[
                    ("expected", expected.to_string()),
                    ("found", found.to_string()),
                ],
            );
            return;
        }
    };
    checks.ok("key", "key.check_digit_ok", &[]);

    // Each part of the key must repeat what the XML says.
    let pad = |s: &str, n: usize| format!("{:0>n$}", s, n = n);
    let issued = inf
        .text_at(&["ide", "dhEmi"])
        .or_else(|| inf.text_at(&["ide", "dEmi"]))
        .unwrap_or("");
    let yymm = if issued.len() >= 7 {
        format!("{}{}", &issued[2..4], &issued[5..7])
    } else {
        String::new()
    };
    let issuer = inf
        .text_at(&["emit", "CNPJ"])
        .map(doc::clean)
        .or_else(|| {
            inf.text_at(&["emit", "CPF"])
                .map(|c| pad(&doc::clean(c), 14))
        })
        .unwrap_or_default();
    let expected: [(&str, &str, String); 9] = [
        (
            "cUF",
            &k.c_uf,
            inf.text_at(&["ide", "cUF"])
                .map(|v| pad(v, 2))
                .unwrap_or_default(),
        ),
        ("dhEmi", &k.yymm, yymm),
        ("emit/CNPJ", &k.cnpj, issuer),
        (
            "mod",
            &k.model,
            inf.text_at(&["ide", "mod"])
                .map(|v| pad(v, 2))
                .unwrap_or_default(),
        ),
        (
            "serie",
            &k.series,
            inf.text_at(&["ide", "serie"])
                .map(|v| pad(v, 3))
                .unwrap_or_default(),
        ),
        (
            "nNF",
            &k.number,
            inf.text_at(&["ide", "nNF"])
                .map(|v| pad(v, 9))
                .unwrap_or_default(),
        ),
        (
            "tpEmis",
            &k.emission_type,
            inf.text_at(&["ide", "tpEmis"])
                .unwrap_or_default()
                .to_string(),
        ),
        (
            "cNF",
            &k.code,
            inf.text_at(&["ide", "cNF"])
                .map(|v| pad(v, 8))
                .unwrap_or_default(),
        ),
        (
            "cDV",
            &k.check_digit,
            inf.text_at(&["ide", "cDV"]).unwrap_or_default().to_string(),
        ),
    ];
    let mut mismatches = 0;
    for (field, in_key, in_xml) in expected {
        if in_key != in_xml {
            mismatches += 1;
            checks.err(
                "key",
                "key.field_mismatch",
                &[
                    ("field", field.into()),
                    ("inKey", in_key.into()),
                    ("inXml", in_xml),
                ],
            );
        }
    }
    if mismatches == 0 {
        checks.ok("key", "key.fields_match", &[]);
    }
    if !matches!(k.model.as_str(), "55" | "65") {
        checks.err("key", "key.model", &[("model", k.model.clone())]);
    }

    if let Some(prot) = root.find("protNFe") {
        match prot.text_at(&["infProt", "chNFe"]) {
            Some(ch) if ch == raw => {
                let status = prot
                    .text_at(&["infProt", "cStat"])
                    .unwrap_or("")
                    .to_string();
                let protocol = prot
                    .text_at(&["infProt", "nProt"])
                    .unwrap_or("")
                    .to_string();
                checks.ok(
                    "key",
                    "key.protocol_ok",
                    &[("status", status), ("protocol", protocol)],
                );
            }
            Some(ch) => checks.err(
                "key",
                "key.protocol_mismatch",
                &[("protocolKey", ch.to_string())],
            ),
            None => checks.warn("key", "key.protocol_without_key", &[]),
        }
    } else {
        checks.warn("key", "key.no_protocol", &[]);
    }
}

fn check_parties(inf: &Node, checks: &mut Checks, model: Option<&str>) {
    match (
        inf.text_at(&["emit", "CNPJ"]),
        inf.text_at(&["emit", "CPF"]),
    ) {
        (Some(c), _) if doc::is_valid_cnpj(c) => {
            checks.ok("issuer", "issuer.cnpj_ok", &[("doc", c.into())])
        }
        (Some(c), _) => checks.err("issuer", "issuer.cnpj_invalid", &[("doc", c.into())]),
        (None, Some(c)) if doc::is_valid_cpf(c) => {
            checks.ok("issuer", "issuer.cpf_ok", &[("doc", c.into())])
        }
        (None, Some(c)) => checks.err("issuer", "issuer.cpf_invalid", &[("doc", c.into())]),
        (None, None) => checks.err("issuer", "issuer.missing", &[]),
    }

    let Some(dest) = inf.child("dest") else {
        if model == Some("55") {
            checks.err("recipient", "recipient.missing", &[]);
        } else {
            checks.ok("recipient", "recipient.not_identified", &[]);
        }
        return;
    };
    match (
        dest.text_at(&["CNPJ"]),
        dest.text_at(&["CPF"]),
        dest.text_at(&["idEstrangeiro"]),
    ) {
        (Some(c), _, _) if doc::is_valid_cnpj(c) => {
            checks.ok("recipient", "recipient.cnpj_ok", &[("doc", c.into())])
        }
        (Some(c), _, _) => checks.err("recipient", "recipient.cnpj_invalid", &[("doc", c.into())]),
        (_, Some(c), _) if doc::is_valid_cpf(c) => {
            checks.ok("recipient", "recipient.cpf_ok", &[("doc", c.into())])
        }
        (_, Some(c), _) => checks.err("recipient", "recipient.cpf_invalid", &[("doc", c.into())]),
        (_, _, Some(id)) => checks.ok("recipient", "recipient.foreign", &[("doc", id.into())]),
        _ => checks.ok("recipient", "recipient.not_identified", &[]),
    }
}

/// Totals that must equal the sum of the same field on the items (only items with indTot = 1
/// count toward vProd, as the layout says).
const ITEM_SUMS: [(&str, &[&str]); 5] = [
    ("vDesc", &["prod", "vDesc"]),
    ("vFrete", &["prod", "vFrete"]),
    ("vSeg", &["prod", "vSeg"]),
    ("vOutro", &["prod", "vOutro"]),
    ("vICMS", &[]), // summed from whichever ICMS group the item uses
];

fn check_values(inf: &Node, checks: &mut Checks, summary: &mut Summary) {
    let items: Vec<&Node> = inf.children_named("det").collect();
    summary.items = items.len();
    if items.is_empty() {
        checks.err("items", "items.none", &[]);
        return;
    }

    let mut bad_number = |field: String, value: String, checks: &mut Checks| {
        checks.err(
            "items",
            "items.not_a_number",
            &[("field", field), ("value", value)],
        );
    };

    let mut sum_vprod = Decimal::ZERO;
    let mut sums: BTreeMap<&str, Decimal> = BTreeMap::new();
    for (index, det) in items.iter().enumerate() {
        let n = det
            .attr("nItem")
            .map(str::to_string)
            .unwrap_or_else(|| (index + 1).to_string());
        let read =
            |path: &[&str],
             checks: &mut Checks,
             bad: &mut dyn FnMut(String, String, &mut Checks)| match dec(det, path) {
                Ok(v) => v,
                Err(raw) => {
                    bad(format!("det[{n}]/{}", path.join("/")), raw, checks);
                    Decimal::ZERO
                }
            };
        let q = read(&["prod", "qCom"], checks, &mut bad_number);
        let unit = read(&["prod", "vUnCom"], checks, &mut bad_number);
        let vprod = read(&["prod", "vProd"], checks, &mut bad_number);
        let product = q * unit;
        if (product - vprod).abs() > cent() {
            checks.err(
                "items",
                "items.line_total",
                &[
                    ("item", n.clone()),
                    ("quantity", q.normalize().to_string()),
                    ("unit", unit.normalize().to_string()),
                    ("expected", money(product)),
                    ("found", money(vprod)),
                ],
            );
        }
        if det.text_at(&["prod", "indTot"]).unwrap_or("1") == "1" {
            sum_vprod += vprod;
        }
        for (field, path) in ITEM_SUMS {
            let v = if field == "vICMS" {
                det.at(&["imposto", "ICMS"])
                    .and_then(|icms| icms.children.first())
                    .map(|group| dec(group, &["vICMS"]).unwrap_or(Decimal::ZERO))
                    .unwrap_or(Decimal::ZERO)
            } else {
                read(path, checks, &mut bad_number)
            };
            *sums.entry(field).or_default() += v;
        }
    }
    if checks.errors_in("items") == 0 {
        checks.ok(
            "items",
            "items.lines_ok",
            &[("count", items.len().to_string())],
        );
    }

    let Some(tot) = inf.at(&["total", "ICMSTot"]) else {
        checks.err("totals", "totals.missing", &[]);
        return;
    };
    let t = |field: &str| dec(tot, &[field]).unwrap_or(Decimal::ZERO);
    summary.total = tot.text_at(&["vNF"]).map(str::to_string);

    let compare = |field: &'static str, sum: Decimal, checks: &mut Checks| {
        let declared = t(field);
        if (sum - declared).abs() > cent() {
            checks.err(
                "totals",
                "totals.sum_mismatch",
                &[
                    ("field", field.into()),
                    ("sum", money(sum)),
                    ("declared", money(declared)),
                ],
            );
        }
    };
    compare("vProd", sum_vprod, checks);
    for (field, _) in ITEM_SUMS {
        compare(field, sums[field], checks);
    }

    // vNF = vProd - vDesc - vICMSDeson + vST + vFCPST + vFrete + vSeg + vOutro + vII + vIPI + vIPIDevol
    let expected_vnf = t("vProd") - t("vDesc") - t("vICMSDeson")
        + t("vST")
        + t("vFCPST")
        + t("vFrete")
        + t("vSeg")
        + t("vOutro")
        + t("vII")
        + t("vIPI")
        + t("vIPIDevol");
    let vnf = t("vNF");
    if (expected_vnf - vnf).abs() > cent() {
        checks.err(
            "totals",
            "totals.invoice_total",
            &[("expected", money(expected_vnf)), ("declared", money(vnf))],
        );
    }
    if checks.errors_in("totals") == 0 {
        checks.ok("totals", "totals.ok", &[("total", money(vnf))]);
    }

    // Payments: what was paid minus change should equal the invoice total.
    if let Some(pag) = inf.child("pag") {
        let paid: Decimal = pag
            .children_named("detPag")
            .map(|d| dec(d, &["vPag"]).unwrap_or(Decimal::ZERO))
            .sum();
        let change = dec(pag, &["vTroco"]).unwrap_or(Decimal::ZERO);
        let no_payment = pag
            .children_named("detPag")
            .all(|d| d.text_at(&["tPag"]) == Some("90"));
        if no_payment {
            checks.ok("payment", "payment.none", &[]);
        } else if (paid - change - vnf).abs() > cent() {
            checks.warn(
                "payment",
                "payment.mismatch",
                &[
                    ("paid", money(paid)),
                    ("change", money(change)),
                    ("total", money(vnf)),
                ],
            );
        } else {
            checks.ok("payment", "payment.ok", &[("paid", money(paid))]);
        }
    }
}
