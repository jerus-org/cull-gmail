use log::LevelFilter;

pub(crate) fn get_test_logger() {
    let mut builder = env_logger::Builder::new();
    builder.filter(None, LevelFilter::Debug);
    builder.format_timestamp_secs().format_module_path(false);
    let _ = builder.try_init();
}

/// UTC calendar dates (`YYYY-MM-DD`) from two days ago to two days ahead, from
/// `std` alone, in that order. The local date is always within a day of the UTC
/// date, so a test can check a date-time crate against an independent clock.
pub(crate) fn utc_dates_around_now() -> [String; 5] {
    use std::time::{SystemTime, UNIX_EPOCH};

    fn civil(days_since_epoch: i64) -> String {
        // Days since 1970-01-01 to a civil date (proleptic Gregorian).
        let z = days_since_epoch + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i64::from(month <= 2);
        format!("{year:04}-{month:02}-{day:02}")
    }

    let today = (SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_secs()
        / 86_400) as i64;
    [-2, -1, 0, 1, 2].map(|offset| civil(today + offset))
}
