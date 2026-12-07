//! Asking the web server: one request at a time, redirects are not followed
//! (each one is a hop of its own), optionally at a fixed address.

use reqwest::blocking::{Client, Response};
use reqwest::header::HeaderMap;
use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

/// What a browser on a Mac says, so firewalls treat Wolfgang like one.
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";
const TIMEOUT: Duration = Duration::from_secs(10);
/// Enough of a page to find its title and robots tag.
const BODY_LIMIT: usize = 2_000_000;

/// One answer from a web server.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Reply {
    pub status: u16,
    pub location: Option<String>,
    pub ip: Option<IpAddr>,
    pub ms: u64,
    pub server: Option<String>,
    /// `X-Redirect-By` (WordPress, Yoast SEO, Redirection, …).
    pub redirect_by: Option<String>,
    pub cloudflare: bool,
    pub x_robots: Option<String>,
    pub content_type: Option<String>,
    #[serde(skip)]
    pub body: String,
}

fn client(fixed: Option<(&str, IpAddr)>) -> reqwest::Result<Client> {
    // The app's updater uses rustls with ring as well; installing twice is harmless.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let mut b = Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(TIMEOUT).connect_timeout(Duration::from_secs(5)).user_agent(USER_AGENT).no_proxy();
    if let Some((host, ip)) = fixed {
        b = b.resolve(host, SocketAddr::new(ip, 0)); // the port comes from the URL
    }
    b.build()
}

/// GET `url` (at `ip`, if given), without following a redirect.
pub fn get(url: &url::Url, ip: Option<IpAddr>) -> Result<Reply, String> {
    let host = url.host_str().unwrap_or_default();
    let client = client(ip.map(|ip| (host, ip))).map_err(|e| e.to_string())?;
    let started = Instant::now();
    let response = client.get(url.clone()).send().map_err(describe)?;
    let ms = started.elapsed().as_millis() as u64;
    Ok(read(response, ms))
}

fn read(r: Response, ms: u64) -> Reply {
    let h = r.headers();
    let text = |h: &HeaderMap, k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    let mut reply = Reply {
        status: r.status().as_u16(),
        location: text(h, "location"),
        ip: r.remote_addr().map(|a| a.ip()),
        ms,
        server: text(h, "server"),
        redirect_by: text(h, "x-redirect-by"),
        cloudflare: h.contains_key("cf-ray"),
        x_robots: text(h, "x-robots-tag"),
        content_type: text(h, "content-type"),
        body: String::new(),
    };
    // Plain text too: a PHP file the server hands out as source comes as text/plain or with no type at all.
    let html = reply.content_type.as_deref().is_none_or(|t| t.contains("html") || t.starts_with("text/plain") || t.contains("php"));
    if html {
        let mut buf = Vec::new();
        let _ = std::io::Read::read_to_end(&mut std::io::Read::take(r, BODY_LIMIT as u64), &mut buf);
        reply.body = String::from_utf8_lossy(&buf).into_owned();
    }
    reply
}

/// reqwest's errors are nested; the innermost cause says what really happened.
fn describe(e: reqwest::Error) -> String {
    if e.is_timeout() {
        return "keine Antwort (Zeitüberschreitung)".into();
    }
    let mut source: &dyn std::error::Error = &e;
    while let Some(s) = source.source() {
        source = s;
    }
    let inner = source.to_string();
    let lower = inner.to_lowercase();
    if lower.contains("refused") {
        "Verbindung abgelehnt (da läuft kein Webserver)".into()
    } else if lower.contains("certificate") || lower.contains("tls") || lower.contains("handshake") {
        format!("HTTPS klappt nicht ({inner})")
    } else if lower.contains("unreachable") || lower.contains("no route") {
        "nicht erreichbar (keine Route)".into()
    } else if lower.contains("dns") || lower.contains("lookup") || lower.contains("nodename") {
        "Name nicht gefunden".into()
    } else {
        inner
    }
}

/// DNS over HTTPS (RFC 8484): the same packet, sent as a POST.
pub fn doh(url: &str, packet: &[u8]) -> std::io::Result<Vec<u8>> {
    let io = |e: reqwest::Error| std::io::Error::other(e.to_string());
    let response = client(None)
        .map_err(io)?
        .post(url)
        .header("content-type", "application/dns-message")
        .header("accept", "application/dns-message")
        .body(packet.to_vec())
        .send()
        .map_err(io)?;
    if !response.status().is_success() {
        return Err(std::io::Error::other(format!("HTTP {}", response.status())));
    }
    Ok(response.bytes().map_err(io)?.to_vec())
}

/// `<title>`, whitespace tidied, entities for the common characters decoded.
pub fn title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let open_end = lower[start..].find('>')? + start + 1;
    let end = lower[open_end..].find("</title")? + open_end;
    let t = html[open_end..end].split_whitespace().collect::<Vec<_>>().join(" ");
    let t = numeric_entities(&t).replace("&amp;", "&").replace("&ndash;", "–").replace("&mdash;", "—").replace("&quot;", "\"").replace("&nbsp;", " ");
    Some(t).filter(|t| !t.is_empty())
}

/// `&#124;`, `&#x7C;` → `|`.
fn numeric_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("&#") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let decoded = after.find(';').filter(|&e| e <= 8).and_then(|e| {
            let n = &after[..e];
            let code = match n.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => n.parse().ok(),
            };
            Some((char::from_u32(code?)?, e))
        });
        match decoded {
            Some((c, e)) => {
                out.push(c);
                rest = &after[e + 1..];
            }
            None => {
                out.push_str("&#");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `<meta name="robots" content="noindex, …">` (also `googlebot`).
pub fn meta_noindex(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    lower.match_indices("<meta").any(|(i, _)| {
        let tag = &lower[i..lower[i..].find('>').map_or(lower.len(), |e| i + e)];
        (tag.contains("name=\"robots\"") || tag.contains("name='robots'") || tag.contains("name=\"googlebot\"")) && tag.contains("noindex")
    })
}

pub fn is_wordpress(html: &str) -> bool {
    html.contains("/wp-content/") || html.contains("/wp-includes/") || html.to_ascii_lowercase().contains("content=\"wordpress")
}

/// WordPress's own page while it updates itself („Briefly unavailable for scheduled maintenance“).
pub fn wordpress_maintenance(status: u16, html: &str) -> bool {
    status == 503 && html.contains("scheduled maintenance")
}

/// `<meta http-equiv="refresh" content="0; url=…">`: a redirect the server doesn't know about.
pub fn meta_refresh(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let i = lower.find("http-equiv=\"refresh\"").or_else(|| lower.find("http-equiv='refresh'"))?;
    let tag_start = lower[..i].rfind('<')?;
    let tag = &html[tag_start..tag_start + lower[tag_start..].find('>')?];
    let url = tag.to_ascii_lowercase().find("url=")?;
    Some(tag[url + 4..].trim_matches(|c: char| c == '"' || c == '\'' || c.is_whitespace()).to_owned()).filter(|u| !u.is_empty())
}

/// Why a reply is not the website: what kind of stand-in it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stand {
    /// The web server's own welcome page: the domain isn't set up on this server.
    WebServer,
    /// The hosting panel's page for a domain without content (Plesk, cPanel, „Hier entsteht …“).
    Hoster,
    /// A parking or for-sale page: the domain doesn't point at the webspace at all.
    Parked,
    /// The hoster has switched the account off.
    Suspended,
    /// „Index of /“: no index file where the domain points.
    Listing,
    /// PHP handed out as source instead of run.
    PhpSource,
    /// WordPress can't reach its database.
    WpDatabase,
    /// WordPress wants to be installed: the database is empty or the table prefix is wrong.
    WpInstall,
    /// A fresh WordPress with „Hallo Welt!“: the real content didn't come along.
    WpFresh,
}

/// A reply that isn't the website, with what it is („die Standardseite von nginx“).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Placeholder {
    pub stand: Stand,
    pub what: &'static str,
}

/// What servers, hosting panels and registrars show instead of a website: matched on the
/// lowercased page, first match wins. Phrases from the pages themselves, not guesses.
const PLACEHOLDERS: &[(&str, Stand, &str)] = &[
    ("<title>welcome to nginx!</title>", Stand::WebServer, "die Standardseite von nginx („Welcome to nginx!“)"),
    ("apache2 ubuntu default page", Stand::WebServer, "die Standardseite von Apache (Ubuntu)"),
    ("apache2 debian default page", Stand::WebServer, "die Standardseite von Apache (Debian)"),
    ("test page for the apache http server", Stand::WebServer, "die Testseite von Apache"),
    ("apache http server test page", Stand::WebServer, "die Testseite von Apache"),
    ("<h1>it works!</h1>", Stand::WebServer, "die Standardseite von Apache („It works!“)"),
    ("<title>iis windows server</title>", Stand::WebServer, "die Standardseite von IIS"),
    ("<title>iis7</title>", Stand::WebServer, "die Standardseite von IIS"),
    ("caddy works!", Stand::WebServer, "die Standardseite von Caddy"),
    ("<title>test page for the nginx", Stand::WebServer, "die Testseite von nginx"),
    ("<title>domain default page</title>", Stand::Hoster, "die Standardseite von Plesk („Domain Default page“)"),
    ("defaultwebpage.cgi", Stand::Hoster, "die Standardseite von cPanel"),
    ("future home of something quite cool", Stand::Hoster, "die Platzhalterseite von cPanel"),
    ("hier entsteht eine neue internetpräsenz", Stand::Hoster, "die Platzhalterseite des Hosters („Hier entsteht eine neue Internetpräsenz“)"),
    ("hier entsteht in kürze", Stand::Hoster, "eine Platzhalterseite („Hier entsteht in Kürze …“)"),
    ("this account has been suspended", Stand::Suspended, "die Meldung „Account gesperrt“ des Hosters"),
    ("<title>account suspended", Stand::Suspended, "die Meldung „Account gesperrt“ des Hosters"),
    ("this domain is parked", Stand::Parked, "eine Parkseite"),
    ("parked free, courtesy of", Stand::Parked, "eine Parkseite"),
    ("this domain may be for sale", Stand::Parked, "eine Verkaufsseite für die Domain"),
    ("this domain is for sale", Stand::Parked, "eine Verkaufsseite für die Domain"),
    ("diese domain steht zum verkauf", Stand::Parked, "eine Verkaufsseite für die Domain"),
    ("<title>index of /", Stand::Listing, "nur eine Dateiliste („Index of /“)"),
    ("<title>directory listing for /", Stand::Listing, "nur eine Dateiliste („Directory listing for /“)"),
    ("error establishing a database connection", Stand::WpDatabase, "„Error establishing a database connection“"),
    ("fehler beim aufbau einer datenbankverbindung", Stand::WpDatabase, "„Fehler beim Aufbau einer Datenbankverbindung“"),
    ("welcome to wordpress. this is your first post", Stand::WpFresh, "eine frische WordPress-Installation („Hello world!“)"),
    ("willkommen bei wordpress. dies ist dein erster beitrag", Stand::WpFresh, "eine frische WordPress-Installation („Hallo Welt!“)"),
    ("willkommen bei wordpress. dies ist ihr erster beitrag", Stand::WpFresh, "eine frische WordPress-Installation („Hallo Welt!“)"),
];

/// Whether the reply for `url` is something else than the website: a default page, a
/// placeholder, PHP source, WordPress without its database.
pub fn placeholder(url: &str, html: &str) -> Option<Placeholder> {
    if url.contains("/wp-admin/install.php") || url.contains("/wp-admin/setup-config.php") {
        return Some(Placeholder { stand: Stand::WpInstall, what: "die Installationsseite von WordPress" });
    }
    let start = html.trim_start();
    if start.starts_with("<?php") || (start.len() < 200_000 && !start.starts_with('<') && start.contains("<?php")) {
        return Some(Placeholder { stand: Stand::PhpSource, what: "den PHP-Quelltext statt der Seite" });
    }
    let lower = html.to_lowercase();
    let found = PLACEHOLDERS.iter().find(|(needle, ..)| lower.contains(needle)).map(|&(_, stand, what)| Placeholder { stand, what })?;
    // „Hello world!“ left over on a real blog's front page isn't a fresh install: that one is short.
    (found.stand != Stand::WpFresh || visible_text(html).chars().count() < 3000).then_some(found)
}

/// What the site is built with, from the generator tag or the paths it loads from.
pub fn built_with(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    // Known names from the generator tag, then telltale paths.
    const BY_GENERATOR: &[(&str, &str)] = &[
        ("wordpress", "WordPress"), ("astro", "Astro"), ("typo3", "TYPO3"), ("joomla", "Joomla"), ("drupal", "Drupal"),
        ("contao", "Contao"), ("shopware", "Shopware"), ("wix.com", "Wix"), ("jimdo", "Jimdo"), ("webflow", "Webflow"),
        ("squarespace", "Squarespace"), ("hugo", "Hugo"), ("jekyll", "Jekyll"), ("gatsby", "Gatsby"), ("next.js", "Next.js"),
        ("nuxt", "Nuxt"), ("eleventy", "Eleventy"), ("ghost", "Ghost"), ("kirby", "Kirby"), ("craft cms", "Craft CMS"),
        ("processwire", "ProcessWire"), ("woocommerce", "WordPress"), ("elementor", "WordPress"),
    ];
    if let Some(generator) = meta_content(&lower, "generator") {
        if let Some((_, name)) = BY_GENERATOR.iter().find(|(k, _)| generator.contains(k)) {
            return Some((*name).into());
        }
    }
    const BY_PATH: &[(&str, &str)] = &[
        ("/wp-content/", "WordPress"), ("/wp-includes/", "WordPress"), ("/_astro/", "Astro"), ("data-astro-cid", "Astro"),
        ("<astro-island", "Astro"), ("/typo3conf/", "TYPO3"), ("/typo3temp/", "TYPO3"), ("/_next/", "Next.js"),
        ("/_nuxt/", "Nuxt"), ("window.__nuxt", "Nuxt"), ("/sites/default/files/", "Drupal"), ("/media/jui/", "Joomla"),
        ("static.wixstatic.com", "Wix"), ("cdn.shopify.com", "Shopify"), ("assets.squarespace.com", "Squarespace"),
        ("jimstatic.com", "Jimdo"), ("/bundles/contao", "Contao"), ("/assets/contao/", "Contao"), ("data-wf-site", "Webflow"),
        ("/_app/immutable/", "SvelteKit"), ("/build/_assets/", "Remix"), ("/files/contao", "Contao"),
    ];
    if let Some((_, name)) = BY_PATH.iter().find(|(k, _)| lower.contains(k)) {
        return Some((*name).into());
    }
    let generator = meta_content(html, "generator").or_else(|| meta_content(html, "Generator"))?;
    Some(generator.chars().take(40).collect())
}

/// `content` of `<meta name="…">`.
fn meta_content(html: &str, name: &str) -> Option<String> {
    html.match_indices("<meta").find_map(|(i, _)| {
        let tag = &html[i..html[i..].find('>').map_or(html.len(), |e| i + e)];
        if !(tag.contains(&format!("name=\"{name}\"")) || tag.contains(&format!("name='{name}'"))) {
            return None;
        }
        let at = tag.find("content=")? + 8;
        let quote = tag[at..].chars().next()?;
        let rest = &tag[at + 1..];
        Some(rest[..rest.find(quote)?].trim().to_owned()).filter(|c| !c.is_empty())
    })
}

/// The words a visitor would see: no tags, scripts or styles, whitespace tidied.
pub fn visible_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::new();
    let mut i = 0;
    while i < html.len() {
        let Some(open) = lower[i..].find('<').map(|o| i + o) else {
            out.push_str(&html[i..]);
            break;
        };
        out.push_str(&html[i..open]);
        out.push(' ');
        let skip_to = ["script", "style", "noscript", "template"].iter().find(|t| lower[open + 1..].starts_with(*t)).and_then(|t| lower[open..].find(&format!("</{t}")).map(|e| open + e));
        let from = skip_to.unwrap_or(open);
        i = lower[from..].find('>').map_or(html.len(), |e| from + e + 1);
    }
    out.replace("&nbsp;", " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_page() {
        let html = r#"<html><head><meta charset="utf-8"><title>
            Startseite &#8211; Kunde &amp; Co</title>
            <meta name="robots" content="noindex, nofollow">
            <link rel="stylesheet" href="/wp-content/themes/x/style.css"></head></html>"#;
        assert_eq!(title(html).as_deref(), Some("Startseite – Kunde & Co"));
        assert_eq!(title("<title>CMS &#124; WordPress &#x2014; &#038; &#oops;</title>").as_deref(), Some("CMS | WordPress — & &#oops;"));
        assert!(meta_noindex(html) && is_wordpress(html));
        assert!(!meta_noindex(r#"<meta name="robots" content="index, follow"><meta name="description" content="noindex ist hier nur Text">"#));
        assert_eq!(meta_refresh(r#"<META HTTP-EQUIV="refresh" CONTENT="0; URL=https://neu.de/">"#).as_deref(), Some("https://neu.de/"));
        assert!(wordpress_maintenance(503, "<h1>Briefly unavailable for scheduled maintenance. Check back in a minute.</h1>"));
    }

    #[test]
    fn knows_a_stand_in_from_the_website() {
        let stand = |url: &str, html: &str| placeholder(url, html).map(|p| p.stand);
        assert_eq!(stand("https://x.de/", "<!DOCTYPE html><html><head><title>Welcome to nginx!</title></head>"), Some(Stand::WebServer));
        assert_eq!(stand("https://x.de/", "<title>Apache2 Ubuntu Default Page: It works</title>"), Some(Stand::WebServer));
        assert_eq!(stand("https://x.de/", "<html><body><h1>It works!</h1></body></html>"), Some(Stand::WebServer));
        assert_eq!(stand("https://x.de/", "<html><head><title>Index of /</title></head>"), Some(Stand::Listing));
        assert_eq!(stand("https://x.de/", "<title>Domain Default page</title>"), Some(Stand::Hoster));
        assert_eq!(stand("https://x.de/", "<?php\n/** Loads the WordPress Environment */\nrequire __DIR__ . '/wp-blog-header.php';"), Some(Stand::PhpSource));
        assert_eq!(stand("https://x.de/wp-admin/install.php", "<title>WordPress › Installation</title>"), Some(Stand::WpInstall));
        assert_eq!(stand("https://x.de/", "<h1>Error establishing a database connection</h1>"), Some(Stand::WpDatabase));
        assert_eq!(stand("https://x.de/", "<p>Willkommen bei WordPress. Dies ist dein erster Beitrag. Bearbeite oder lösche ihn</p>"), Some(Stand::WpFresh));
        // A real page that mentions nginx is still the website.
        assert_eq!(stand("https://x.de/", "<title>Hosting bei uns</title><p>Wir setzen auf nginx und Apache.</p>"), None);
    }

    #[test]
    fn knows_what_a_site_is_built_with() {
        assert_eq!(built_with(r#"<meta name="generator" content="Astro v4.15.2">"#).as_deref(), Some("Astro"));
        assert_eq!(built_with(r#"<link rel="stylesheet" href="/_astro/index.Bx1.css">"#).as_deref(), Some("Astro"));
        assert_eq!(built_with(r#"<meta name="generator" content="WordPress 6.7.1">"#).as_deref(), Some("WordPress"));
        assert_eq!(built_with(r#"<meta name="generator" content="TYPO3 CMS">"#).as_deref(), Some("TYPO3"));
        assert_eq!(built_with(r#"<meta name="generator" content="Selbstgebaut 2.0">"#).as_deref(), Some("Selbstgebaut 2.0"));
        assert_eq!(built_with("<html><body><h1>Hallo</h1></body></html>"), None);
    }

    #[test]
    fn sees_what_a_visitor_sees() {
        let html = "<html><head><title>T</title><style>p{color:red}</style><script>var x = '<b>';</script></head><body><h1>Hallo&nbsp;Welt</h1>\n<p>Text</p></body></html>";
        assert_eq!(visible_text(html), "T Hallo Welt Text");
    }
}
