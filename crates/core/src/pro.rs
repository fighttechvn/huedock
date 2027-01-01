//! Pro: what it opens, what a licence is, and what the server that knows the licences is asked and answers.
//! Everything here works without the network; `crates/shell/src/pro.rs` does the asking.
use crate::config::Look;
use crate::date::Date;
use crate::skin::{self, Skin};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The skins that are free, next to the colours of the wallpaper.
pub const FREE: [&str; 6] = ["harbor", "lilac", "mint", "orchard", "peach", "graphite"];
/// The order of a payment is asked for often as long as somebody may be paying, then seldom, and at last given up.
const PAYING: i64 = 30 * 60;
const GIVEN_UP: i64 = 30 * 86400;
const MOST_ORDERS: usize = 10;

/// Whether this build sells anything. Without a product everything is open.
pub fn on() -> bool {
    !crate::brand::PRODUCT.is_empty() && !crate::brand::API.is_empty()
}
pub fn free(skin: &str) -> bool {
    skin.is_empty() || FREE.contains(&skin)
}
/// The skin everything is painted in. What needs Pro and has lost it becomes what a new user sees, and comes back with the licence.
pub fn skin(look: &Look, unlocked: bool, today: Date) -> Option<Skin> {
    if unlocked && look.turns {
        return Some(skin::ALL[today.days().rem_euclid(skin::ALL.len() as i64) as usize]);
    }
    match look.skin.as_str() {
        id if !unlocked && !free(id) => skin::find(crate::brand::SKIN).copied(),
        skin::OWN => Some(Skin::own(look.own_accent, look.own_glass)),
        id => skin::find(id).copied(),
    }
}

/// A payment that was begun in the browser. Its key is fetched as soon as it is paid, also days later.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Order {
    pub id: String,
    pub plan: String,
    /// Seconds since 1970.
    pub since: i64,
}

/// What is kept in `licence.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// A random name for this PC. It says nothing about it.
    pub device: String,
    pub key: String,
    pub plan: String,
    /// As the server wrote it. Empty: for ever.
    pub until: String,
    pub orders: Vec<Order>,
}
impl Kept {
    pub fn active(&self, now: i64) -> bool {
        !self.key.is_empty() && (self.until.is_empty() || ends(&self.until).is_some_and(|t| t > now))
    }
    /// A key that was paid for takes the place of the one there is only if it is no worse.
    pub fn take(&mut self, key: &str, plan: &str, until: &str, now: i64) {
        let longer = || until.is_empty() || !self.until.is_empty() && ends(until) >= ends(&self.until);
        if !key.is_empty() && (!self.active(now) || longer()) {
            (self.key, self.plan, self.until) = (key.into(), plan.into(), until.into());
        }
    }
    pub fn drop_key(&mut self) {
        self.key.clear();
        self.plan.clear();
        self.until.clear();
    }
    pub fn begin(&mut self, o: Order) {
        self.orders.retain(|x| x.id != o.id);
        self.orders.push(o);
        let over = self.orders.len().saturating_sub(MOST_ORDERS);
        self.orders.drain(..over);
    }
    pub fn end(&mut self, id: &str) {
        self.orders.retain(|o| o.id != id);
    }
    pub fn tidy(&mut self, now: i64) {
        self.orders.retain(|o| !o.id.is_empty() && now - o.since < GIVEN_UP);
    }
    /// In how many milliseconds the orders are asked for again.
    pub fn ask_in(&self, now: i64) -> Option<u32> {
        let newest = self.orders.iter().map(|o| o.since).max()?;
        Some(if now - newest < PAYING { 3000 } else { 10 * 60 * 1000 })
    }
    /// The day on which it ends.
    pub fn last_day(&self) -> Option<Date> {
        ends(&self.until).map(Date::of)
    }
}

/// `2027-02-01T10:11:12.5+00:00` in seconds since 1970. Without a zone it is that of Greenwich.
fn ends(s: &str) -> Option<i64> {
    let day = Date::parse(s.get(..10)?)?;
    let rest = s.get(11..).unwrap_or("");
    let n = |from: usize| rest.get(from..from + 2).and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
    let zone = rest.rfind(['+', '-']).map_or(0, |at| {
        let part = |from: usize| rest.get(at + from..at + from + 2).and_then(|t| t.parse::<i64>().ok()).unwrap_or(0);
        let away = part(1) * 3600 + part(4) * 60;
        if rest[at..].starts_with('-') {
            -away
        } else {
            away
        }
    });
    Some(day.days() * 86400 + n(0) * 3600 + n(3) * 60 + n(6) - zone)
}

/// A way to pay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub id: String,
    /// As the server calls it.
    pub label: String,
    /// In dollars, as it is shown.
    pub price: String,
    /// None: for ever.
    pub days: Option<i64>,
}

/// Why something did not work, in the words that are shown. They are translated there.
pub type Trouble = &'static str;
pub const OFFLINE: Trouble = "No internet connection. Try again when you are online.";
pub const CLOSED: Trouble = "Card payment is not available right now. Try again later.";
pub const UNPAID: Trouble = "The payment did not go through. Nothing was charged.";
pub const SHORT: Trouble = "That does not look like a licence key.";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    /// The prices.
    Loading,
    /// The page to pay on is asked for.
    Opening,
    /// It is open, and somebody may be paying.
    Waiting,
    /// A key that was typed.
    Checking,
    Failed(Trouble),
}

/// What is known while the program runs.
#[derive(Clone, Debug, Default)]
pub struct Pro {
    pub kept: Kept,
    pub plans: Vec<Plan>,
    pub stage: Stage,
    /// Everything is open. Looked at again every minute.
    pub open: bool,
}

/// What the server said, or that nobody was there.
#[derive(Clone, Debug)]
pub enum Heard {
    Plans(Result<Vec<Plan>, Trouble>),
    /// The order, and the page to pay on.
    Opened(Result<(Order, String), Trouble>),
    Order(String, Status),
    /// A key that was asked for, and whether somebody typed it just now.
    Key {
        key: String,
        typed: bool,
        said: Result<Verdict, Trouble>,
    },
}
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Waiting,
    Paid {
        key: String,
        plan: String,
        until: String,
    },
    /// It will never be paid.
    Over,
    /// The server does not know it.
    Unknown,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Good { plan: String, until: String },
    Bad(Trouble),
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_string()
}
/// `GET desktop/{product}/plans`
pub fn plans(code: u32, body: &str) -> Result<Vec<Plan>, Trouble> {
    let v: Value = serde_json::from_str(body).ok().filter(|_| code == 200).ok_or(CLOSED)?;
    if v["providers"]["polar"].as_bool() != Some(true) {
        return Err(CLOSED);
    }
    let one = |p: &Value| {
        let price = p["price"].as_f64().or_else(|| p["price"].as_str()?.parse().ok())?;
        let id = p["id"].as_str().filter(|id| !id.is_empty())?;
        Some(Plan { id: id.into(), label: text(p, "label"), price: format!("${price:.2}"), days: p["days"].as_i64() })
    };
    let all: Vec<_> = v["plans"].as_array().into_iter().flatten().filter_map(one).collect();
    if all.is_empty() {
        Err(CLOSED)
    } else {
        Ok(all)
    }
}
/// `POST desktop/{product}/orders`. The number of the statistics goes along only if there are any.
pub fn order_body(plan: &str, device: &str, install: Option<&str>) -> String {
    let mut v = json!({ "plan": plan, "deviceId": device, "platform": "windows", "provider": "polar", "source": crate::brand::TRACKING });
    if let Some(id) = install {
        v["installId"] = id.into();
    }
    v.to_string()
}
pub fn opened(code: u32, body: &str, plan: &str, now: i64) -> Result<(Order, String), Trouble> {
    let v: Value = serde_json::from_str(body).ok().filter(|_| (200..300).contains(&code)).ok_or(CLOSED)?;
    let (id, page) = (text(&v, "orderId"), text(&v, "approveUrl"));
    // It is opened in the browser, so it has to be a page.
    if !plain(&id) || !page.starts_with("https://") {
        return Err(CLOSED);
    }
    Ok((Order { id, plan: plan.into(), since: now }, page))
}
/// It becomes part of an address.
fn plain(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
}
/// `GET desktop/orders/{order}?deviceId=`
pub fn status(code: u32, body: &str) -> Status {
    let v: Value = serde_json::from_str(body).unwrap_or_default();
    match (code, v["status"].as_str()) {
        (404, _) if text(&v, "detail").to_lowercase().contains("unknown order") => Status::Unknown,
        (200, Some("paid")) if !text(&v, "licenseKey").is_empty() => Status::Paid { key: text(&v, "licenseKey"), plan: text(&v, "plan"), until: text(&v, "expiresAt") },
        (200, Some("failed" | "cancelled" | "refunded")) => Status::Over,
        _ => Status::Waiting,
    }
}
pub fn key_body(key: &str, device: &str) -> String {
    json!({ "licenseKey": key, "deviceId": device, "platform": "windows", "product": crate::brand::PRODUCT }).to_string()
}
/// `POST desktop/license/validate`. Only a plain no takes a licence away.
pub fn verdict(code: u32, body: &str) -> Result<Verdict, Trouble> {
    let v: Value = serde_json::from_str(body).map_err(|_| CLOSED)?;
    match v["valid"].as_bool().filter(|_| code == 200) {
        Some(true) => Ok(Verdict::Good { plan: text(&v, "plan"), until: text(&v, "expiresAt") }),
        Some(false) => Ok(Verdict::Bad(reason(&text(&v, "reason")))),
        None => Err(CLOSED),
    }
}
fn reason(said: &str) -> Trouble {
    let said = said.to_lowercase();
    let has = |w: &str| said.contains(w);
    if has("device") {
        "This key is already used on 3 PCs."
    } else if has("expired") {
        "This licence has expired."
    } else if has("another product") {
        "This key belongs to another app."
    } else if has("refund") || has("revoked") {
        "This licence was refunded or withdrawn."
    } else {
        "Nobody knows this key. Look for typing mistakes."
    }
}
/// What was typed, as the server wants it.
pub fn typed(s: &str) -> Option<String> {
    let key: String = s.trim().to_uppercase();
    (8..=80).contains(&key.len()).then_some(key).filter(|k| k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

/// The statistics, in `usage.json`: a random number, and the last day they were sent on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Usage {
    pub id: String,
    pub last: String,
    /// They were switched off, and the server still has to be told to forget them.
    pub forget: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Todo {
    Nothing,
    Send,
    Forget,
}
impl Usage {
    /// What is due. Once a day is enough to count who uses it.
    pub fn due(&mut self, shared: bool, today: Date) -> Todo {
        if !shared {
            self.forget = !self.id.is_empty();
            return if self.forget { Todo::Forget } else { Todo::Nothing };
        }
        // Switched on again before the server heard of it: the same number goes on.
        self.forget = false;
        if self.last == today.key() {
            Todo::Nothing
        } else {
            Todo::Send
        }
    }
    /// The number for an order, if the server has heard of it.
    pub fn known(&self, shared: bool) -> Option<&str> {
        (shared && !self.forget && !self.last.is_empty() && !self.id.is_empty()).then_some(&self.id)
    }
}
/// What kind of PC it is. Nothing in it is the name of somebody or something.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts(pub Vec<(&'static str, String)>);
/// The longest the server takes of each.
const ROOM: [(&str, usize); 18] = [
    ("channel", 20),
    ("os", 60),
    ("os_version", 60),
    ("arch", 20),
    ("language", 20),
    ("region", 20),
    ("timezone", 80),
    ("device_type", 30),
    ("maker", 80),
    ("model", 80),
    ("cpu", 100),
    ("cores", 10),
    ("ram_gb", 10),
    ("gpu", 100),
    ("screen", 20),
    ("scale", 10),
    ("monitors", 5),
    ("touch", 5),
];
pub fn usage_body(id: &str, facts: &Facts, pro: bool) -> String {
    let mut v = json!({
        "installId": id,
        "source": crate::brand::TRACKING,
        "app": crate::APP,
        "app_version": env!("CARGO_PKG_VERSION"),
        "tier": if pro { "pro" } else { "free" },
    });
    for (key, room) in ROOM {
        if let Some((_, t)) = facts.0.iter().find(|(k, _)| *k == key) {
            v[key] = t.trim().chars().take(room).collect::<String>().into();
        }
    }
    v.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: i64 = 1_800_000_000;

    #[test]
    fn what_is_free_is_there_and_the_usual_skin_is_too() {
        assert!(FREE.iter().all(|id| skin::find(id).is_some()));
        assert!(free(crate::brand::SKIN), "a new user has to see what the brand looks like");
        assert!(!free(skin::OWN));
    }
    #[test]
    fn a_skin_of_pro_waits_for_the_licence() {
        let today = Date::new(2027, 1, 1);
        let look = |id: &str| Look { skin: id.into(), ..Default::default() };
        let id = |l: &Look, open| skin(l, open, today).map(|s| s.id);
        assert_eq!((id(&look("lilac"), false), id(&look("lilac"), true)), (Some("lilac"), Some("lilac")));
        assert_eq!(id(&look("royal"), true), Some("royal"));
        assert_eq!(id(&look("royal"), false).unwrap_or(""), crate::brand::SKIN);
        assert_eq!(id(&look("own"), true), Some("own"));
        assert_eq!(id(&look(""), true), None);
        let turning = Look { turns: true, ..look("") };
        assert_eq!(id(&turning, false), None);
        let two = [0, 1].map(|d| skin(&turning, true, today.add(d)).unwrap().id);
        assert_ne!(two[0], two[1]);
    }
    #[test]
    fn a_licence_ends_when_it_says() {
        assert_eq!(ends("1970-01-02T01:02:03Z"), Some(86400 + 3723));
        assert_eq!(ends("1970-01-02T01:02:03.25+01:00"), Some(86400 + 123));
        assert_eq!(ends("1970-01-02"), Some(86400));
        assert_eq!(ends("soon"), None);
        let kept = |key: &str, until: &str| Kept { key: key.into(), until: until.into(), ..Default::default() };
        assert!(kept("A", "").active(NOW));
        assert!(kept("A", "2099-01-01T00:00:00").active(NOW));
        for no in [kept("", ""), kept("A", "2001-01-01T00:00:00"), kept("A", "nonsense")] {
            assert!(!no.active(NOW), "{no:?}");
        }
    }
    #[test]
    fn a_worse_key_does_not_replace_a_better_one() {
        let mut k = Kept::default();
        k.take("MONTH", "monthly", "2090-01-01T00:00:00", NOW);
        assert_eq!(k.key, "MONTH");
        k.take("SHORTER", "monthly", "2080-01-01T00:00:00", NOW);
        assert_eq!(k.key, "MONTH");
        k.take("EVER", "lifetime", "", NOW);
        k.take("YEAR", "yearly", "2095-01-01T00:00:00", NOW);
        assert_eq!((k.key.as_str(), k.until.as_str()), ("EVER", ""));
    }
    #[test]
    fn orders_are_remembered_for_a_while() {
        let mut k = Kept::default();
        assert_eq!(k.ask_in(NOW), None);
        for i in 0..12 {
            k.begin(Order { id: format!("o{i}"), plan: "yearly".into(), since: NOW - 40 * 86400 + i * 86400 });
        }
        assert_eq!(k.orders.len(), MOST_ORDERS);
        k.tidy(NOW);
        assert_eq!(k.orders.len(), 1);
        assert_eq!(k.ask_in(NOW), Some(600_000));
        k.begin(Order { id: "new".into(), since: NOW, ..Default::default() });
        assert_eq!(k.ask_in(NOW + 5), Some(3000));
        k.end("new");
        assert_eq!(k.orders.len(), 1);
    }
    #[test]
    fn the_server_is_understood() {
        let all =
            plans(200, r#"{"plans":[{"id":"yearly","label":"Yearly","price":14.9,"days":366},{"id":"lifetime","label":"Lifetime","price":"24.99","days":null}],"providers":{"polar":true}}"#).unwrap();
        assert_eq!(all.iter().map(|p| (p.price.as_str(), p.days)).collect::<Vec<_>>(), [("$14.90", Some(366)), ("$24.99", None)]);
        assert_eq!(plans(404, r#"{"detail":"unknown product"}"#), Err(CLOSED));
        assert_eq!(plans(200, r#"{"plans":[{"id":"a","price":1}],"providers":{"polar":false}}"#), Err(CLOSED));
        let (o, page) = opened(200, r#"{"orderId":"ab-1","approveUrl":"https://polar.sh/x"}"#, "yearly", NOW).unwrap();
        assert_eq!((o.id.as_str(), o.since, page.as_str()), ("ab-1", NOW, "https://polar.sh/x"));
        for bad in [r#"{"orderId":"a","approveUrl":"file:///c:/x"}"#, r#"{"orderId":"../a","approveUrl":"https://x"}"#, "oops"] {
            assert_eq!(opened(200, bad, "yearly", NOW), Err(CLOSED));
        }
        assert_eq!(status(200, r#"{"status":"pending"}"#), Status::Waiting);
        assert_eq!(status(200, r#"{"status":"cancelled"}"#), Status::Over);
        assert_eq!(status(404, r#"{"detail":"unknown order"}"#), Status::Unknown);
        assert_eq!(status(404, "<html>"), Status::Waiting, "a page of a broken server forgets nothing");
        assert_eq!(status(200, r#"{"status":"paid","licenseKey":"K","plan":"lifetime","expiresAt":null}"#), Status::Paid { key: "K".into(), plan: "lifetime".into(), until: String::new() });
        assert_eq!(verdict(200, r#"{"valid":true,"plan":"lifetime","expiresAt":null}"#), Ok(Verdict::Good { plan: "lifetime".into(), until: String::new() }));
        assert!(matches!(verdict(200, r#"{"valid":false,"reason":"device limit reached"}"#), Ok(Verdict::Bad(t)) if t.contains("3 PCs")));
        assert!(verdict(500, r#"{"valid":false}"#).is_err(), "a server in trouble takes nothing away");
    }
    #[test]
    fn keys_are_typed_in_any_case() {
        assert_eq!(typed(" abcd-1234-efgh ").as_deref(), Some("ABCD-1234-EFGH"));
        for no in ["", "abc", "what is this?"] {
            assert_eq!(typed(no), None);
        }
    }
    #[test]
    fn statistics_are_sent_once_a_day_and_forgotten_when_switched_off() {
        let (today, mut u) = (Date::new(2027, 1, 1), Usage::default());
        assert_eq!(u.due(false, today), Todo::Nothing);
        assert_eq!(u.due(true, today), Todo::Send);
        assert_eq!(u.known(true), None, "the server has not heard of it yet");
        (u.id, u.last) = ("a".into(), today.key());
        assert_eq!(u.due(true, today), Todo::Nothing);
        assert_eq!((u.known(true), u.known(false)), (Some("a"), None));
        assert_eq!(u.due(true, today.add(1)), Todo::Send);
        assert_eq!(u.due(false, today), Todo::Forget);
        assert_eq!(u.due(true, today), Todo::Nothing, "switched on again");
    }
    #[test]
    fn only_what_is_listed_is_told() {
        let facts = Facts(vec![("os", "Windows 11 Pro".into()), ("user", "me".into()), ("monitors", "1234567".into())]);
        let v: Value = serde_json::from_str(&usage_body("ab", &facts, true)).unwrap();
        assert_eq!((v["os"].as_str(), v["tier"].as_str(), v["monitors"].as_str()), (Some("Windows 11 Pro"), Some("pro"), Some("12345")));
        assert!(v.get("user").is_none());
        assert_eq!(v["source"], crate::brand::TRACKING);
        let order: Value = serde_json::from_str(&order_body("yearly", "D", None)).unwrap();
        assert!(order.get("installId").is_none());
    }
}
