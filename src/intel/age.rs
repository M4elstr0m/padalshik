use std::time::{SystemTime, UNIX_EPOCH};

/// Days between an ISO 8601 date (its first 10 characters, `YYYY-MM-DD`) and today,
/// using proleptic Gregorian civil-calendar arithmetic (Hinnant's `days_from_civil`).
/// `None` for a date that cannot be parsed, or that lies in the future.
pub fn days_since(date: &str) -> Option<u32> {
    let (year, month, day) = split(date)?;
    let then = days_from_civil(year, month, day);
    let now = today();
    u32::try_from(now - then).ok()
}

fn split(date: &str) -> Option<(i64, u32, u32)> {
    let date = date.get(..10)?;
    let mut fields = date.splitn(3, '-');
    let year = fields.next()?.parse().ok()?;
    let month = fields.next()?.parse().ok()?;
    let day = fields.next()?.parse().ok()?;
    Some((year, month, day))
}

fn today() -> i64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    (since_epoch / 86400) as i64
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = (if year >= 0 { year } else { year - 399 }) / 400;
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day = i64::from(day);
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_days_against_the_unix_epoch() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
    }

    #[test]
    fn reads_the_date_portion_of_a_timestamp() {
        assert_eq!(split("2021-12-10T10:15:09.143Z"), Some((2021, 12, 10)));
        assert_eq!(split("not a date"), None);
    }
}
