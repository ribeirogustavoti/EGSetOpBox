// SPDX-License-Identifier: GPL-3.0-only
//! When the list's programmes are shown again.

use super::GuideView;

#[test]
fn the_rows_are_shown_again_once_a_minute() {
    let mut guide = GuideView::default();
    assert!(guide.rows_due(120));
    assert!(!guide.rows_due(150));
    assert!(!guide.rows_due(179));
    assert!(guide.rows_due(180));
    assert!(!guide.rows_due(181));
}
