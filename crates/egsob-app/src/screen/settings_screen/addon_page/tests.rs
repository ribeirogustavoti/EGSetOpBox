// SPDX-License-Identifier: GPL-3.0-only

use egsob_core::{Action, AddonFacts};

use super::{AddonPage, PageOutcome, PageRow, page_rows, version_value};

fn facts(updated: bool) -> AddonFacts {
    AddonFacts {
        id: "x.tv".to_owned(),
        name: "X".to_owned(),
        version: "1.1.0".to_owned(),
        updated,
        account: None,
        account_label: "User name".to_owned(),
    }
}

#[test]
fn an_add_on_with_an_account_shows_its_user_name_and_password() {
    let facts = AddonFacts {
        account: Some("auvio".to_owned()),
        account_label: "E-mail".to_owned(),
        ..facts(false)
    };
    let rows = page_rows(&facts);
    let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(labels, ["Enabled", "Version", "E-mail", "Password"]);
    assert_eq!(rows[2].1, PageRow::Secret("auvio.username".to_owned()));
    assert_eq!(rows[3].1, PageRow::Secret("auvio.password".to_owned()));
}

#[test]
fn a_page_shows_whether_it_is_enabled_and_its_version() {
    let rows: Vec<PageRow> = page_rows(&facts(true))
        .into_iter()
        .map(|(_, row)| row)
        .collect();
    assert_eq!(rows, [PageRow::Enabled, PageRow::Version]);
    assert_eq!(version_value(&facts(true)), "1.1.0 (updated)");
    assert_eq!(version_value(&facts(false)), "1.1.0 (image)");
}

#[test]
fn the_focus_moves_on_the_page_and_back_closes_it() {
    let mut page = AddonPage::new(2);
    assert_eq!(page.act(Action::Up, 2), PageOutcome::Stay);
    page.act(Action::Down, 2);
    page.act(Action::Down, 2);
    assert_eq!((page.index(), page.row()), (2, 1));
    assert_eq!(page.act(Action::Left, 2), PageOutcome::Row(1, Action::Left));
    page.hover(0, 2);
    page.hover(5, 2);
    assert_eq!(page.act(Action::Ok, 2), PageOutcome::Row(0, Action::Ok));
    assert_eq!(page.act(Action::Back, 2), PageOutcome::Close);
}
