// SPDX-License-Identifier: GPL-3.0-only
//! The date under the clock.

use chrono::NaiveDate;

use super::date_of;

#[test]
fn the_date_is_weekday_day_and_month_in_capitals() {
    let date = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
    assert_eq!(date_of(date), "THU 17 DEC");
    let date = NaiveDate::from_ymd_opt(2027, 1, 4).unwrap();
    assert_eq!(date_of(date), "MON 4 JAN");
}
