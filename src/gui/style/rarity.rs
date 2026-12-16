//! Preview animal and cosmetic rarity from the PlayFab catalog, keyed by inventory ID.
use macroquad::prelude::{Color, WHITE};
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};

const STANDARD: &str = "icons/ui/Non_Premium_Icons_All_round.png";
static ITEMS: OnceLock<HashMap<String, (Rarity, String)>> = OnceLock::new();
static COLORS: OnceLock<[Color; PREMIUM.len()]> = OnceLock::new();
pub(super) fn warm() {
    ITEMS.get_or_init(|| match crate::assets::read_config("catalog") {
        Ok(response) => index(response),
        Err(error) => {
            tracing::warn!("Cannot load Preview cosmetic rarity: {error}");
            HashMap::new()
        }
    });
    COLORS.get_or_init(|| PREMIUM.map(center_color));
}
const DARK_GRAY: Color = Color::new(44.0 / 255.0, 46.0 / 255.0, 58.0 / 255.0, 1.0);
const MYTHIC: Color = Color::from_rgba(245, 128, 61, 255);
const PREMIUM: [&str; 4] = [
    "icons/ui/Premium_Icons_Uncommon_round.png",
    "icons/ui/Premium_Icons_Rare_round.png",
    "icons/ui/Premium_Icons_Epic_round.png",
    "icons/ui/Premium_Icons_Legendary_round.png",
];

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Rarity {
    tier: Option<u8>,
    premium: bool,
}

pub(super) fn description(id: &str) -> &'static str {
    ITEMS
        .get()
        .and_then(|items| items.get(id))
        .map_or("", |v| v.1.as_str())
}
impl Rarity {
    pub(super) fn badge(self) -> (&'static str, Color) {
        match self.tier {
            Some(1) => ("非凡", self.color()),
            Some(2) => ("稀有", self.color()),
            Some(3) => ("史诗", Color::from_rgba(189, 105, 255, 255)),
            Some(4) => ("传说", self.color()),
            Some(5) => ("神话", self.color()),
            _ => ("普通", Color::from_rgba(185, 195, 210, 255)),
        }
    }
    pub(super) fn color(self) -> Color {
        match self.tier {
            Some(5) => MYTHIC,
            Some(0) | None => Color::from_rgba(98, 109, 120, 255),
            _ => {
                Self {
                    premium: false,
                    ..self
                }
                .background()
                .1
            }
        }
    }
    pub(super) fn premium_pattern(self) -> Option<&'static str> {
        match self.tier {
            Some(tier @ 1..=4) if self.premium => Some(PREMIUM[usize::from(tier - 1)]),
            _ => None,
        }
    }
    pub(super) fn background(self) -> (&'static str, Color) {
        if self.tier == Some(5) {
            return (STANDARD, MYTHIC);
        }
        let Some(tier @ 1..=4) = self.tier else {
            return (STANDARD, DARK_GRAY);
        };
        let index = usize::from(tier - 1);
        if let Some(pattern) = self.premium_pattern() {
            (pattern, WHITE)
        } else {
            (
                STANDARD,
                COLORS.get().map_or(DARK_GRAY, |colors| colors[index]),
            )
        }
    }
}

fn center_color(path: &str) -> Color {
    match crate::assets::decode_png(crate::assets::path(path)) {
        Ok(image) => {
            let color = image.get_pixel(u32::from(image.width / 2), u32::from(image.height / 2));
            if color.a > 0.0 {
                Color { a: 1.0, ..color }
            } else {
                DARK_GRAY
            }
        }
        Err(error) => {
            tracing::warn!("Cannot sample Preview rarity color: {error}");
            DARK_GRAY
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Response {
    data: Catalog,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Catalog {
    catalog: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Entry {
    item_id: String,
    description: Option<String>,
    custom_data: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct CustomData {
    rarity: Option<String>,
}

fn index(response: Response) -> HashMap<String, (Rarity, String)> {
    response
        .data
        .catalog
        .into_iter()
        .map(|entry| {
            let tier = entry
                .custom_data
                .as_deref()
                .and_then(|value| serde_json::from_str::<CustomData>(value).ok())
                .and_then(|data| data.rarity?.parse::<u8>().ok())
                .filter(|&tier| tier <= 5);
            let premium = entry.tags.iter().any(|tag| tag == "vip");
            (
                entry.item_id,
                (
                    Rarity { tier, premium },
                    entry.description.unwrap_or_default(),
                ),
            )
        })
        .collect()
}

pub(super) fn lookup(id: &str) -> Rarity {
    ITEMS
        .get()
        .and_then(|items| items.get(id))
        .map(|v| v.0)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_rarity_and_the_exact_vip_tag() {
        let entries = index(
            serde_json::from_str(
                r#"{"data":{"Catalog":[
            {"ItemId":"rare","Description":"限定 | TeTo","CustomData":"{\"Rarity\":\"2\"}","Tags":["vip"]},
            {"ItemId":"non-premium","CustomData":"{\"Rarity\":\"2\"}","Tags":["not-vip"]},
            {"ItemId":"invalid","CustomData":"not json"},
            {"ItemId":"unknown","CustomData":"{\"Rarity\":\"9\"}"}
        ]}}"#,
            )
            .unwrap(),
        );
        assert!(entries["rare"].0 > entries["non-premium"].0);
        assert_eq!(entries["rare"].1, "限定 | TeTo");
        assert!(entries["non-premium"].1.is_empty());
        assert_eq!(
            entries["rare"].0.background(),
            ("icons/ui/Premium_Icons_Rare_round.png", WHITE)
        );
        assert_eq!(entries["non-premium"].0.background().0, STANDARD);
        assert!(entries["invalid"].0 == Rarity::default());
        assert!(entries["unknown"].0 == Rarity::default());
    }

    #[test]
    fn all_backgrounds_decode_with_their_exact_asset_names() {
        warm();
        for (tier, (name, [r, g, b])) in [
            ("Uncommon", [148, 223, 57]),
            ("Rare", [0, 183, 247]),
            ("Epic", [134, 50, 198]),
            ("Legendary", [222, 164, 0]),
        ]
        .into_iter()
        .enumerate()
        {
            let tier = Some(tier as u8 + 1);
            let (path, tint) = Rarity {
                tier,
                premium: true,
            }
            .background();
            assert_eq!(path, format!("icons/ui/Premium_Icons_{name}_round.png"));
            assert_eq!(tint, WHITE);
            assert_eq!(
                Rarity {
                    tier,
                    premium: false
                }
                .background(),
                (STANDARD, Color::from_rgba(r, g, b, 255))
            );
        }
        assert_eq!(center_color(STANDARD), WHITE);
        assert_eq!(center_color("missing-test-background.png"), DARK_GRAY);
        for tier in [None, Some(0)] {
            for premium in [false, true] {
                assert_eq!(Rarity { tier, premium }.background(), (STANDARD, DARK_GRAY));
            }
        }
    }

    #[test]
    fn mythic_theme_matches_badge_and_background() {
        for premium in [false, true] {
            let rarity = Rarity {
                tier: Some(5),
                premium,
            };
            let orange = Color::from_rgba(245, 128, 61, 255);
            assert_eq!(rarity.badge(), ("神话", orange));
            assert_eq!(rarity.background(), (STANDARD, orange));
        }
    }
}
