//! Buying Pro and keeping the licence, and counting who uses this. What is asked and what the answers mean
//! is in `smooth_core::pro`. The card itself is only ever typed in the browser, on the page of the shop.
use crate::app::{App, Tick};
use crate::jobs::{Link, Msg};
use crate::state::Field;
use crate::views::topic;
use smooth_core::i18n::tr;
use smooth_core::pro::{self, Heard, Kept, Order, Stage, Status, Todo, Trouble, Usage, Verdict, OFFLINE, SHORT};
use smooth_core::{brand, store};
use smooth_platform::util::{self, thread};
use smooth_platform::{facts, web};
use std::path::PathBuf;
use std::sync::Mutex;
use windows::core::w;

/// Everyone who counts waits this long after the start, and looks this often whether a new day has begun.
const SETTLE: u64 = 10_000;
const LOOK: u64 = 6 * 3_600_000;

fn licence() -> PathBuf {
    crate::app::file("licence.json")
}
fn counted() -> PathBuf {
    crate::app::file("usage.json")
}
/// Another server, to try paying without money.
fn api(rest: &str) -> String {
    let base = std::env::var("SHELL_PRO_API").ok().filter(|a| a.starts_with("https://") && a.ends_with('/'));
    format!("{}desktop/{rest}", base.as_deref().unwrap_or(brand::API))
}
/// Copies that are only being tried are not people.
fn tested() -> bool {
    ["GITHUB_ACTIONS", "SHELL_HOME"].iter().any(|v| std::env::var_os(v).is_some())
}

fn ask(link: &Link, f: impl FnOnce() -> Heard + Send + 'static) {
    let link = link.clone();
    thread("pro", move || link.send(Msg::Pro(f())));
}
fn check(link: &Link, key: String, device: String, typed: bool) {
    ask(link, move || {
        let said = web::json(w!("POST"), &api("license/validate"), Some(&pro::key_body(&key, &device)));
        Heard::Key { said: said.map_err(|_| OFFLINE).and_then(|(code, t)| pro::verdict(code, &t)), key, typed }
    });
}

/// Once a day: that it is used and on what kind of PC. And once, when that was switched off: that it is to be forgotten.
fn count(shared: bool, unlocked: bool, today: smooth_core::date::Date) {
    static ONE: Mutex<()> = Mutex::new(());
    thread("usage", move || {
        let _one = ONE.lock();
        let mut u: Usage = store::load(&counted());
        let was = u.clone();
        let todo = u.due(shared, today);
        if todo == Todo::Send && u.id.is_empty() {
            u.id = util::random_id();
        }
        // Before anything is sent, or a number could be out there that nobody here remembers.
        if u != was && store::save(&counted(), &u).is_err() {
            return;
        }
        let ok = |r: windows::core::Result<(u32, String)>| r.is_ok_and(|(code, _)| (200..300).contains(&code));
        match todo {
            Todo::Nothing => {}
            Todo::Send => {
                let body = pro::usage_body(&u.id, &facts::read(), unlocked);
                if ok(web::json(w!("POST"), &api(&format!("{}/usage", brand::PRODUCT)), Some(&body))) {
                    u.last = today.key();
                    let _ = store::save(&counted(), &u);
                }
            }
            Todo::Forget => {
                if ok(web::json(w!("DELETE"), &api(&format!("{}/usage/{}", brand::PRODUCT, u.id)), None)) {
                    let _ = std::fs::remove_file(counted());
                }
            }
        }
    });
}

impl App {
    /// What was bought is known before the first thing is painted.
    pub fn pro_load(&mut self) {
        let now = util::now();
        let p = &mut self.st.pro;
        p.kept = store::load::<Kept>(&licence());
        p.kept.tidy(now);
        p.open = !pro::on() || p.kept.active(now);
    }
    /// Once everything else is there.
    pub fn pro_start(&mut self) {
        if !pro::on() || self.run.hands_off {
            return;
        }
        self.check_licence();
        if !self.st.pro.kept.orders.is_empty() {
            self.after(Tick::Orders, 0);
        }
        self.after(Tick::Usage, SETTLE);
    }
    /// Renewed, returned or taken to too many PCs: only the server knows.
    pub fn check_licence(&mut self) {
        let k = &self.st.pro.kept;
        if !pro::on() || self.run.hands_off || k.key.is_empty() {
            return;
        }
        check(&self.link, k.key.clone(), k.device.clone(), false);
    }
    pub fn count_usage(&mut self) {
        if !pro::on() || tested() || self.run.hands_off {
            return;
        }
        self.later(Tick::Usage, LOOK);
        // Nobody is counted before they have read that they are.
        if self.st.cfg.general.welcomed {
            count(self.st.cfg.general.share_usage, self.st.pro.kept.active(util::now()), self.st.today());
        }
    }
    /// Every minute, and after everything that could have changed it.
    pub fn look_at_licence(&mut self) {
        let open = !pro::on() || self.st.pro.kept.active(util::now());
        if open == self.st.pro.open {
            return;
        }
        self.st.pro.open = open;
        self.dirty |= topic::VIEW;
        self.repaint();
        if !open {
            // It may have been renewed in the meantime.
            self.check_licence();
        }
    }
    fn repaint(&mut self) {
        self.look();
        self.after(Tick::Restyle, 25);
    }
    /// A new day has begun.
    pub fn pro_day(&mut self) {
        if self.st.pro.open && self.st.cfg.look.turns {
            self.repaint();
        }
        self.check_licence();
    }
    fn keep_licence(&mut self) {
        let _ = store::save(&licence(), &self.st.pro.kept);
    }
    fn device(&mut self) -> String {
        if self.st.pro.kept.device.is_empty() {
            self.st.pro.kept.device = util::random_id();
            self.keep_licence();
        }
        self.st.pro.kept.device.clone()
    }
    fn pro_stage(&mut self, s: Stage) {
        self.st.pro.stage = s;
        self.dirty |= topic::VIEW;
    }

    pub fn load_plans(&mut self) {
        let p = &self.st.pro;
        if !pro::on() || self.run.hands_off || !p.plans.is_empty() || p.stage == Stage::Loading {
            return;
        }
        // Somebody may be paying at the moment, and that is the more important thing to say.
        if matches!(p.stage, Stage::Rest | Stage::Failed(_)) {
            self.pro_stage(Stage::Loading);
        }
        ask(&self.link, || Heard::Plans(web::json(w!("GET"), &api(&format!("{}/plans", brand::PRODUCT)), None).map_err(|_| OFFLINE).and_then(|(code, t)| pro::plans(code, &t))));
    }
    /// Opens the page to pay on.
    pub fn buy(&mut self, plan: String) {
        if !pro::on() || matches!(self.st.pro.stage, Stage::Opening | Stage::Checking) {
            return;
        }
        let device = self.device();
        let shared = self.st.cfg.general.share_usage;
        self.pro_stage(Stage::Opening);
        ask(&self.link, move || {
            let u: Usage = store::load(&counted());
            let body = pro::order_body(&plan, &device, u.known(shared));
            let said = web::json(w!("POST"), &api(&format!("{}/orders", brand::PRODUCT)), Some(&body));
            Heard::Opened(said.map_err(|_| OFFLINE).and_then(|(code, t)| pro::opened(code, &t, &plan, util::now())))
        });
    }
    pub fn submit_licence(&mut self, text: &str) {
        if !pro::on() || self.st.pro.stage == Stage::Checking {
            return;
        }
        let Some(key) = pro::typed(text) else { return self.pro_stage(Stage::Failed(SHORT)) };
        let device = self.device();
        self.pro_stage(Stage::Checking);
        check(&self.link, key, device, true);
    }
    /// Has anything been paid? The next time is set by the answer, so a slow network is not asked twice at once.
    pub fn ask_orders(&mut self) {
        let (orders, device) = (self.st.pro.kept.orders.clone(), self.device());
        for Order { id, .. } in orders {
            let device = device.clone();
            ask(&self.link, move || {
                let said = web::json(w!("GET"), &api(&format!("orders/{id}?deviceId={device}")), None);
                let status = said.map_or(Status::Waiting, |(code, t)| pro::status(code, &t));
                Heard::Order(id, status)
            });
        }
    }

    pub fn heard(&mut self, h: Heard) {
        let now = util::now();
        match h {
            Heard::Plans(r) => {
                let waited = self.st.pro.stage == Stage::Loading;
                let stage = match r {
                    Ok(p) => {
                        self.st.pro.plans = p;
                        Stage::Rest
                    }
                    Err(t) => Stage::Failed(t),
                };
                if waited {
                    self.st.pro.stage = stage;
                }
                self.dirty |= topic::VIEW;
            }
            Heard::Opened(Ok((order, page))) => {
                self.st.pro.kept.begin(order);
                self.keep_licence();
                self.pro_stage(Stage::Waiting);
                self.later(Tick::Orders, 3000);
                // The settings stay open: they say what happens next.
                self.expect();
                let tools = self.st.cfg.tools.clone();
                thread("open", move || crate::acts::launch(&tools, &page));
            }
            Heard::Opened(Err(t)) => self.pro_stage(Stage::Failed(t)),
            Heard::Order(id, status) => self.order(&id, status, now),
            Heard::Key { key, typed: false, said } => {
                // Another one may have been typed since.
                if key != self.st.pro.kept.key {
                    return;
                }
                match said {
                    Ok(Verdict::Good { plan, until }) => self.unlock(&key, &plan, &until, false),
                    Ok(Verdict::Bad(why)) => {
                        self.st.pro.kept.drop_key();
                        self.keep_licence();
                        self.pro_stage(Stage::Failed(why));
                        self.look_at_licence();
                        self.say(tr("Pro has ended"), tr(why));
                    }
                    // Without a network it stays as it was.
                    Err(_) => {}
                }
            }
            Heard::Key { key, typed: true, said } => match said {
                Ok(Verdict::Good { plan, until }) => {
                    self.st.drafts.remove(&Field::Licence);
                    self.unlock(&key, &plan, &until, true);
                }
                Ok(Verdict::Bad(t)) | Err(t) => self.pro_stage(Stage::Failed(t)),
            },
        }
    }
    fn order(&mut self, id: &str, status: Status, now: i64) {
        // An answer that took long may be about one that is settled.
        if !self.st.pro.kept.orders.iter().any(|o| o.id == id) {
            return;
        }
        match status {
            Status::Waiting => {}
            Status::Paid { key, plan, until } => {
                self.st.pro.kept.end(id);
                self.unlock(&key, &plan, &until, true);
            }
            Status::Over | Status::Unknown => {
                self.st.pro.kept.end(id);
                self.keep_licence();
                if self.st.pro.stage == Stage::Waiting {
                    self.pro_stage(Stage::Failed(pro::UNPAID));
                }
            }
        }
        self.st.pro.kept.tidy(now);
        match self.st.pro.kept.ask_in(now) {
            Some(ms) => {
                self.after(Tick::Orders, ms as u64);
                if ms > 3000 && self.st.pro.stage == Stage::Waiting {
                    self.pro_stage(Stage::Rest);
                }
            }
            None if self.st.pro.stage == Stage::Waiting => self.pro_stage(Stage::Rest),
            None => {}
        }
    }
    fn unlock(&mut self, key: &str, plan: &str, until: &str, new: bool) {
        self.st.pro.kept.take(key, plan, until, util::now());
        self.keep_licence();
        if new {
            self.pro_stage(Stage::Rest);
            self.say(tr("Pro is yours"), tr("Thank you! Every skin is open now."));
        }
        self.dirty |= topic::VIEW;
        self.look_at_licence();
    }
}

/// What went wrong, in the language of the user.
pub fn trouble(t: Trouble) -> &'static str {
    tr(t)
}
