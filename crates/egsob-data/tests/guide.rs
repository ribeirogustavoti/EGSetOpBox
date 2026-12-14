// SPDX-License-Identifier: GPL-3.0-only
//! The programme guide of the add-ons' channels (Chat Master D-311).

use egsob_data::{
    AddonEntry, Addons, ChannelEntry, ChannelGuide, Channels, DataError, Database, Guide,
    GuideProgramme,
};

fn programme(start: i64, stop: i64, title: &str) -> GuideProgramme {
    GuideProgramme {
        start,
        stop,
        title: title.to_owned(),
        description: Some(format!("About {title}")),
    }
}

/// A database with the channels `One` and `Two` of add-on `a.news`.
fn database() -> Result<Database, DataError> {
    let database = Database::open_in_memory()?;
    let addon = AddonEntry {
        id: "a.news",
        name: "News",
        version: "1.0.0",
    };
    Addons::new(&database).sync(&[addon])?;
    let channel = |name, number| ChannelEntry {
        addon: "a.news",
        name,
        number: Some(number),
        group: "News",
        source: "youtube:@example",
    };
    Channels::new(&database).sync(&[channel("One", 1), channel("Two", 2)])?;
    Ok(database)
}

#[test]
fn a_new_guide_replaces_the_programmes_of_its_channels() {
    let database = database().unwrap();
    let guide = Guide::new(&database);
    let old = [programme(0, 100, "Old")];
    let two = [programme(0, 100, "Two news")];
    let first = [
        ChannelGuide {
            addon: "a.news",
            name: "One",
            programmes: &old,
        },
        ChannelGuide {
            addon: "a.news",
            name: "Two",
            programmes: &two,
        },
    ];
    assert_eq!(guide.replace(&first).unwrap(), 2);
    let new = [programme(100, 200, "Second"), programme(0, 100, "First")];
    let unknown = [programme(0, 100, "Lost")];
    let second = [
        ChannelGuide {
            addon: "a.news",
            name: "One",
            programmes: &new,
        },
        ChannelGuide {
            addon: "a.news",
            name: "Gone",
            programmes: &unknown,
        },
    ];
    assert_eq!(guide.replace(&second).unwrap(), 2);
    let titles = |name| -> Vec<String> {
        let programmes = guide.between("a.news", name, 0, 1_000).unwrap();
        programmes
            .into_iter()
            .map(|programme| programme.title)
            .collect()
    };
    assert_eq!(titles("One"), ["First", "Second"]);
    assert_eq!(titles("Two"), ["Two news"]);
    assert_eq!(titles("Gone"), Vec::<String>::new());
}

#[test]
fn between_gives_the_programmes_that_overlap_the_range() {
    let database = database().unwrap();
    let guide = Guide::new(&database);
    let day = [
        programme(0, 100, "Early"),
        programme(100, 200, "Now"),
        programme(200, 300, "Later"),
    ];
    let one = [ChannelGuide {
        addon: "a.news",
        name: "One",
        programmes: &day,
    }];
    guide.replace(&one).unwrap();
    let now = guide.between("a.news", "One", 150, 151).unwrap();
    assert_eq!(now, [programme(100, 200, "Now")]);
    let titles: Vec<_> = (guide.between("a.news", "One", 100, 201).unwrap())
        .into_iter()
        .map(|programme| programme.title)
        .collect();
    assert_eq!(titles, ["Now", "Later"]);
}
