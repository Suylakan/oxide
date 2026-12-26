// Public API surface is consumed incrementally by main.rs/pages.rs.
#![allow(dead_code)]

/// Internal `oxide://` page names recognized by Oxide.
pub const INTERNAL_PAGES: &[&str] = &[
    "home",
    "history",
    "bookmarks",
    "settings",
    "downloads",
    "shortcuts",
    "performance",
    "about",
    "clear-data",
    "reading-list",
    "notes",
    "tasks",
    "core",
    "discover",
    "gx-control",
    "gx-corner",
    "passwords",
];

/// Converts an `oxide://<page>` URL into `http://oxide.localhost/<page>` for WebView2
/// custom-protocol navigation on Windows. Empty inputs default to `http://oxide.localhost/home`.
/// Non-internal URLs are returned unchanged.
pub fn to_webview_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return "http://oxide.localhost/home".to_string();
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("oxide://") {
        let rest = trimmed[8..].trim_start_matches('/');
        if rest.is_empty() {
            return "http://oxide.localhost/home".to_string();
        }
        return format!("http://oxide.localhost/{rest}");
    }

    if lower == "http://oxide.localhost"
        || lower == "http://oxide.localhost/"
        || lower == "https://oxide.localhost"
        || lower == "https://oxide.localhost/"
    {
        return "http://oxide.localhost/home".to_string();
    }

    trimmed.to_string()
}

/// Converts a WebView2 `http://oxide.localhost/<page>` URL back to `oxide://<page>` for display.
/// Non-internal URLs are returned unchanged.
pub fn to_display_url(url: &str) -> String {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();

    let rest = if lower.starts_with("http://oxide.localhost") {
        Some(&trimmed["http://oxide.localhost".len()..])
    } else if lower.starts_with("https://oxide.localhost") {
        Some(&trimmed["https://oxide.localhost".len()..])
    } else {
        None
    };

    if let Some(rest) = rest {
        if rest.is_empty() || rest == "/" {
            return "oxide://home".to_string();
        }
        if let Some(after_slash) = rest.strip_prefix('/') {
            let page = after_slash.trim_start_matches('/');
            if page.is_empty() {
                return "oxide://home".to_string();
            }
            return format!("oxide://{page}");
        }
    }

    trimmed.to_string()
}

/// Extracts the lowercase hostname from a URL (without scheme, userinfo, port, path, query, or fragment).
/// Returns an empty string for internal `oxide://`, `about:`, or `file://` URLs.
pub fn extract_host(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("oxide://")
        || lower.starts_with("about:")
        || lower.starts_with("file://")
        || lower.starts_with("data:")
        || lower.starts_with("javascript:")
    {
        return String::new();
    }

    let after_scheme = match lower.find("://") {
        Some(idx) => &lower[idx + 3..],
        None => lower.as_str(),
    };

    // Strip path, query, and fragment
    let authority = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");

    // Strip optional userinfo (user:pass@)
    let host_port = match authority.rfind('@') {
        Some(idx) => &authority[idx + 1..],
        None => authority,
    };

    if host_port.is_empty() {
        return String::new();
    }

    // Handle bracketed IPv6 literals like [::1]:8080
    if host_port.starts_with('[') {
        if let Some(end) = host_port.find(']') {
            return host_port[..=end].to_string();
        }
        return host_port.to_string();
    }

    // Strip port
    host_port
        .split(':')
        .next()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_string()
}

/// A search engine with a keyword shortcut. `url_template` contains `%s` for the query.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SearchEngine {
    pub name: String,
    pub keyword: String,
    pub url_template: String,
}

fn engine(name: &str, keyword: &str, tpl: &str) -> SearchEngine {
    SearchEngine {
        name: name.to_string(),
        keyword: keyword.to_string(),
        url_template: tpl.to_string(),
    }
}

/// Built-in search engines (the `name` is what `Settings::search_engine` stores).
pub fn builtin_search_engines() -> Vec<SearchEngine> {
    vec![
        engine("google", "g", "https://www.google.com/search?q=%s"),
        engine("duckduckgo", "ddg", "https://duckduckgo.com/?q=%s"),
        engine("bing", "b", "https://www.bing.com/search?q=%s"),
        engine("brave", "br", "https://search.brave.com/search?q=%s"),
        engine("youtube", "yt", "https://www.youtube.com/results?search_query=%s"),
        engine("wikipedia", "w", "https://en.wikipedia.org/w/index.php?search=%s"),
        engine("github", "gh", "https://github.com/search?q=%s"),
        engine("stackoverflow", "so", "https://stackoverflow.com/search?q=%s"),
        engine("maps", "maps", "https://www.google.com/maps/search/%s"),
    ]
}

/// Builds a search URL for the named engine (builtin or custom; falls back to Google).
pub fn search_url(engine_name: &str, query: &str, custom: &[SearchEngine]) -> String {
    let name = engine_name.trim().to_ascii_lowercase();
    let builtin = builtin_search_engines();
    let found = custom
        .iter()
        .chain(builtin.iter())
        .find(|e| e.name.to_ascii_lowercase() == name || (!name.is_empty() && e.keyword.to_ascii_lowercase() == name));
    let tpl = found
        .map(|e| e.url_template.clone())
        .unwrap_or_else(|| builtin[0].url_template.clone());
    apply_template(&tpl, query)
}

fn apply_template(tpl: &str, query: &str) -> String {
    let encoded = percent_encode(query);
    if tpl.contains("%s") {
        tpl.replace("%s", &encoded)
    } else {
        format!("{tpl}{encoded}")
    }
}

/// Resolves `<keyword> <query>` (e.g. `yt cats`) against custom then builtin engines.
pub fn resolve_keyword_search(input: &str, custom: &[SearchEngine]) -> Option<String> {
    let trimmed = input.trim();
    let (kw, query) = trimmed.split_once(char::is_whitespace)?;
    let query = query.trim();
    if query.is_empty() || kw.is_empty() {
        return None;
    }
    let kw = kw.to_ascii_lowercase();
    let builtin = builtin_search_engines();
    custom
        .iter()
        .chain(builtin.iter())
        .find(|e| !e.keyword.is_empty() && e.keyword.to_ascii_lowercase() == kw)
        .map(|e| apply_template(&e.url_template, query))
}

/// Smart URL normalization: turns user input into a valid URL or a search query.
pub fn normalize_input(raw: &str, search_engine: &str) -> String {
    normalize_input_with(raw, search_engine, &[])
}

/// Like [`normalize_input`] but supports custom engines and keyword shortcuts (`yt query`, `w query`).
pub fn normalize_input_with(raw: &str, search_engine: &str, custom: &[SearchEngine]) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "oxide://home".to_string();
    }

    let lower = trimmed.to_ascii_lowercase();

    // Internal oxide:// pages (case-insensitive normalization)
    if lower.starts_with("oxide://") {
        let rest = lower[8..].trim_matches('/');
        if rest.is_empty() {
            return "oxide://home".to_string();
        }
        let page = rest.split(['/', '?', '#']).next().unwrap_or("");
        if INTERNAL_PAGES.contains(&page) {
            return format!("oxide://{rest}");
        }
        return format!("oxide://{rest}");
    }

    // Internal localhost alias
    if lower.starts_with("http://oxide.localhost") || lower.starts_with("https://oxide.localhost") {
        return to_display_url(trimmed);
    }

    // Explicit schemes
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("about:")
        || lower.starts_with("view-source:")
    {
        return trimmed.to_string();
    }

    // Localhost or IP address (e.g. localhost:3000, 127.0.0.1:8080)
    if lower.starts_with("localhost")
        || lower.starts_with("127.0.0.1")
        || lower.starts_with("[::1]")
    {
        return format!("http://{trimmed}");
    }

    // Keyword shortcuts ("yt cats")
    if let Some(url) = resolve_keyword_search(trimmed, custom) {
        return url;
    }

    // Looks like a domain name (contains a dot, no spaces)
    if !trimmed.contains(' ') && trimmed.contains('.') {
        let host_part = trimmed.split('/').next().unwrap_or("");
        if host_part.len() >= 3 && !host_part.starts_with('.') && !host_part.ends_with('.') {
            return format!("https://{trimmed}");
        }
    }

    // Otherwise treat as a search query
    search_url(search_engine, trimmed, custom)
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

/// Extracts a short fallback title from a URL before the page title loads.
pub fn fallback_title(url: &str) -> String {
    let display = to_display_url(url);
    if let Some(rest) = display.strip_prefix("oxide://") {
        let page = rest.split(['/', '?', '#']).next().unwrap_or("home");
        return match page {
            "" | "home" => "Yeni Sekme",
            "history" => "Geçmiş",
            "bookmarks" => "Yer İmleri",
            "settings" => "Ayarlar",
            "downloads" => "İndirmeler",
            "shortcuts" => "Kısayollar",
            "performance" => "Performans",
            "about" => "Oxide Hakkında",
            "clear-data" => "Tarama Verilerini Temizle",
            "reading-list" => "Okuma Listesi",
            "notes" => "Notlar",
            "tasks" => "Görev Yöneticisi",
            "core" | "gx-control" => "Oxide Core",
            "discover" | "gx-corner" => "Keşfet",
            "passwords" => "Şifre Kasası",
            _ => "Yeni Sekme",
        }
        .to_string();
    }

    let host = extract_host(&display);
    if !host.is_empty() {
        return host.trim_start_matches("www.").to_string();
    }

    display
        .split("://")
        .nth(1)
        .unwrap_or(&display)
        .split('/')
        .next()
        .unwrap_or("Yeni Sekme")
        .trim_start_matches("www.")
        .to_string()
}

/// Safe arithmetic evaluator for omnibox quick-calc (`+ - * / % ^ ( )`, decimals, optional leading `=`).
/// Requires at least one operator unless prefixed with `=` so plain numbers/years are ignored.
pub fn eval_quick_calc(expr: &str) -> Option<String> {
    let trimmed = expr.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return None;
    }
    let (explicit_eq, body) = match trimmed.strip_prefix('=') {
        Some(rest) => (true, rest.trim()),
        None => (false, trimmed),
    };
    if body.is_empty() {
        return None;
    }
    if !body.bytes().all(|b| {
        b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'*' | b'/' | b'%' | b'^' | b'(' | b')' | b'.' | b' ' | b'\t')
    }) {
        return None;
    }
    let has_op = body.bytes().any(|b| matches!(b, b'+' | b'-' | b'*' | b'/' | b'%' | b'^'));
    if !explicit_eq && !has_op {
        return None;
    }

    struct Parser<'a> {
        b: &'a [u8],
        pos: usize,
        depth: usize,
    }
    impl<'a> Parser<'a> {
        fn skip_ws(&mut self) {
            while self.pos < self.b.len() && matches!(self.b[self.pos], b' ' | b'\t') {
                self.pos += 1;
            }
        }
        fn peek(&mut self) -> Option<u8> {
            self.skip_ws();
            self.b.get(self.pos).copied()
        }
        fn parse_add(&mut self) -> Option<f64> {
            let mut left = self.parse_mul()?;
            loop {
                match self.peek() {
                    Some(b'+') => {
                        self.pos += 1;
                        left += self.parse_mul()?;
                    }
                    Some(b'-') => {
                        self.pos += 1;
                        left -= self.parse_mul()?;
                    }
                    _ => break,
                }
            }
            Some(left)
        }
        fn parse_mul(&mut self) -> Option<f64> {
            let mut left = self.parse_pow()?;
            loop {
                match self.peek() {
                    Some(b'*') => {
                        self.pos += 1;
                        left *= self.parse_pow()?;
                    }
                    Some(b'/') => {
                        self.pos += 1;
                        let r = self.parse_pow()?;
                        if r == 0.0 {
                            return None;
                        }
                        left /= r;
                    }
                    Some(b'%') => {
                        self.pos += 1;
                        let r = self.parse_pow()?;
                        if r == 0.0 {
                            return None;
                        }
                        left %= r;
                    }
                    _ => break,
                }
            }
            Some(left)
        }
        fn parse_pow(&mut self) -> Option<f64> {
            let base = self.parse_unary()?;
            if self.peek() == Some(b'^') {
                self.pos += 1;
                let exp = self.parse_pow()?;
                let v = base.powf(exp);
                if !v.is_finite() {
                    return None;
                }
                Some(v)
            } else {
                Some(base)
            }
        }
        fn parse_unary(&mut self) -> Option<f64> {
            match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    self.parse_unary()
                }
                Some(b'-') => {
                    self.pos += 1;
                    Some(-self.parse_unary()?)
                }
                _ => self.parse_primary(),
            }
        }
        fn parse_primary(&mut self) -> Option<f64> {
            self.skip_ws();
            if self.pos >= self.b.len() {
                return None;
            }
            if self.b[self.pos] == b'(' {
                if self.depth >= 32 {
                    return None;
                }
                self.depth += 1;
                self.pos += 1;
                let v = self.parse_add()?;
                if self.peek() != Some(b')') {
                    return None;
                }
                self.pos += 1;
                self.depth -= 1;
                return Some(v);
            }
            let start = self.pos;
            let mut seen_dot = false;
            let mut seen_digit = false;
            while self.pos < self.b.len() {
                let c = self.b[self.pos];
                if c.is_ascii_digit() {
                    seen_digit = true;
                    self.pos += 1;
                } else if c == b'.' && !seen_dot {
                    seen_dot = true;
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if !seen_digit {
                return None;
            }
            std::str::from_utf8(&self.b[start..self.pos]).ok()?.parse::<f64>().ok()
        }
    }

    let mut p = Parser { b: body.as_bytes(), pos: 0, depth: 0 };
    let val = p.parse_add()?;
    if p.peek().is_some() || !val.is_finite() {
        return None;
    }
    let val = if val.abs() < 1e-12 { 0.0 } else { val };
    if (val - val.round()).abs() < 1e-10 && val.abs() < 1e15 {
        Some(format!("{}", val.round() as i64))
    } else {
        let s = format!("{val:.10}");
        let trimmed_s = s.trim_end_matches('0').trim_end_matches('.');
        Some(trimmed_s.to_string())
    }
}

/// Instant omnibox unit converter, e.g. `100 km to mi`, `30 c to f`, `2 gb to mb`, `75 kg lb`.
pub fn eval_unit_convert(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.len() > 96 {
        return None;
    }

    // Extract leading number (supporting optional sign and comma/dot decimal)
    let mut num_end = 0;
    let bytes = trimmed.as_bytes();
    while num_end < bytes.len()
        && (bytes[num_end].is_ascii_digit()
            || matches!(bytes[num_end], b'.' | b',' | b'-' | b'+'))
    {
        num_end += 1;
    }
    if num_end == 0 {
        return None;
    }
    let val_str = trimmed[..num_end].replace(',', ".");
    let value: f64 = val_str.parse().ok()?;
    if !value.is_finite() {
        return None;
    }

    let rest = trimmed[num_end..].trim().to_ascii_lowercase();
    if rest.is_empty() {
        return None;
    }
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    let (from_u, to_u) = match tokens.as_slice() {
        [a, sep, b] if matches!(*sep, "to" | "in" | "->" | "=" | "=>" | "kaç" | "kac") => {
            (*a, *b)
        }
        [a, b] => (*a, *b),
        _ => return None,
    };

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Kind {
        Len,
        Mass,
        Data,
        Vol,
        Time,
        Speed,
        Temp,
    }

    fn parse_unit(u: &str) -> Option<(Kind, f64, &'static str)> {
        let clean = u.trim_matches(|c: char| c == '°');
        match clean {
            // Length (base: meter)
            "mm" => Some((Kind::Len, 0.001, "mm")),
            "cm" => Some((Kind::Len, 0.01, "cm")),
            "m" | "meter" | "metre" => Some((Kind::Len, 1.0, "m")),
            "km" => Some((Kind::Len, 1000.0, "km")),
            "in" | "inch" | "inches" => Some((Kind::Len, 0.0254, "in")),
            "ft" | "feet" | "foot" => Some((Kind::Len, 0.3048, "ft")),
            "yd" | "yard" => Some((Kind::Len, 0.9144, "yd")),
            "mi" | "mil" | "mile" | "miles" => Some((Kind::Len, 1609.344, "mi")),
            // Mass (base: gram)
            "mg" => Some((Kind::Mass, 0.001, "mg")),
            "g" | "gr" | "gram" => Some((Kind::Mass, 1.0, "g")),
            "kg" => Some((Kind::Mass, 1000.0, "kg")),
            "t" | "ton" => Some((Kind::Mass, 1_000_000.0, "ton")),
            "oz" | "ounce" => Some((Kind::Mass, 28.349523125, "oz")),
            "lb" | "lbs" | "pound" => Some((Kind::Mass, 453.59237, "lb")),
            // Data (base: byte, binary 1024)
            "b" | "byte" | "bytes" => Some((Kind::Data, 1.0, "B")),
            "kb" => Some((Kind::Data, 1024.0, "KB")),
            "mb" => Some((Kind::Data, 1024.0 * 1024.0, "MB")),
            "gb" => Some((Kind::Data, 1024.0 * 1024.0 * 1024.0, "GB")),
            "tb" => Some((Kind::Data, 1024.0 * 1024.0 * 1024.0 * 1024.0, "TB")),
            // Volume (base: liter)
            "ml" => Some((Kind::Vol, 0.001, "mL")),
            "l" | "lt" | "liter" | "litre" => Some((Kind::Vol, 1.0, "L")),
            "gal" | "gallon" => Some((Kind::Vol, 3.785411784, "gal")),
            "cup" | "cups" => Some((Kind::Vol, 0.2365882365, "cup")),
            // Time (base: second)
            "ms" => Some((Kind::Time, 0.001, "ms")),
            "s" | "sn" | "sec" | "second" | "saniye" => Some((Kind::Time, 1.0, "sn")),
            "min" | "dk" | "minute" | "dakika" => Some((Kind::Time, 60.0, "dk")),
            "h" | "hr" | "hour" | "saat" => Some((Kind::Time, 3600.0, "saat")),
            "d" | "day" | "gun" | "gün" => Some((Kind::Time, 86400.0, "gün")),
            // Speed (base: m/s)
            "m/s" => Some((Kind::Speed, 1.0, "m/s")),
            "kmh" | "km/h" | "kph" => Some((Kind::Speed, 1.0 / 3.6, "km/h")),
            "mph" => Some((Kind::Speed, 0.44704, "mph")),
            "kt" | "knot" | "knots" => Some((Kind::Speed, 0.514444, "knot")),
            // Temperature (factor encodes unit id: 0=C, 1=F, 2=K)
            "c" | "celsius" | "celcius" => Some((Kind::Temp, 0.0, "°C")),
            "f" | "fahrenheit" => Some((Kind::Temp, 1.0, "°F")),
            "k" | "kelvin" => Some((Kind::Temp, 2.0, "K")),
            _ => None,
        }
    }

    let (k1, f1, lbl1) = parse_unit(from_u)?;
    let (k2, f2, lbl2) = parse_unit(to_u)?;
    if k1 != k2 || lbl1 == lbl2 {
        return None;
    }

    let out = if k1 == Kind::Temp {
        let c = match f1 as i32 {
            0 => value,
            1 => (value - 32.0) * 5.0 / 9.0,
            _ => value - 273.15,
        };
        match f2 as i32 {
            0 => c,
            1 => c * 9.0 / 5.0 + 32.0,
            _ => c + 273.15,
        }
    } else {
        (value * f1) / f2
    };

    if !out.is_finite() {
        return None;
    }
    let out = if out.abs() < 1e-12 { 0.0 } else { out };
    let formatted = if (out - out.round()).abs() < 1e-9 && out.abs() < 1e15 {
        format!("{}", out.round() as i64)
    } else {
        let s = format!("{out:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    Some(format!("{formatted} {lbl2}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_webview_url_internal_pages() {
        assert_eq!(to_webview_url(""), "http://oxide.localhost/home");
        assert_eq!(to_webview_url("   "), "http://oxide.localhost/home");
        assert_eq!(to_webview_url("oxide://"), "http://oxide.localhost/home");
        assert_eq!(to_webview_url("oxide:///"), "http://oxide.localhost/home");
        assert_eq!(to_webview_url("oxide://home"), "http://oxide.localhost/home");
        assert_eq!(to_webview_url("oxide://history"), "http://oxide.localhost/history");
        assert_eq!(to_webview_url("oxide://bookmarks"), "http://oxide.localhost/bookmarks");
        assert_eq!(to_webview_url("oxide://settings"), "http://oxide.localhost/settings");
        assert_eq!(to_webview_url("oxide://downloads"), "http://oxide.localhost/downloads");
        assert_eq!(to_webview_url("oxide://shortcuts"), "http://oxide.localhost/shortcuts");
        assert_eq!(to_webview_url("oxide://performance"), "http://oxide.localhost/performance");
        assert_eq!(
            to_webview_url("https://example.com/path"),
            "https://example.com/path"
        );
    }

    #[test]
    fn test_to_display_url_roundtrip() {
        assert_eq!(to_display_url("http://oxide.localhost"), "oxide://home");
        assert_eq!(to_display_url("http://oxide.localhost/"), "oxide://home");
        assert_eq!(to_display_url("http://oxide.localhost/home"), "oxide://home");
        assert_eq!(to_display_url("http://oxide.localhost/settings"), "oxide://settings");
        assert_eq!(to_display_url("http://oxide.localhost/downloads"), "oxide://downloads");
        assert_eq!(to_display_url("https://oxide.localhost/performance"), "oxide://performance");
        assert_eq!(to_display_url("https://github.com/rust-lang"), "https://github.com/rust-lang");

        for page in INTERNAL_PAGES {
            let internal = format!("oxide://{page}");
            let webview = to_webview_url(&internal);
            assert_eq!(webview, format!("http://oxide.localhost/{page}"));
            assert_eq!(to_display_url(&webview), internal);
        }
    }

    #[test]
    fn test_normalize_input_internal_and_web() {
        assert_eq!(normalize_input("", "google"), "oxide://home");
        assert_eq!(normalize_input("   ", "google"), "oxide://home");
        for page in INTERNAL_PAGES {
            let input = format!("oxide://{page}");
            assert_eq!(normalize_input(&input, "google"), input);
            assert_eq!(normalize_input(&input.to_uppercase(), "google"), input);
        }
        assert_eq!(normalize_input("http://oxide.localhost/history", "google"), "oxide://history");
        assert_eq!(normalize_input("example.com", "google"), "https://example.com");
        assert_eq!(normalize_input("localhost:3000", "google"), "http://localhost:3000");
        assert_eq!(normalize_input("127.0.0.1:8080/test", "google"), "http://127.0.0.1:8080/test");
        assert_eq!(
            normalize_input("rust programming", "duckduckgo"),
            "https://duckduckgo.com/?q=rust+programming"
        );
        assert_eq!(
            normalize_input("oxide browser", "bing"),
            "https://www.bing.com/search?q=oxide+browser"
        );
        assert_eq!(
            normalize_input("oxide browser", "brave"),
            "https://search.brave.com/search?q=oxide+browser"
        );
        assert_eq!(
            normalize_input("oxide browser", "google"),
            "https://www.google.com/search?q=oxide+browser"
        );
    }

    #[test]
    fn test_keyword_and_custom_engines() {
        assert_eq!(
            normalize_input("yt rust cats", "google"),
            "https://www.youtube.com/results?search_query=rust+cats"
        );
        assert_eq!(
            normalize_input("w Ankara", "google"),
            "https://en.wikipedia.org/w/index.php?search=Ankara"
        );
        // keyword alone is a normal search
        assert_eq!(normalize_input("yt", "google"), "https://www.google.com/search?q=yt");
        let custom = vec![SearchEngine {
            name: "mine".into(),
            keyword: "m".into(),
            url_template: "https://example.org/?s=%s".into(),
        }];
        assert_eq!(
            normalize_input_with("m hello world", "google", &custom),
            "https://example.org/?s=hello+world"
        );
        assert_eq!(
            normalize_input_with("hello world", "mine", &custom),
            "https://example.org/?s=hello+world"
        );
        assert_eq!(
            normalize_input_with("hello", "unknown", &custom),
            "https://www.google.com/search?q=hello"
        );
    }

    #[test]
    fn test_extract_host() {
        assert_eq!(extract_host("https://www.Example.com:8080/path?q=1#top"), "www.example.com");
        assert_eq!(extract_host("http://localhost:3000/api"), "localhost");
        assert_eq!(extract_host("https://user:pass@sub.domain.org/page"), "sub.domain.org");
        assert_eq!(extract_host("http://[::1]:8080/test"), "[::1]");
        assert_eq!(extract_host("oxide://settings"), "");
        assert_eq!(extract_host("about:blank"), "");
        assert_eq!(extract_host("file:///C:/test.html"), "");
        assert_eq!(extract_host(""), "");
    }

    #[test]
    fn test_view_source_scheme() {
        assert_eq!(
            normalize_input("view-source:https://example.com", "google"),
            "view-source:https://example.com"
        );
        assert_eq!(
            normalize_input("VIEW-SOURCE:https://example.com/page?a=1", "google"),
            "VIEW-SOURCE:https://example.com/page?a=1"
        );
        assert_eq!(
            normalize_input("view-source:http://localhost:3000/", "google"),
            "view-source:http://localhost:3000/"
        );
    }

    #[test]
    fn test_eval_quick_calc() {
        assert_eq!(eval_quick_calc("2 + 3 * 4").as_deref(), Some("14"));
        assert_eq!(eval_quick_calc("(2 + 3) * 4").as_deref(), Some("20"));
        assert_eq!(eval_quick_calc("2^3^2").as_deref(), Some("512"));
        assert_eq!(eval_quick_calc("10 % 3").as_deref(), Some("1"));
        assert_eq!(eval_quick_calc("7 / 2").as_deref(), Some("3.5"));
        assert_eq!(eval_quick_calc("= 42").as_deref(), Some("42"));
        assert_eq!(eval_quick_calc("-5 + 2.5").as_deref(), Some("-2.5"));
        assert_eq!(eval_quick_calc("2026"), None);
        assert_eq!(eval_quick_calc("1 / 0"), None);
        assert_eq!(eval_quick_calc("10 % 0"), None);
        assert_eq!(eval_quick_calc("https://example.com"), None);
        assert_eq!(eval_quick_calc("(1 + 2"), None);
    }

    #[test]
    fn test_eval_unit_convert() {
        assert_eq!(eval_unit_convert("100 km to mi").as_deref(), Some("62.1371 mi"));
        assert_eq!(eval_unit_convert("30 c to f").as_deref(), Some("86 °F"));
        assert_eq!(eval_unit_convert("32 f to c").as_deref(), Some("0 °C"));
        assert_eq!(eval_unit_convert("2 gb to mb").as_deref(), Some("2048 MB"));
        assert_eq!(eval_unit_convert("2 saat dk").as_deref(), Some("120 dk"));
        assert_eq!(eval_unit_convert("100 km to kg"), None);
        assert_eq!(eval_unit_convert("hello world"), None);
    }

    #[test]
    fn test_fallback_title() {
        assert_eq!(fallback_title("oxide://home"), "Yeni Sekme");
        assert_eq!(fallback_title("http://oxide.localhost/home"), "Yeni Sekme");
        assert_eq!(fallback_title("oxide://settings"), "Ayarlar");
        assert_eq!(fallback_title("oxide://passwords"), "Şifre Kasası");
        assert_eq!(fallback_title("http://oxide.localhost/downloads"), "İndirmeler");
        assert_eq!(fallback_title("oxide://performance"), "Performans");
        assert_eq!(fallback_title("https://www.github.com/rust-lang/rust"), "github.com");
    }
}
