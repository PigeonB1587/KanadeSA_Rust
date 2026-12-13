//! Localized inventory search and category indexing.
use unicode_normalization::UnicodeNormalization;

fn normalize(text: &str, japanese: bool) -> String {
    text.nfkc()
        .map(|c| {
            if japanese && ('\u{30a1}'..='\u{30f6}').contains(&c) {
                char::from_u32(c as u32 - 0x60).unwrap()
            } else {
                c
            }
        })
        .collect::<String>()
        .to_lowercase()
}

fn matches_query(name: &str, id: &str, query: &str) -> bool {
    query
        .split_whitespace()
        .all(|word| name.to_lowercase().contains(word) || id.to_lowercase().contains(word))
}

pub(super) fn entry(
    wardrobe: &crate::wardrobe::Wardrobe,
    tab: usize,
    index: usize,
) -> (&str, &str) {
    if tab == 0 {
        let c = &wardrobe.characters[index];
        (&c.icon, &c.inventory_id)
    } else if tab < 6 {
        let c = &wardrobe.items[tab - 1][index];
        (&c.icon, &c.inventory_id)
    } else {
        let c = &wardrobe.equipment_catalog.categories[tab - 6].entries[index];
        (&c.icon, &c.id)
    }
}

pub(super) fn filter(
    wardrobe: &crate::wardrobe::Wardrobe,
    tab: usize,
    search: &str,
) -> (Vec<usize>, usize, usize) {
    let total = if tab == 0 {
        wardrobe.characters.len()
    } else if tab < 6 {
        wardrobe.items[tab - 1].len()
    } else {
        wardrobe.equipment_catalog.categories[tab - 6].entries.len()
    };
    let japanese = wardrobe.language == "japanese";
    let query = normalize(search, japanese);
    let filtered: Vec<usize> = (0..total)
        .filter(|&index| {
            let (_, id) = entry(wardrobe, tab, index);
            let name = if tab > 0 && tab < 6 && index == 0 {
                wardrobe.search_name("None")
            } else {
                wardrobe.search_name(id)
            };
            matches_query(&normalize(name, japanese), &normalize(id, japanese), &query)
        })
        .collect();
    let selected = if tab == 0 {
        wardrobe.current_character
    } else if tab < 6 {
        wardrobe.selected[tab - 1]
    } else {
        wardrobe
            .equipment_catalog
            .selected(&wardrobe.equipment, tab - 6)
    };
    (filtered, total, selected)
}

#[cfg(test)]
mod tests {
    use super::{matches_query, normalize};
    use std::collections::HashMap;
    #[test]
    fn japanese_search_matches_unity_kana_and_width_rules() {
        assert_eq!(normalize("ＦＯＸ ｷﾂﾈ", true), normalize("fox きつね", true));
        assert!(matches_query(
            &normalize("スーパーキツネ", true),
            "CharFox",
            &normalize("ｷﾂﾈ", true)
        ));
        assert!(matches_query("超级狐狸", "CharFox", "狐狸"));
    }
    #[test]
    fn search_matches_names_ids_and_multiple_words() {
        assert!(matches_query(
            "Super Yellow Fox",
            "CharFox_Yellow",
            "yellow fox"
        ));
        assert!(matches_query(
            "Super Yellow Fox",
            "CharFox_Yellow",
            "charfox"
        ));
        assert!(matches_query("None", "Neck_Null", "none"));
        assert!(matches_query("Super Fox", "CharFox", "  "));
        assert!(!matches_query("Super Fox", "CharFox", "blue"));
    }
    #[test]
    fn localized_search_uses_translation_and_keeps_id_lookup() {
        let languages: HashMap<String, HashMap<String, String>> =
            serde_json::from_str(crate::assets::LANGUAGES).unwrap();
        let chinese = &languages["Item.CharFox"]["schinese"];
        assert!(matches_query(chinese, "charfox", "狐狸"));
        assert!(!matches_query(chinese, "charfox", "super"));
        assert!(matches_query(chinese, "charfox", "charfox"));
    }
}
