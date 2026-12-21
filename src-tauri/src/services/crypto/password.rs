use serde::Serialize;
use ts_rs::TS;

const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.<>?/";
const AMBIGUOUS: &[char] = &['O', '0', 'I', 'l', '1', '|', '`', '\'', '"'];

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename_all = "camelCase")]
pub struct PasswordResult {
    pub password: String,
    pub pool_size: usize,
    pub entropy_bits: f64,
}

pub fn generate_password(
    length: u8,
    lowercase: bool,
    uppercase: bool,
    digits: bool,
    symbols: bool,
    exclude_ambiguous: bool,
) -> Result<PasswordResult, String> {
    let length = length as usize;

    if !(4..=128).contains(&length) {
        return Err("Password length must be between 4 and 128.".to_string());
    }

    let mut sets = Vec::new();

    if lowercase {
        sets.push(charset(LOWERCASE, exclude_ambiguous));
    }

    if uppercase {
        sets.push(charset(UPPERCASE, exclude_ambiguous));
    }

    if digits {
        sets.push(charset(DIGITS, exclude_ambiguous));
    }

    if symbols {
        sets.push(charset(SYMBOLS, exclude_ambiguous));
    }

    if sets.is_empty() {
        return Err("Select at least one character set.".to_string());
    }

    let pool: Vec<char> = sets.iter().flatten().copied().collect();
    let mut password = Vec::with_capacity(length);

    for set in &sets {
        password.push(set[random_below(set.len())?]);
    }

    while password.len() < length {
        password.push(pool[random_below(pool.len())?]);
    }

    for index in (1..password.len()).rev() {
        let swap_with = random_below(index + 1)?;
        password.swap(index, swap_with);
    }

    let entropy_bits = (length as f64) * (pool.len() as f64).log2();

    Ok(PasswordResult {
        password: password.into_iter().collect(),
        pool_size: pool.len(),
        entropy_bits,
    })
}

fn charset(source: &str, exclude_ambiguous: bool) -> Vec<char> {
    source
        .chars()
        .filter(|character| !exclude_ambiguous || !AMBIGUOUS.contains(character))
        .collect()
}

fn random_below(bound: usize) -> Result<usize, String> {
    if bound == 0 {
        return Err("No characters are available for the selected options.".to_string());
    }

    let bound = bound as u64;
    let range = u32::MAX as u64 + 1;
    let zone = range - (range % bound);

    loop {
        let mut bytes = [0u8; 4];
        getrandom::fill(&mut bytes)
            .map_err(|error| format!("Could not access the system random source: {error}"))?;
        let value = u32::from_le_bytes(bytes) as u64;

        if value < zone {
            return Ok((value % bound) as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_all(length: u8, exclude_ambiguous: bool) -> PasswordResult {
        generate_password(length, true, true, true, true, exclude_ambiguous).unwrap()
    }

    #[test]
    fn generates_the_requested_length() {
        let result = generate_all(24, true);

        assert_eq!(result.password.chars().count(), 24);
    }

    #[test]
    fn includes_at_least_one_character_from_every_selected_set() {
        let result = generate_all(24, false);

        assert!(result.password.chars().any(|c| c.is_ascii_lowercase()));
        assert!(result.password.chars().any(|c| c.is_ascii_uppercase()));
        assert!(result.password.chars().any(|c| c.is_ascii_digit()));
        assert!(result.password.chars().any(|c| SYMBOLS.contains(c)));
    }

    #[test]
    fn excludes_ambiguous_characters_when_requested() {
        let result = generate_all(64, true);

        assert!(result
            .password
            .chars()
            .all(|character| !AMBIGUOUS.contains(&character)));
    }

    #[test]
    fn reports_pool_size_and_entropy() {
        let result = generate_all(20, false);
        let expected = 26 + 26 + 10 + SYMBOLS.chars().count();

        assert_eq!(result.pool_size, expected);
        assert!((result.entropy_bits - 20.0 * (expected as f64).log2()).abs() < 0.0001);
    }

    #[test]
    fn supports_a_single_character_set() {
        let result = generate_password(12, false, false, true, false, false).unwrap();

        assert!(result.password.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn rejects_missing_character_sets() {
        let error = generate_password(12, false, false, false, false, false).unwrap_err();

        assert!(error.contains("at least one character set"));
    }

    #[test]
    fn rejects_lengths_outside_the_supported_range() {
        let too_short = generate_password(3, true, false, false, false, false).unwrap_err();
        let too_long = generate_password(129, true, false, false, false, false).unwrap_err();

        assert!(too_short.contains("between 4 and 128"));
        assert!(too_long.contains("between 4 and 128"));
    }
}
