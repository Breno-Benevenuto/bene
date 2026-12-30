use std::time::Duration;

#[derive(Clone, Copy, Debug, Default)]
pub struct Set {
    pub max_members: usize,
    pub max_parties_per_day: usize,
    pub max_ops_per_month: usize,
    pub rate_per_minute: usize,
    /// Polls (`GET` party) — bucket separado para não bloquear pause/resume.
    pub rate_per_minute_reads: usize,
    pub party_ttl: Duration,
    pub max_body_bytes: usize,
    pub max_nickname_runes: usize,
    pub max_query_runes: usize,
}

impl Set {
    pub fn default_limits() -> Self {
        Self {
            max_members: 8,
            max_parties_per_day: 10,
            max_ops_per_month: 200_000,
            rate_per_minute: 60,
            rate_per_minute_reads: 180,
            party_ttl: Duration::from_secs(24 * 3600),
            max_body_bytes: 4096,
            max_nickname_runes: 24,
            max_query_runes: 200,
        }
    }

    pub fn merge(partial: Set) -> Self {
        let mut out = Self::default_limits();
        if partial.max_members != 0 {
            out.max_members = partial.max_members;
        }
        if partial.max_parties_per_day != 0 {
            out.max_parties_per_day = partial.max_parties_per_day;
        }
        if partial.max_ops_per_month != 0 {
            out.max_ops_per_month = partial.max_ops_per_month;
        }
        if partial.rate_per_minute != 0 {
            out.rate_per_minute = partial.rate_per_minute;
        }
        if partial.rate_per_minute_reads != 0 {
            out.rate_per_minute_reads = partial.rate_per_minute_reads;
        }
        if partial.party_ttl != Duration::ZERO {
            out.party_ttl = partial.party_ttl;
        }
        if partial.max_body_bytes != 0 {
            out.max_body_bytes = partial.max_body_bytes;
        }
        if partial.max_nickname_runes != 0 {
            out.max_nickname_runes = partial.max_nickname_runes;
        }
        if partial.max_query_runes != 0 {
            out.max_query_runes = partial.max_query_runes;
        }
        out
    }
}