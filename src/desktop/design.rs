use super::settings::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Design {
    Carousel,
    Zap,
    Guide,
    Couch,
    Intermission,
    Wall,
    Projection,
    Surprise,
    Books,
    Binder,
    Kanban,
    Album,
    Showcase,
    Stacks,
    Boxes,
    Desktop,
    Stars,
    Subway,
    Orbit,
    Islands,
    Hive,
    Swatches,
    Landscape,
    Maze,
    Spread,
    Scroll,
    Workshop,
    Prints,
    Accordion,
    Bookmarks,
    Lightbox,
    Novel,
    Arcade,
    Vhs,
    Jukebox,
    Teletext,
    Handheld,
    Cartridges,
    Booth,
    Pinball,
    Dashboard,
    Agenda,
    Inbox,
    Compare,
    Explorer,
    Travel,
    Timer,
    Mini,
}

const NAMES: [(&str, &str, u8); 48] = [
    ("Carrousel 3D", "3D carousel", 8),
    ("Zapping", "Channel surfing", 21),
    ("Guide TV", "TV guide", 2),
    ("Canapé", "Couch", 9),
    ("Entracte", "Intermission", 29),
    ("Mur vidéo", "Video wall", 10),
    ("Projection", "Projection", 9),
    ("Séance surprise", "Mystery screening", 24),
    ("Bibliothèque", "Bookshelf", 23),
    ("Classeur", "Binder", 26),
    ("Kanban", "Kanban", 5),
    ("Album de cartes", "Card album", 22),
    ("Vitrine", "Showcase", 4),
    ("Piles", "Stacks", 28),
    ("Coffrets", "Box sets", 16),
    ("Bureau", "Desktop", 2),
    ("Constellations", "Constellations", 25),
    ("Métro", "Subway", 1),
    ("Orbite", "Orbit", 21),
    ("Archipel", "Archipelago", 12),
    ("Nid d’abeille", "Honeycomb", 27),
    ("Nuancier", "Colour wheel", 14),
    ("Panorama", "Panorama", 7),
    ("Labyrinthe", "Maze", 15),
    ("Double page", "Double spread", 14),
    ("Rouleau", "Scroll", 11),
    ("Atelier", "Studio", 22),
    ("Estampes", "Prints", 4),
    ("Accordéon", "Accordion", 30),
    ("Marque-pages", "Bookmarks", 6),
    ("Table lumineuse", "Light table", 9),
    ("Roman illustré", "Visual novel", 8),
    ("Borne d’arcade", "Arcade", 10),
    ("Vidéoclub", "Video store", 24),
    ("Jukebox", "Jukebox", 29),
    ("Télétexte", "Teletext", 31),
    ("Console portable", "Handheld", 19),
    ("Cartouches", "Cartridges", 16),
    ("Photomaton", "Photo booth", 17),
    ("Flipper", "Pinball", 18),
    ("Tableau de bord", "Dashboard", 26),
    ("Agenda", "Planner", 5),
    ("Boîte de réception", "Inbox", 2),
    ("Comparateur", "Compare", 1),
    ("Explorateur", "Explorer", 15),
    ("Voyage", "Travel", 12),
    ("Minuteur", "Timer", 28),
    ("Fenêtre miniature", "Mini window", 8),
];
impl Design {
    pub fn label(self, l: Language) -> &'static str {
        let (fr, en, _) = NAMES[self as usize];
        l.pick(fr, en)
    }
    pub fn palette(self) -> u8 {
        NAMES[self as usize].2
    }
    pub fn group(self) -> usize {
        1 + self as usize / 8
    }
    pub fn group_name(i: usize, l: Language) -> &'static str {
        let (fr, en) = [
            ("Classiques", "Classics"),
            ("Salon", "Living room"),
            ("Collection", "Collection"),
            ("Exploration", "Explore"),
            ("Manga", "Manga"),
            ("Rétro", "Retro"),
            ("Quotidien", "Daily"),
        ][i];
        l.pick(fr, en)
    }
}
