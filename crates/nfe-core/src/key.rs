//! The 44-character access key (chave de acesso) of an NF-e/NFC-e.

use crate::doc::mod11;
use serde::Serialize;

/// The fields packed into an access key, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccessKey {
    /// IBGE code of the issuer's state (2 digits).
    pub c_uf: String,
    /// Year and month of issue, YYMM.
    pub yymm: String,
    /// Issuer CNPJ (or CPF padded with zeros), 14 characters.
    pub cnpj: String,
    /// Model: 55 (NF-e) or 65 (NFC-e).
    pub model: String,
    pub series: String,
    pub number: String,
    /// Emission type (1 = normal; others are contingency modes).
    pub emission_type: String,
    /// Random code chosen by the issuer.
    pub code: String,
    pub check_digit: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyError {
    /// Not 44 characters of digits (or letters inside the CNPJ part).
    Format,
    /// The last digit does not match the modulo-11 calculation.
    CheckDigit { expected: u32, found: u32 },
}

/// Parses and checks an access key. Accepts spaces between groups.
/// Letters are allowed only in the CNPJ positions, for the alphanumeric CNPJ.
pub fn parse(raw: &str) -> Result<AccessKey, KeyError> {
    let key: String = raw
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let b = key.as_bytes();
    if b.len() != 44 {
        return Err(KeyError::Format);
    }
    for (i, c) in b.iter().enumerate() {
        let cnpj_part = (6..18).contains(&i); // the first 12 characters of the CNPJ
        let ok = c.is_ascii_digit() || (cnpj_part && c.is_ascii_uppercase());
        if !ok {
            return Err(KeyError::Format);
        }
    }
    let expected = mod11(&b[..43]).ok_or(KeyError::Format)?;
    let found = u32::from(b[43] - b'0');
    if expected != found {
        return Err(KeyError::CheckDigit { expected, found });
    }
    let part = |a: usize, z: usize| key[a..z].to_string();
    Ok(AccessKey {
        c_uf: part(0, 2),
        yymm: part(2, 6),
        cnpj: part(6, 20),
        model: part(20, 22),
        series: part(22, 25),
        number: part(25, 34),
        emission_type: part(34, 35),
        code: part(35, 43),
        check_digit: part(43, 44),
    })
}

/// Builds a key from its 43 first characters by appending the check digit.
pub fn with_check_digit(first43: &str) -> Option<String> {
    if first43.len() != 43 {
        return None;
    }
    let dv = mod11(first43.as_bytes())?;
    Some(format!("{first43}{dv}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "35240611222333000181550010000012341123456782";

    #[test]
    fn parses_fields() {
        let k = parse(KEY).unwrap();
        assert_eq!(k.c_uf, "35");
        assert_eq!(k.yymm, "2406");
        assert_eq!(k.cnpj, "11222333000181");
        assert_eq!(k.model, "55");
        assert_eq!(k.series, "001");
        assert_eq!(k.number, "000001234");
        assert_eq!(k.emission_type, "1");
        assert_eq!(k.code, "12345678");
        assert_eq!(k.check_digit, "2");
    }

    #[test]
    fn spaces_are_ignored() {
        let spaced = "3524 0611 2223 3300 0181 5500 1000 0012 3411 2345 6782";
        assert!(parse(spaced).is_ok());
    }

    #[test]
    fn rejects_bad_keys() {
        assert_eq!(parse("123"), Err(KeyError::Format));
        assert_eq!(parse(&KEY.replace('3', "X")), Err(KeyError::Format));
        let wrong = format!("{}7", &KEY[..43]);
        assert_eq!(
            parse(&wrong),
            Err(KeyError::CheckDigit {
                expected: 2,
                found: 7
            })
        );
    }

    #[test]
    fn alphanumeric_cnpj_inside_key() {
        let key = with_check_digit("352606ABC1DE2F00013355001000000001100000001").unwrap();
        let k = parse(&key).unwrap();
        assert_eq!(k.cnpj, "ABC1DE2F000133");
    }
}
