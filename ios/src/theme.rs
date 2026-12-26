//! Palette IDs are stable across app updates and shared with Android.
use super::*;

pub const AUTO: u8 = 0;
const LIGHT: u8 = 1;
const DARK: u8 = 2;

#[derive(serde::Deserialize)]
pub struct Palette {
    pub id: u8,
    pub name: &'static str,
    pub hint: &'static str,
    pub dark: bool,
    pub background: &'static str,
    pub surface: &'static str,
    pub panel: &'static str,
    pub ink: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub hero: &'static str,
    pub glow: &'static str,
}

static PALETTES: LazyLock<Vec<Palette>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/themes/palettes.json")).unwrap()
});

pub fn preference(value: isize) -> u8 {
    PALETTES
        .iter()
        .find(|p| isize::from(p.id) == value)
        .map_or(AUTO, |p| p.id)
}

pub fn resolve(id: u8, night: bool) -> &'static Palette {
    let id = if id == AUTO {
        if night { DARK } else { LIGHT }
    } else {
        id
    };
    PALETTES.iter().find(|p| p.id == id).unwrap()
}

pub fn settings() -> Page {
    Page(
        "Réglages".into(),
        vec![
            Row("Apparence".into(), String::new(), Action::Appearance),
            Row("Site Anime-Sama".into(), anime_sama::site().to_string(), Action::Site),
            Row("Liquid Glass".into(), String::new(), Action::Glass),
            Row(
                "Mises à jour".into(),
                anime_sama::updates::VERSION.into(),
                Action::OpenUpdates,
            ),
        ],
    )
}

pub fn gallery() -> Page {
    let mut rows = vec![Row(
        "Automatique".into(),
        "Suivre le système".into(),
        Action::Theme(AUTO),
    )];
    rows.extend(
        PALETTES
            .iter()
            .map(|p| Row(p.name.into(), p.hint.into(), Action::Theme(p.id))),
    );
    Page("Apparence".into(), rows)
}

pub fn rgb(hex: &str) -> [f64; 3] {
    let rgb = u32::from_str_radix(&hex[1..], 16).unwrap();
    [16, 8, 0].map(|shift| f64::from((rgb >> shift) & 255) / 255.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_ids_and_previews() {
        assert_eq!(preference(-1), AUTO);
        assert_eq!(preference(256 + 1), AUTO);
        assert!(!resolve(AUTO, false).dark);
        assert!(resolve(AUTO, true).dark);
        assert_eq!(resolve(3, true).name, "Noël");
        let mut ids = std::collections::BTreeSet::new();
        for Row(_, _, action) in gallery().1 {
            let Action::Theme(id) = action else { panic!() };
            assert!(ids.insert(id));
            assert_eq!(preference(id.into()), id);
            let path = format!(
                "{}/../assets/themes/theme{id}@3x.png",
                env!("CARGO_MANIFEST_DIR")
            );
            assert!(
                std::fs::read(path)
                    .unwrap()
                    .starts_with(b"\x89PNG\r\n\x1a\n")
            );
        }
    }

    fn luminance(hex: &str) -> f64 {
        assert!(hex.starts_with('#') && hex.len() == 7);
        let [r, g, b] = rgb(hex).map(|c| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn mobile_text_contrast() {
        for p in PALETTES.iter() {
            let readable = |fg, bg| {
                let (a, b) = (luminance(fg), luminance(bg));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(ratio >= 4.5, "{} {fg} on {bg}: {ratio:.2}", p.name);
            };
            for bg in [p.background, p.surface] {
                for fg in [p.ink, p.muted, p.accent] {
                    readable(fg, bg);
                }
            }
            readable(p.accent, p.panel);
            readable(p.muted, p.panel);
            readable(if p.dark { p.background } else { "#FFFFFF" }, p.accent);
            readable("#FFFFFF", p.hero);
            readable(p.glow, p.hero);
        }
    }
}
