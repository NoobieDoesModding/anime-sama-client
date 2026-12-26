use anime_sama::{DEFAULT_SITE, Season, Title, set_site, site};

#[test]
fn switching_domains_updates_links_and_season_validation() {
    let title = Title {
        name: "Demo".into(),
        slug: "demo".into(),
        image: None,
        formats: vec![],
        genres: vec![],
        languages: vec![],
        release: None,
        release_url: None,
    };
    let old = site().join("catalogue/demo/s1/vf/").unwrap();
    set_site("new.example").unwrap();
    assert_eq!(title.url(), "https://new.example/catalogue/demo/");
    assert!(Season::from_catalogue_url(old.clone()).is_err());
    let current = site().join(old.path()).unwrap();
    assert!(Season::from_catalogue_url(current).is_ok());
    assert!(set_site("https://new.example/path").is_none());
    assert_eq!(site().as_str(), "https://new.example/");
    set_site(DEFAULT_SITE).unwrap();
    assert!(Season::from_catalogue_url(old).is_ok());
}
