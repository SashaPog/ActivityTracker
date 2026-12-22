//! Registrable domain (eTLD+1) for grouping sites (SPEC §5.1, §8): a small
//! embedded subset of the Public Suffix List. A suffix not listed counts as
//! one label (`.com`, `.ru`), which is right for most hosts; the list covers
//! the common two-label country suffixes and shared hosting domains where
//! each subdomain is a separate site.

/// Multi-label public suffixes (lowercase).
const SUFFIXES: &[&str] = &[
    // Country second-level domains.
    "co.uk",
    "org.uk",
    "ac.uk",
    "gov.uk",
    "me.uk",
    "ltd.uk",
    "plc.uk",
    "net.uk",
    "com.au",
    "net.au",
    "org.au",
    "edu.au",
    "gov.au",
    "co.nz",
    "org.nz",
    "net.nz",
    "co.jp",
    "ne.jp",
    "or.jp",
    "ac.jp",
    "go.jp",
    "co.kr",
    "or.kr",
    "com.br",
    "net.br",
    "org.br",
    "com.ar",
    "com.mx",
    "com.co",
    "com.pe",
    "com.ve",
    "co.in",
    "net.in",
    "org.in",
    "firm.in",
    "co.za",
    "org.za",
    "co.il",
    "org.il",
    "co.id",
    "or.id",
    "web.id",
    "co.th",
    "in.th",
    "com.cn",
    "net.cn",
    "org.cn",
    "com.hk",
    "com.tw",
    "com.sg",
    "com.my",
    "com.ph",
    "com.vn",
    "com.tr",
    "org.tr",
    "com.ua",
    "kiev.ua",
    "org.ua",
    "net.ua",
    "com.ru",
    "org.ru",
    "net.ru",
    "msk.ru",
    "spb.ru",
    "com.by",
    "com.kz",
    "com.pl",
    "net.pl",
    "org.pl",
    "co.at",
    "or.at",
    "com.gr",
    "com.cy",
    "com.mt",
    "com.pt",
    "com.es",
    "com.eg",
    "com.sa",
    "com.pk",
    "com.ng",
    // Hosting where each subdomain belongs to someone else.
    "github.io",
    "gitlab.io",
    "pages.dev",
    "workers.dev",
    "vercel.app",
    "netlify.app",
    "herokuapp.com",
    "web.app",
    "firebaseapp.com",
    "appspot.com",
    "blogspot.com",
    "azurewebsites.net",
    "cloudfront.net",
    "onrender.com",
    "fly.dev",
    "glitch.me",
    "neocities.org",
    "itch.io",
    "substack.com",
    "tumblr.com",
    "wordpress.com",
    "livejournal.com",
    "carrd.co",
    "notion.site",
];

/// The registrable domain of `host` (lowercase, no `www.`): the public
/// suffix plus one label. IP addresses, single-label hosts and the
/// `(browser)` pseudo site are returned unchanged.
pub fn registrable_domain(host: &str) -> &str {
    if host.starts_with('[')
        || host.starts_with('(')
        || host.contains(':')
        || host.chars().all(|c| c.is_ascii_digit() || c == '.')
    {
        return host;
    }
    let dots: Vec<usize> = host
        .char_indices()
        .filter(|&(_, c)| c == '.')
        .map(|(i, _)| i)
        .collect();
    let n = dots.len();
    // The last two labels (the whole host when it has only two).
    let suffix_labels = if SUFFIXES.contains(&last_labels(host, &dots, 2)) {
        2
    } else {
        1
    };
    // The host has n + 1 labels and needs suffix_labels + 1.
    if n <= suffix_labels {
        return host;
    }
    last_labels(host, &dots, suffix_labels + 1)
}

/// The last `count` labels of `host`, whose dots are at `dots`; all of it if
/// it has fewer.
fn last_labels<'a>(host: &'a str, dots: &[usize], count: usize) -> &'a str {
    let dot = dots.len().checked_sub(count).and_then(|k| dots.get(k));
    dot.and_then(|i| host.get(i + 1..)).unwrap_or(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_hosts_keep_two_labels() {
        assert_eq!(registrable_domain("youtube.com"), "youtube.com");
        assert_eq!(registrable_domain("m.youtube.com"), "youtube.com");
        assert_eq!(registrable_domain("a.b.c.example.org"), "example.org");
        assert_eq!(registrable_domain("mail.yandex.ru"), "yandex.ru");
    }

    #[test]
    fn listed_suffixes_keep_three_labels() {
        assert_eq!(registrable_domain("www.bbc.co.uk"), "bbc.co.uk");
        assert_eq!(registrable_domain("news.bbc.co.uk"), "bbc.co.uk");
        assert_eq!(registrable_domain("bbc.co.uk"), "bbc.co.uk");
        assert_eq!(registrable_domain("user.github.io"), "user.github.io");
        assert_eq!(registrable_domain("docs.user.github.io"), "user.github.io");
        assert_eq!(registrable_domain("rozetka.com.ua"), "rozetka.com.ua");
    }

    #[test]
    fn suffixes_ips_and_special_hosts_stay() {
        assert_eq!(registrable_domain("co.uk"), "co.uk");
        assert_eq!(registrable_domain("github.io"), "github.io");
        assert_eq!(registrable_domain("localhost"), "localhost");
        assert_eq!(registrable_domain("192.168.1.10"), "192.168.1.10");
        assert_eq!(registrable_domain("[::1]"), "[::1]");
        assert_eq!(registrable_domain("(browser)"), "(browser)");
    }
}
