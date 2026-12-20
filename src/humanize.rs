use std::time::{Duration, SystemTime};

pub fn humanize_system_time(time: SystemTime) -> String {
    let now = SystemTime::now();
    match now.duration_since(time) {
        Ok(elapsed) => humanize_duration(elapsed, false),
        Err(err) => humanize_duration(err.duration(), true),
    }
}

pub fn humanize_duration(elapsed: Duration, is_future: bool) -> String {
    let secs = elapsed.as_secs();
    if secs < 5 {
        return "just now".to_string();
    }

    let (value, unit) = if secs < 60 {
        (secs, "second")
    } else if secs < 3_600 {
        (secs / 60, "minute")
    } else if secs < 86_400 {
        (secs / 3_600, "hour")
    } else if secs < 86_400 * 30 {
        (secs / 86_400, "day")
    } else if secs < 86_400 * 365 {
        (secs / (86_400 * 30), "month")
    } else {
        (secs / (86_400 * 365), "year")
    };

    let plural = if value == 1 { "" } else { "s" };
    if is_future {
        format!("in {value} {unit}{plural}")
    } else {
        format!("{value} {unit}{plural} ago")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_past_and_future_durations() {
        assert_eq!(humanize_duration(Duration::from_secs(0), false), "just now");
        assert_eq!(humanize_duration(Duration::from_secs(4), true), "just now");
        assert_eq!(
            humanize_duration(Duration::from_secs(12), false),
            "12 seconds ago"
        );
        assert_eq!(
            humanize_duration(Duration::from_secs(60), false),
            "1 minute ago"
        );
        assert_eq!(
            humanize_duration(Duration::from_secs(300), false),
            "5 minutes ago"
        );
        assert_eq!(
            humanize_duration(Duration::from_secs(3_600), false),
            "1 hour ago"
        );
        assert_eq!(
            humanize_duration(Duration::from_secs(86_400 * 2), false),
            "2 days ago"
        );
        assert_eq!(
            humanize_duration(Duration::from_secs(86_400 * 65), false),
            "2 months ago"
        );
        assert_eq!(
            humanize_duration(Duration::from_secs(86_400 * 400), false),
            "1 year ago"
        );
        assert_eq!(
            humanize_duration(Duration::from_secs(120), true),
            "in 2 minutes"
        );
    }
}
