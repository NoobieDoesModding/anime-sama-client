//! Blocking, read-only client for Anime-Sama's public French catalogue.
pub mod animation;
pub mod transfers;
pub mod history;
pub mod manga;
pub mod offline;
mod playback;
pub mod skip;
pub mod updates;
pub use playback::{Episodes, Host, Quality, Season};
use scraper::{ElementRef, Html, Selector};
use std::time::Duration;
use url::Url;

mod site;
pub use site::{DEFAULT_SITE, parse_site, set_site, site};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Request failed: {0}")]
    Http(#[from] ureq::Error),
    #[error("Expected {0}. The site may have changed or returned a challenge page.")]
    Markup(&'static str),
    #[error("Invalid catalogue slug")]
    Slug,
    #[error("Page numbers start at 1")]
    Page,
    #[error("Unsupported image URL")]
    Image,
    #[error(
        "No supported video source for this episode. Try a different language or open the season on Anime-Sama."
    )]
    Unavailable,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Title {
    pub name: String,
    pub slug: String,
    pub image: Option<Url>,
    pub formats: Vec<String>,
    pub genres: Vec<String>,
    pub languages: Vec<String>,
    pub release: Option<String>,
    pub release_url: Option<Url>,
}

impl Title {
    pub fn url(&self) -> String {
        format!("{}catalogue/{}/", site(), self.slug)
    }
}

#[derive(Debug)]
pub struct Home {
    pub featured: Vec<Title>,
    pub episodes: Vec<Title>,
    pub scans: Vec<Title>,
    pub classics: Vec<Title>,
    pub gems: Vec<Title>,
    pub new_titles: Vec<Title>,
}

#[derive(Debug)]
pub struct Page {
    pub titles: Vec<Title>,
    pub has_next: bool,
}

#[derive(Debug)]
pub struct Details {
    pub name: String,
    pub metadata: String,
    pub genres: Vec<String>,
    pub synopsis: String,
    pub seasons: Vec<Season>,
}

#[derive(Clone)]
pub struct Client(ureq::Agent);

impl Default for Client {
    fn default() -> Self {
        Self::with_timeout(Duration::from_secs(15))
    }
}
impl Client {
    fn with_timeout(timeout: Duration) -> Self {
        let builder = ureq::Agent::config_builder();
        // On Android 6 kernels without getrandom, AWS-LC can wait beyond the
        // HTTP timeout for 256 bits of entropy. Ring polls the kernel for readiness.
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let builder = builder.tls_config(
            ureq::tls::TlsConfig::builder()
                .unversioned_rustls_crypto_provider(rustls::crypto::ring::default_provider().into())
                .build(),
        );
        let config = builder
            .timeout_global(Some(timeout))
            .user_agent(concat!("anime-sama-rust/", env!("CARGO_PKG_VERSION")))
            .max_redirects(0)
            .build();
        Self(ureq::Agent::new_with_config(config))
    }
}

impl Client {
    fn document(&self, url: &str) -> Result<Html, Error> {
        let html = self
            .0
            .get(url)
            .call()?
            .body_mut()
            .with_config()
            .limit(4 * 1024 * 1024)
            .read_to_string()?;
        Ok(Html::parse_document(&html))
    }

    pub fn home(&self) -> Result<Home, Error> {
        parse_home(&self.document(site().as_str())?)
    }

    /// Use an empty query to browse the complete catalogue, one page at a time.
    pub fn search(&self, query: &str, page: u32) -> Result<Page, Error> {
        if page == 0 {
            return Err(Error::Page);
        }
        let url = search_url(query, page);
        parse_page(&self.document(url.as_str())?)
    }

    /// Fetch by the catalogue slug returned in a [Title], e.g. `naruto`.
    pub fn details(&self, slug: &str) -> Result<Details, Error> {
        if !valid_slug(slug) {
            return Err(Error::Slug);
        }
        parse_details(&self.document(&format!("{}catalogue/{slug}/", site()))?, slug)
    }

    pub fn artwork(&self, url: &Url) -> Result<Vec<u8>, Error> {
        if !is_artwork(url) {
            return Err(Error::Image);
        }
        Ok(self
            .0
            .get(url.as_str())
            .call()?
            .body_mut()
            .with_config()
            .limit(6 * 1024 * 1024)
            .read_to_vec()?)
    }
}

fn search_url(query: &str, page: u32) -> Url {
    let mut url = site().join("catalogue/").unwrap();
    if !query.trim().is_empty() {
        url.query_pairs_mut().append_pair("search", query.trim());
    }
    url.query_pairs_mut().append_pair("page", &page.to_string());
    url
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug != "."
        && slug != ".."
        && slug
            .chars()
            .all(|c| c.is_alphanumeric() || "-_.".contains(c))
}

fn absolute(path: &str) -> Option<Url> {
    let url = site().join(path).ok()?;
    (url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none())
    .then_some(url)
}

fn catalogue_link(path: &str) -> Option<(String, Url)> {
    let url = absolute(path)?;
    if url.origin() != site().origin() {
        return None;
    }
    let slug = url.path().strip_prefix("/catalogue/")?.split('/').next()?;
    valid_slug(slug).then_some((slug.to_owned(), url))
}

fn is_artwork(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && match url.host_str() {
            Some(_) if url.path().starts_with("/img/") && url.origin() == site().origin() => true,
            Some("cdn.jsdelivr.net") => url.path().starts_with("/gh/Anime-Sama/IMG@img/"),
            Some("raw.githubusercontent.com") => url.path().starts_with("/Anime-Sama/IMG/img/"),
            Some("uploads.mangadex.org") if url.path().starts_with("/covers/") => true,
            Some(host) if host.ends_with(".mangadex.org") || host.ends_with(".mangadex.network") => {
                url.path().starts_with("/data/") || url.path().starts_with("/data-saver/")
            }
            _ => false,
        }
}

// All selectors are constants in this module.
fn css(s: &str) -> Selector {
    Selector::parse(s).unwrap()
}

fn text(el: ElementRef<'_>) -> String {
    el.text()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

fn first(el: ElementRef<'_>, selector: &str) -> Option<String> {
    el.select(&css(selector))
        .next()
        .map(text)
        .filter(|s| !s.is_empty())
}

fn attr<'a>(el: ElementRef<'a>, selector: &str, name: &str) -> Option<&'a str> {
    el.select(&css(selector)).next()?.attr(name)
}

fn card(el: ElementRef<'_>) -> Option<Title> {
    let featured = el.value().classes().any(|c| c == "ak-slide");
    let link = attr(el, ".as-carte-lien, .ak-slide-cta", "href").and_then(catalogue_link);
    let slug = match el.attr("data-url") {
        Some(path) => catalogue_link(path)?.0,
        None => link.as_ref()?.0.clone(),
    };
    let name = el
        .attr("data-nom")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| first(el, ".as-carte-titre, .ak-slide-title"))?;
    let image = attr(el, ".as-carte-image img, .ak-slide-bg img", "src")
        .and_then(absolute)
        .filter(is_artwork)
        .or_else(|| el.attr("data-img").and_then(absolute).filter(is_artwork));
    let formats = el.select(&css(".as-badge")).map(text).collect();
    let genres = el.select(&css(".ak-genre-tag")).map(text).collect();
    let languages = el
        .select(&css(".as-drapeau img, .ak-cta-flag"))
        .filter_map(|img| img.attr("alt").map(str::to_owned))
        .collect();
    let release = first(el, ".as-carte-info > span:not(.as-carte-temps), .ak-badge");
    let release_url = link
        .filter(|(target, _)| target == &slug && (featured || release.is_some()))
        .map(|(_, url)| url);
    Some(Title {
        name,
        slug,
        image,
        formats,
        genres,
        languages,
        release,
        release_url,
    })
}

fn parse_home(doc: &Html) -> Result<Home, Error> {
    let cards = |s| doc.select(&css(s)).filter_map(card).collect::<Vec<_>>();
    let home = Home {
        featured: cards(".ak-slide:not([aria-hidden=true])"),
        episodes: cards("#containerAjoutsAnimes .as-carte"),
        scans: cards("#containerAjoutsScans .as-carte"),
        classics: cards("#containerClassiques .as-carte"),
        gems: cards("#containerPepites .as-carte"),
        new_titles: cards("#containerSorties .as-carte"),
    };
    if home.episodes.is_empty() && home.scans.is_empty() {
        return Err(Error::Markup("recent releases"));
    }
    Ok(home)
}

fn parse_page(doc: &Html) -> Result<Page, Error> {
    let list = doc
        .select(&css("#list_catalog"))
        .next()
        .ok_or(Error::Markup("the catalogue"))?;
    let titles: Vec<_> = list.select(&css(".as-carte")).filter_map(card).collect();
    if titles.is_empty() && !text(list).contains("Aucun résultat") {
        return Err(Error::Markup("catalogue entries"));
    }
    Ok(Page {
        titles,
        has_next: doc
            .select(&css("#list_pagination a[rel=next]"))
            .next()
            .is_some(),
    })
}

fn parse_details(doc: &Html, slug: &str) -> Result<Details, Error> {
    skip::remember(slug, doc);
    let root = doc.root_element();
    Ok(Details {
        name: first(root, "#titreOeuvre").ok_or(Error::Markup("a title page"))?,
        metadata: first(root, ".oe-meta").unwrap_or_default(),
        genres: root
            .select(&css(".oe-genres .genre-pill"))
            .map(text)
            .collect(),
        seasons: playback::seasons(doc, slug),
        synopsis: first(root, "#synopsisText").unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_encodes_query_without_injecting_parameters() {
        let url = search_url("  été & #1? +page=5  ", 2);
        let pairs = url.query_pairs().collect::<Vec<_>>();
        assert_eq!(pairs.len(), 2);
        assert_eq!(pairs[0].1, "été & #1? +page=5");
        assert_eq!(pairs[1].1, "2");
        assert_eq!(search_url("", 1).query(), Some("page=1"));
        assert!(matches!(
            Client::default().search("test", 0),
            Err(Error::Page)
        ));
    }

    #[test]
    fn reads_cards_and_pagination_inside_the_catalogue_only() {
        let doc = Html::parse_document(
            r#"
            <div class="as-carte" data-url="/catalogue/other/" data-nom="Other"></div>
            <div id="list_catalog">
              <div class="as-carte" data-url="/catalogue/2.5-test/" data-nom="  A &amp; B  ">
                <div class="as-carte-image"><img src="/img/a.webp"></div>
                <span class="as-badge">Anime</span><span class="as-badge">Scans</span>
                <span class="as-drapeau"><img alt="VF"></span>
              </div>
            </div>
            <div id="list_pagination"><a rel="next" href="?page=2"></a></div>"#,
        );
        let page = parse_page(&doc).unwrap();
        assert!(page.has_next);
        assert_eq!(page.titles.len(), 1);
        let item = &page.titles[0];
        assert_eq!(item.name, "A & B");
        assert_eq!(item.url(), "https://anime-sama.tv/catalogue/2.5-test/");
        assert_eq!(
            item.image.as_ref().unwrap().as_str(),
            "https://anime-sama.tv/img/a.webp"
        );
        assert_eq!(item.formats, ["Anime", "Scans"]);
        assert_eq!(item.languages, ["VF"]);
    }

    #[test]
    fn distinguishes_no_matches_from_changed_markup() {
        let empty =
            Html::parse_document("<div id=list_catalog><p>Aucun résultat trouvé.</p></div>");
        let page = parse_page(&empty).unwrap();
        assert!(page.titles.is_empty() && !page.has_next);
        let unknown = Html::parse_document("<div id=list_catalog>Unexpected</div>");
        assert!(parse_page(&unknown).is_err());
        assert!(parse_home(&unknown).is_err());
        assert!(parse_details(&unknown, "a").is_err());
    }

    #[test]
    fn separates_home_sections_and_ignores_carousel_clones() {
        let doc = Html::parse_document(
            r#"
          <div class="ak-slide" aria-hidden="true"><a class="ak-slide-cta" href="/catalogue/a/"></a><h2 class="ak-slide-title">Clone</h2></div>
          <div class="ak-slide"><a class="ak-slide-cta" href="/catalogue/a/saison1/vf/"></a>
            <h2 class="ak-slide-title">A</h2><span class="ak-genre-tag">Drame</span></div>
          <div id="containerAjoutsAnimes"><div class="as-carte" data-url="/catalogue/b/" data-nom="B">
            <a class="as-carte-lien" href="/catalogue/b/saison1/vostfr/"></a>
            <div class="as-carte-info"><span>Épisode 4</span><span class="as-carte-temps">12h</span></div>
          </div></div>
          <div id="containerAjoutsScans"><div class="as-carte" data-url="/catalogue/c/" data-nom="C"></div></div>"#,
        );
        let home = parse_home(&doc).unwrap();
        assert_eq!(home.featured.len(), 1);
        assert_eq!(home.featured[0].slug, "a");
        assert_eq!(home.featured[0].genres, ["Drame"]);
        assert_eq!(home.episodes[0].release.as_deref(), Some("Épisode 4"));
        assert_eq!(
            home.episodes[0].release_url.as_ref().unwrap().path(),
            "/catalogue/b/saison1/vostfr/"
        );
        assert_eq!(home.scans[0].name, "C");
        assert!(home.scans[0].image.is_none());
    }

    #[test]
    fn handles_optional_fields_and_nested_description_text() {
        let doc = Html::parse_document(
            r#"
            <h1 id="titreOeuvre"> Test </h1><p class="oe-meta">2024<span>·</span>Série</p>
            <p id="synopsisText">Le <em>premier</em><br> jour.</p>"#,
        );
        let d = parse_details(&doc, "a").unwrap();
        assert_eq!(d.metadata, "2024 · Série");
        assert_eq!(d.synopsis, "Le premier jour.");
        assert!(d.genres.is_empty());
    }

    #[test]
    fn rejects_offsite_links_and_invalid_slugs() {
        for slug in ["", "../other", ".", "..", "test?q=a", "test#frag", "%2f"] {
            assert!(matches!(Client::default().details(slug), Err(Error::Slug)));
        }
        for link in [
            "//example.org/catalogue/a/",
            "javascript:alert(1)",
            "/other/a/",
            "http://anime-sama.tv/catalogue/a/",
        ] {
            assert!(catalogue_link(link).is_none());
        }
        assert!(!is_artwork(
            &Url::parse("https://cdn.jsdelivr.net/other/a.jpg").unwrap()
        ));
    }

    #[test]
    fn mangadex_artwork_paths() {
        for (url,allowed) in [
            ("https://node.mangadex.network/data-saver/hash/001.jpg",true),
            ("https://node.mangadex.network/data/hash/001.jpg",true),
            ("http://node.mangadex.network/data/hash/001.jpg",false),
            ("https://fake-mangadex.network/data/hash/001.jpg",false),
            ("https://node.mangadex.network/other/hash/001.jpg",false),
        ] { assert_eq!(is_artwork(&Url::parse(url).unwrap()),allowed); }
        for path in ["covers/id/cover.jpg", "data/hash/page.png"] {
            let url = Url::parse(&format!("https://uploads.mangadex.org/{path}")).unwrap();
            assert!(is_artwork(&url));
        }
        assert!(!is_artwork(&Url::parse("https://uploads.mangadex.org/other/file").unwrap()));
    }
}
