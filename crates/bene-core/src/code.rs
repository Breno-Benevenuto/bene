pub const ALPHABET: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const CODE_LENGTH: usize = 5;

use rand::Rng;

pub fn generate(len: usize) -> Result<String, &'static str> {
    if len == 0 {
        return Err("invalid length");
    }
    let mut rng = rand::thread_rng();
    let chars: Vec<char> = ALPHABET.chars().collect();
    let n = chars.len();
    let s: String = (0..len)
        .map(|_| chars[rng.gen_range(0..n)])
        .collect();
    Ok(s)
}

pub fn normalize(code: &str) -> String {
    code.trim().to_uppercase()
}

pub fn valid_code(code: &str) -> bool {
    if code.len() != CODE_LENGTH {
        return false;
    }
    code.chars().all(|c| ALPHABET.contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_uppercases() {
        assert_eq!(normalize(" x7k92 "), "X7K92");
    }

    #[test]
    fn rejects_ambiguous() {
        assert!(!valid_code("O0I11"));
        assert!(valid_code("X7K92"));
    }
}