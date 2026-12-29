pub fn valid_session(id: &str) -> bool {
    if id.len() < 16 || id.len() > 64 {
        return false;
    }
    id.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-')
}

pub fn valid_nickname(nickname: &str, max_runes: usize) -> bool {
    let n = nickname.chars().count();
    if n < 2 || n > max_runes {
        return false;
    }
    nickname.chars().all(|c| {
        c.is_alphanumeric() || c == ' ' || c == '.' || c == '_' || c == '-'
    })
}