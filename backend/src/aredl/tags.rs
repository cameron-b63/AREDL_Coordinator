use std::collections::HashMap;

use super::types::{Tag, UpstreamLevel};

pub fn tag_name_map(tags: Vec<Tag>) -> HashMap<String, String> {
    tags.into_iter()
        .filter(|tag| !tag.id.is_empty() && !tag.name.is_empty())
        .map(|tag| (tag.id, tag.name))
        .collect()
}

fn looks_like_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }

    bytes.iter().enumerate().all(|(index, byte)| match index {
        8 | 13 | 18 | 23 => *byte == b'-',
        _ => byte.is_ascii_hexdigit(),
    })
}

/// AREDL now returns tag UUIDs on levels. Map those IDs to display names.
/// Unknown UUIDs are dropped so the board never shows raw IDs. Legacy name
/// strings pass through unchanged.
pub fn resolve_level_tags(levels: &mut [UpstreamLevel], catalog: &HashMap<String, String>) {
    for level in levels {
        level.tags = level
            .tags
            .drain(..)
            .filter_map(|tag| {
                let value = tag?;
                if let Some(name) = catalog.get(&value) {
                    return Some(Some(name.clone()));
                }
                if looks_like_uuid(&value) {
                    None
                } else {
                    Some(Some(value))
                }
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level_with_tags(tags: Vec<Option<String>>) -> UpstreamLevel {
        UpstreamLevel {
            id: "lvl-1".into(),
            name: "Test".into(),
            position: 1,
            points: 100,
            level_id: 1,
            two_player: false,
            tags,
            nlw_tier: None,
        }
    }

    #[test]
    fn maps_tag_ids_to_names_and_keeps_legacy_labels() {
        let catalog = HashMap::from([(
            "cb2c6069-1491-4560-acae-4af73a133683".into(),
            "2.2".into(),
        )]);
        let mut levels = vec![level_with_tags(vec![
            Some("cb2c6069-1491-4560-acae-4af73a133683".into()),
            Some("Memory".into()),
            Some("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee".into()),
            None,
        ])];

        resolve_level_tags(&mut levels, &catalog);

        assert_eq!(
            levels[0].tags,
            vec![Some("2.2".into()), Some("Memory".into())]
        );
    }

    #[test]
    fn drops_uuid_tags_when_catalog_is_empty() {
        let mut levels = vec![level_with_tags(vec![
            Some("cb2c6069-1491-4560-acae-4af73a133683".into()),
            Some("Wave".into()),
        ])];

        resolve_level_tags(&mut levels, &HashMap::new());

        assert_eq!(levels[0].tags, vec![Some("Wave".into())]);
    }
}
