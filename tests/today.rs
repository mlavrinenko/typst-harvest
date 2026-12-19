#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use typst_harvest::{HarvestError, HarvestWorld, harvest};
use typst_world::root_file_id;

const PLAIN: &str = "#metadata(\"no date needed\")";
const DATED: &str = "#metadata(datetime.today(offset: duration(minutes: -30)).display())";

fn world_at_epoch(path: &str, source: &str) -> Result<HarvestWorld, HarvestError> {
    let main = root_file_id(path)?;
    Ok(
        HarvestWorld::with_main_source(main, PathBuf::from("/virtual"), source)
            .with_fixed_timestamp(0)?,
    )
}

#[test]
fn harvest_reports_date_reads_even_on_repeat_evaluations() {
    let world = world_at_epoch("dated.typ", DATED).unwrap();
    let cold = harvest(&world).unwrap();
    assert!(cold.today_was_read);
    assert_eq!(
        cold.markers.first().unwrap().value.as_str(),
        Some("1969-12-31")
    );

    let fresh = world_at_epoch("dated.typ", DATED).unwrap();
    assert!(!fresh.today_was_read());
    let warm = harvest(&fresh).unwrap();
    assert!(warm.today_was_read);
    assert_eq!(warm.markers, cold.markers);
}

#[test]
fn harvest_without_date_reads_leaves_flag_clear() {
    let world = world_at_epoch("plain.typ", PLAIN).unwrap();
    assert!(!harvest(&world).unwrap().today_was_read);
}

#[cfg(feature = "batch")]
#[test]
fn batch_reports_date_reads_per_item_in_input_order() {
    let items = [
        ("batch-first.typ", PLAIN),
        ("batch-dated.typ", DATED),
        ("batch-last.typ", PLAIN),
    ];
    let results =
        typst_harvest::batch_harvest(&items, |(path, source)| world_at_epoch(path, source));
    let reads: Vec<bool> = results
        .into_iter()
        .map(|result| result.unwrap().today_was_read)
        .collect();
    assert_eq!(reads, [false, true, false]);
}
