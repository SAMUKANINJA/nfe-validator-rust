//! A small, safe XML tree builder for NF-e files.
//!
//! It keeps only local element names (namespace prefixes dropped), attributes and text.
//! DTDs are refused, so entity expansion attacks (XXE, "billion laughs") can't happen,
//! and size and depth are capped.

use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};

pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_DEPTH: usize = 64;
const MAX_NODES: usize = 200_000;

#[derive(Debug, Default)]
pub struct Node {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub text: String,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlError {
    TooLarge,
    TooDeep,
    DoctypeNotAllowed,
    Malformed(String),
    Empty,
}

fn local(name: &str) -> String {
    match name.rsplit_once(':') {
        Some((_, l)) => l.to_string(),
        None => name.to_string(),
    }
}

/// Resolves `&name;` and `&#N;` references. Only the five XML built-in entities
/// exist here, because DTDs (where custom entities would be declared) are refused.
fn resolve_ref(r: &quick_xml::events::BytesRef) -> Result<char, XmlError> {
    if r.is_char_ref() {
        return r
            .resolve_char_ref()
            .map_err(|e| XmlError::Malformed(e.to_string()))?
            .ok_or_else(|| XmlError::Malformed("invalid character reference".into()));
    }
    match r.xml10_content().as_ref() {
        "lt" => Ok('<'),
        "gt" => Ok('>'),
        "amp" => Ok('&'),
        "apos" => Ok('\''),
        "quot" => Ok('"'),
        other => Err(XmlError::Malformed(format!("unknown entity &{other};"))),
    }
}

pub fn parse(xml: &str) -> Result<Node, XmlError> {
    if xml.len() > MAX_BYTES {
        return Err(XmlError::TooLarge);
    }
    let mut reader = Reader::from_str(xml.trim_start_matches('\u{feff}'));
    // Text is trimmed per element when it closes: trimming each text event would
    // drop the spaces around entity references such as `A &amp; B`.

    let mut stack: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;
    let mut nodes = 0usize;

    let open = |e: &quick_xml::events::BytesStart| -> Result<Node, XmlError> {
        let mut attrs = Vec::new();
        for a in e.attributes() {
            let a = a.map_err(|err| XmlError::Malformed(err.to_string()))?;
            let value = a
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|err| XmlError::Malformed(err.to_string()))?
                .into_owned();
            attrs.push((local(a.key.as_ref()), value));
        }
        Ok(Node {
            name: local(e.name().as_ref()),
            attrs,
            ..Node::default()
        })
    };

    loop {
        match reader.read_event() {
            Err(e) => {
                return Err(XmlError::Malformed(format!(
                    "position {}: {e}",
                    reader.error_position()
                )))
            }
            Ok(Event::Eof) => break,
            Ok(Event::DocType(_)) => return Err(XmlError::DoctypeNotAllowed),
            Ok(Event::Start(e)) => {
                nodes += 1;
                if stack.len() >= MAX_DEPTH || nodes > MAX_NODES {
                    return Err(XmlError::TooDeep);
                }
                stack.push(open(&e)?);
            }
            Ok(Event::Empty(e)) => {
                nodes += 1;
                let node = open(&e)?;
                match stack.last_mut() {
                    Some(parent) => parent.children.push(node),
                    None if root.is_none() => root = Some(node),
                    None => return Err(XmlError::Malformed("more than one root element".into())),
                }
            }
            Ok(Event::End(_)) => {
                let mut node = stack
                    .pop()
                    .ok_or_else(|| XmlError::Malformed("unexpected closing tag".into()))?;
                let trimmed = node.text.trim();
                if trimmed.len() != node.text.len() {
                    node.text = trimmed.to_string();
                }
                match stack.last_mut() {
                    Some(parent) => parent.children.push(node),
                    None if root.is_none() => root = Some(node),
                    None => return Err(XmlError::Malformed("more than one root element".into())),
                }
            }
            Ok(Event::Text(t)) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&t.xml10_content());
                }
            }
            Ok(Event::GeneralRef(r)) => {
                let c = resolve_ref(&r)?;
                if let Some(top) = stack.last_mut() {
                    top.text.push(c);
                }
            }
            Ok(Event::CData(t)) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&t.xml10_content());
                }
            }
            Ok(_) => {} // declaration, comments, processing instructions
        }
    }
    if !stack.is_empty() {
        return Err(XmlError::Malformed("unclosed element".into()));
    }
    root.ok_or(XmlError::Empty)
}

impl Node {
    /// First child with this name.
    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }

    /// All children with this name.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// Follows a path of child names, e.g. `["total", "ICMSTot", "vNF"]`.
    pub fn at(&self, path: &[&str]) -> Option<&Node> {
        path.iter().try_fold(self, |node, name| node.child(name))
    }

    /// Text at a path, trimmed; `None` when missing or empty.
    pub fn text_at(&self, path: &[&str]) -> Option<&str> {
        self.at(path)
            .map(|n| n.text.trim())
            .filter(|t| !t.is_empty())
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// Depth-first search for the first descendant with this name.
    pub fn find(&self, name: &str) -> Option<&Node> {
        for c in &self.children {
            if c.name == name {
                return Some(c);
            }
            if let Some(found) = c.find(name) {
                return Some(found);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_entities_and_keeps_inner_spaces() {
        let root = parse(r#"<a><xNome> Comercio &amp; Cia &#76;tda </xNome><b c="x &lt; y"/></a>"#)
            .unwrap();
        assert_eq!(root.text_at(&["xNome"]), Some("Comercio & Cia Ltda"));
        assert_eq!(root.child("b").unwrap().attr("c"), Some("x < y"));
    }

    #[test]
    fn refuses_unknown_entities() {
        assert!(matches!(parse("<a>&foo;</a>"), Err(XmlError::Malformed(_))));
    }

    #[test]
    fn builds_tree_without_namespaces() {
        let root = parse(r#"<?xml version="1.0"?><nfeProc xmlns="http://www.portalfiscal.inf.br/nfe"><NFe><infNFe Id="NFe1"><ide><nNF>12</nNF></ide></infNFe></NFe></nfeProc>"#).unwrap();
        assert_eq!(root.name, "nfeProc");
        let inf = root.find("infNFe").unwrap();
        assert_eq!(inf.attr("Id"), Some("NFe1"));
        assert_eq!(inf.text_at(&["ide", "nNF"]), Some("12"));
    }

    #[test]
    fn refuses_doctype_and_entities() {
        let xxe = r#"<?xml version="1.0"?><!DOCTYPE x [<!ENTITY e SYSTEM "file:///etc/passwd">]><x>&e;</x>"#;
        assert_eq!(parse(xxe).unwrap_err(), XmlError::DoctypeNotAllowed);
    }

    #[test]
    fn reports_malformed_xml() {
        assert!(matches!(parse("<a><b></a>"), Err(XmlError::Malformed(_))));
        assert!(matches!(parse("<a>"), Err(XmlError::Malformed(_))));
        assert_eq!(parse("   ").unwrap_err(), XmlError::Empty);
    }

    #[test]
    fn caps_depth() {
        let deep = "<a>".repeat(100) + &"</a>".repeat(100);
        assert_eq!(parse(&deep).unwrap_err(), XmlError::TooDeep);
    }
}
