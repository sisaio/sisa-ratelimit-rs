use std::{
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

/// The shortest time between two warnings.
const QUIET: Duration = Duration::from_secs(60);

/// When this process last warned. A store that is down fails every check, so a warning for each
/// would flood the log.
static LAST_WARNING: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether to warn about a store's failure now: at most once a minute.
pub(crate) fn is_due() -> bool {
    let mut last = LAST_WARNING.lock().unwrap_or_else(PoisonError::into_inner);
    is_due_at(&mut last, Instant::now())
}

fn is_due_at(last: &mut Option<Instant>, now: Instant) -> bool {
    let due = last.is_none_or(|last| now.saturating_duration_since(last) >= QUIET);

    if due {
        *last = Some(now);
    }

    due
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_warn_once_a_minute() {
        let mut last = None;
        let start = Instant::now();

        assert!(is_due_at(&mut last, start));
        assert!(!is_due_at(&mut last, start));
        assert!(!is_due_at(&mut last, start + QUIET / 2));
        assert!(is_due_at(&mut last, start + QUIET));
        assert!(!is_due_at(&mut last, start + QUIET));
    }
}
