//! Brazilian document numbers: CNPJ (numeric and the new alphanumeric format) and CPF.

/// Value of a character in the official check-digit calculation: its ASCII code minus 48.
/// Digits keep their value ('7' = 7) and letters follow ('A' = 17 … 'Z' = 42), as defined
/// for the alphanumeric CNPJ.
fn char_value(c: u8) -> Option<u32> {
    match c {
        b'0'..=b'9' | b'A'..=b'Z' => Some(u32::from(c) - 48),
        _ => None,
    }
}

/// Modulo-11 check digit with weights 2..=9 repeating from the right.
pub(crate) fn mod11(chars: &[u8]) -> Option<u32> {
    let mut sum = 0u32;
    for (i, &c) in chars.iter().rev().enumerate() {
        sum += char_value(c)? * (2 + (i as u32 % 8));
    }
    let rest = sum % 11;
    Some(if rest < 2 { 0 } else { 11 - rest })
}

/// Removes the usual punctuation (`.`, `/`, `-`, spaces) and upper-cases letters.
pub fn clean(raw: &str) -> String {
    raw.chars()
        .filter(|c| !matches!(c, '.' | '/' | '-' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Checks a CNPJ, numeric (`11222333000181`) or alphanumeric (`12ABC34501DE35`).
/// The first 12 characters may be digits or letters; the 2 check digits are always digits.
pub fn is_valid_cnpj(raw: &str) -> bool {
    let c = clean(raw);
    let b = c.as_bytes();
    if b.len() != 14 || !b[12..].iter().all(u8::is_ascii_digit) {
        return false;
    }
    if !b[..12]
        .iter()
        .all(|x| x.is_ascii_digit() || x.is_ascii_uppercase())
    {
        return false;
    }
    if b.iter().all(|&x| x == b[0]) {
        return false; // 00000000000000, 11111111111111 … pass the math but are not real
    }
    let (Some(d1), Some(d2)) = (mod11(&b[..12]), mod11(&b[..13])) else {
        return false;
    };
    u32::from(b[12] - b'0') == d1 && u32::from(b[13] - b'0') == d2
}

/// Checks a CPF (11 digits).
pub fn is_valid_cpf(raw: &str) -> bool {
    let c = clean(raw);
    let b = c.as_bytes();
    if b.len() != 11 || !b.iter().all(u8::is_ascii_digit) || b.iter().all(|&x| x == b[0]) {
        return false;
    }
    let digit = |len: usize| {
        let sum: u32 = b[..len]
            .iter()
            .enumerate()
            .map(|(i, &x)| u32::from(x - b'0') * (len as u32 + 1 - i as u32))
            .sum();
        let r = (sum * 10) % 11;
        if r == 10 {
            0
        } else {
            r
        }
    };
    u32::from(b[9] - b'0') == digit(9) && u32::from(b[10] - b'0') == digit(10)
}

/// Builds a valid CNPJ from its first 12 characters (used by tests and the sample generator).
pub fn cnpj_with_check_digits(base12: &str) -> Option<String> {
    let base = clean(base12);
    if base.len() != 12 {
        return None;
    }
    let d1 = mod11(base.as_bytes())?;
    let with1 = format!("{base}{d1}");
    let d2 = mod11(with1.as_bytes())?;
    Some(format!("{with1}{d2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_cnpj() {
        assert!(is_valid_cnpj("11.222.333/0001-81"));
        assert!(is_valid_cnpj("11222333000181"));
        assert!(!is_valid_cnpj("11222333000182"));
        assert!(!is_valid_cnpj("00000000000000"));
        assert!(!is_valid_cnpj("1122233300018"));
    }

    #[test]
    fn alphanumeric_cnpj() {
        // Example published by the Brazilian Federal Revenue for the new format.
        assert!(is_valid_cnpj("12.ABC.345/01DE-35"));
        assert!(is_valid_cnpj("12abc34501de35"));
        assert!(!is_valid_cnpj("12ABC34501DE36"));
        assert!(!is_valid_cnpj("12ABC34501DEA5")); // check digits must be numbers
        let built = cnpj_with_check_digits("AB1CD2EF0001").unwrap();
        assert!(is_valid_cnpj(&built));
    }

    #[test]
    fn cpf() {
        assert!(is_valid_cpf("529.982.247-25"));
        assert!(!is_valid_cpf("529.982.247-24"));
        assert!(!is_valid_cpf("111.111.111-11"));
        assert!(!is_valid_cpf("5299822472"));
    }
}
