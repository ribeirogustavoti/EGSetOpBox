// SPDX-License-Identifier: GPL-3.0-only
//! A channel's row on the list.

use egsob_core::{Channel, TEST_GROUP, TestSource};

use super::row;

#[test]
fn a_row_has_the_number_the_name_and_a_star_for_a_favourite() {
    let mut channel = Channel {
        number: 2,
        name: "Jovem Pan News".to_owned(),
        group: "News".to_owned(),
        favourite: false,
        addon: Some("jovempan.news".to_owned()),
        source: TestSource::YouTube("@jovempannews".to_owned()),
    };
    assert_eq!(row(&channel), "2  Jovem Pan News");
    channel.favourite = true;
    assert_eq!(row(&channel), "2  Jovem Pan News  ★");
    channel.group = TEST_GROUP.to_owned();
    assert_eq!(row(&channel), "2  Jovem Pan News  ★");
}
