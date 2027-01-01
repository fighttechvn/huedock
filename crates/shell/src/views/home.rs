//! The pill's main panel: music, timer, things kept, the day. It is laid out in one of two ways, and a brand chooses which.
use super::bar::{greeting, music_color};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::brand;
use smooth_core::date::{countdown, minutes, part, Part};
use smooth_core::i18n::{capital, pair, tr, weekday_short};
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};

/// The panel in one column.
const W: f32 = 440.0;
const PAD: f32 = 18.0;
const GAP: f32 = 10.0;
/// The two columns of the board, and what is between them.
const LEFT: f32 = 420.0;
const RIGHT: f32 = 372.0;
const BETWEEN: f32 = 14.0;
const MEDIA: f32 = 116.0;
const TIMER: f32 = 52.0;
/// The clock on top, and how low it gets on a low screen.
const HERO: f32 = 132.0;
const HERO_LOW: f32 = 84.0;
const HEAD: f32 = 112.0;
const HEAD_LOW: f32 = 54.0;
/// The list under the tabs, with three notifications in it, and with six.
const LIST: f32 = 186.0;
const LIST_MOST: f32 = 406.0;
/// Shorter than this a list is of no use.
const SHORT: f32 = 120.0;
/// A row in the list of the day, and how many of them show at once.
const EVENT: f32 = 40.0;
const EVENTS: usize = 4;

fn tabs(st: &State) -> Vec<Tab> {
    let h = &st.cfg.home;
    [(h.stash, Tab::Stash), (h.todo, Tab::Todo), (h.notifications, Tab::Notes)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
}
fn has_lyrics(st: &State) -> bool {
    st.cfg.pill.lyrics && st.music().is_some()
}
/// The tab on show; the chosen one may have been switched off.
fn tab(st: &State) -> Option<Tab> {
    // The words have their button where the song is.
    if st.tab == Tab::Lyrics && has_lyrics(st) {
        return Some(Tab::Lyrics);
    }
    let t = tabs(st);
    t.iter().copied().find(|x| *x == st.tab).or(t.first().copied())
}
fn weeks(st: &State) -> usize {
    if !st.month {
        return 1;
    }
    let (first, len) = st.month_of(st.day);
    let start = first.week_start(st.first_day());
    ((first.days() - start.days() + len) as usize).div_ceil(7)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// Two columns: the clock, the music and the lists beside the whole month.
    Board,
    /// One column: the clock, the day, and the lists at the foot with their tabs below them.
    Journal,
}
/// The shapes of the journal: round days and a round cover.
fn round() -> bool {
    brand::HOME == "journal"
}
/// A screen too narrow for two columns gets the one.
fn look(st: &State, ctx: Ctx) -> Look {
    if brand::HOME == "board" && board_width(st) + 24.0 <= ctx.w {
        Look::Board
    } else {
        Look::Journal
    }
}
/// Whether the panel always shows the whole month.
pub fn whole_month(st: &State, ctx: Ctx) -> bool {
    look(st, ctx) == Look::Board
}

/// The calendar without the list of the day.
fn leaf(weeks: usize) -> f32 {
    34.0 + 22.0 + weeks as f32 * 40.0 + 8.0 + 8.0 + 40.0
}

fn board_width(st: &State) -> f32 {
    PAD * 2.0 + LEFT + if st.cfg.home.calendar { BETWEEN + RIGHT } else { 0.0 }
}
/// What the board has room for. Both columns are as tall as the taller one needs, and the lists take what is left.
struct Board {
    hero: f32,
    list: Option<f32>,
    /// The air in the card of the calendar.
    air: f32,
    /// Without the edge around it.
    tall: f32,
}
fn board(st: &State, ctx: Ctx) -> Board {
    let h = &st.cfg.home;
    let room = crate::layout::room(st, ctx).min(ctx.h - 24.0) - PAD * 2.0;
    let mut rest = 0.0;
    if h.media && st.track.is_some() {
        rest += GAP + MEDIA;
    }
    if h.timer {
        rest += GAP + TIMER;
    }
    let lists = tab(st).is_some();
    if lists {
        rest += GAP + if tabs(st).len() > 1 { 36.0 + GAP } else { 0.0 };
    }
    let left = |hero: f32, list: f32| hero + rest + if lists { list } else { 0.0 };
    let events = st.agenda(st.day).len().clamp(1, EVENTS);
    let air = if 24.0 + leaf(WEEKS) + EVENT <= room { 12.0 } else { 0.0 };
    let right = |events: usize| if h.calendar { air * 2.0 + leaf(WEEKS) + events as f32 * EVENT } else { 0.0 };
    let hero = if left(HERO, SHORT) <= room { HERO } else { HERO_LOW };
    let least = left(hero, LIST).max(right(1)).min(room);
    // More than that leaves the bar free, and a little air above the panel.
    let wanted = left(hero, needs(st).clamp(LIST, LIST_MOST)).max(right(events));
    let tall = wanted.min(room - crate::layout::strip(st) - 16.0).max(least);
    let spare = tall - left(hero, 0.0);
    Board { hero: if lists { hero } else { hero + spare }, list: lists.then_some(spare.max(0.0)), air, tall }
}

/// What the journal has room for.
struct Journal {
    head: f32,
    media: bool,
    timer: bool,
    /// How tall the list above the tabs is.
    list: Option<f32>,
    events: usize,
}
impl Journal {
    fn height(&self, st: &State, weeks: usize) -> f32 {
        let mut y = PAD + self.head + PAD;
        if st.cfg.home.calendar {
            y += if self.head > 0.0 { GAP } else { 0.0 } + leaf(weeks) + self.events as f32 * EVENT;
        }
        if self.media {
            y += GAP + MEDIA;
        }
        if self.timer {
            y += GAP + TIMER;
        }
        if let Some(list) = self.list {
            // A single list needs no switch below it.
            y += GAP + list + if tabs(st).len() > 1 { GAP + TABS } else { 0.0 };
        }
        y
    }
}
const TABS: f32 = 44.0;
/// On a low screen the clock gets smaller and the day shows fewer events. The whole month then takes the place of what is
/// below it, which is back when it is closed.
fn journal(st: &State, ctx: Ctx) -> Journal {
    let (h, room) = (&st.cfg.home, crate::layout::room(st, ctx));
    let mut p = Journal { head: HEAD, media: h.media && st.track.is_some(), timer: h.timer, list: tab(st).map(|_| SHORT), events: 1 };
    let whole = h.calendar && st.month;
    // As for the longest month, so that nothing comes and goes from one to the next.
    let most_weeks = if whole { WEEKS } else { 1 };
    let low = |p: &Journal| p.height(st, most_weeks) > room;
    if low(&p) {
        p.head = HEAD_LOW;
    }
    if whole && low(&p) {
        p.list = None;
    }
    if low(&p) {
        p.timer = false;
    }
    if low(&p) {
        p.media = false;
    }
    // The bar has a clock as well.
    if whole && low(&p) {
        p.head = 0.0;
    }
    let weeks = weeks(st);
    let more = ((room - p.height(st, weeks)) / EVENT).max(0.0) as usize;
    p.events = st.agenda(st.day).len().min(EVENTS).min(1 + more).max(1);
    let most = SHORT + room - p.height(st, weeks);
    // A longer list leaves the bar free, and a little air above the panel.
    let roomy = needs(st).min(LIST_MOST).min(most - crate::layout::strip(st) - 16.0);
    p.list = p.list.map(|_| most.min(LIST).max(roomy).max(SHORT));
    p
}
/// How tall the list has to be for all that waits there. The same for every tab, so that they stay where they are when
/// another one is chosen. What was copied is always a lot, and has a window of its own.
fn needs(st: &State) -> f32 {
    tabs(st).into_iter().map(|t| if t == Tab::Stash { 0.0 } else { rows(st, t) as f32 * row_height(t) + if t == Tab::Todo { 42.0 } else { 34.0 } }).fold(0.0, f32::max)
}
/// Whether the whole month leaves no room for the lists.
pub fn crowded_out(st: &State, ctx: Ctx) -> bool {
    look(st, ctx) == Look::Journal && tab(st).is_some() && journal(st, ctx).list.is_none()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    size_as(look(st, ctx), st, ctx)
}
fn size_as(look: Look, st: &State, ctx: Ctx) -> (f32, f32) {
    match look {
        Look::Board => (board_width(st), board(st, ctx).tall + PAD * 2.0),
        Look::Journal => (W, journal(st, ctx).height(st, weeks(st)).min(ctx.h - 24.0)),
    }
}

pub fn player_size(st: &State) -> (f32, f32) {
    (W, PAD * 2.0 + MEDIA + if tab(st) == Some(Tab::Lyrics) { 10.0 + LIST } else { 0.0 })
}
pub fn draw_player(ui: &mut Ui) {
    let mut a = ui.p.area().inset(PAD, PAD);
    media(ui, a.cut_top(MEDIA));
    a.cut_top(10.0);
    if tab(ui.st) == Some(Tab::Lyrics) {
        match rows(ui.st, Tab::Lyrics) {
            0 => no_words(ui, a),
            n => ui.out.body = Some((a, n as f32 * row_height(Tab::Lyrics))),
        }
    }
}
fn no_words(ui: &mut Ui, list: Rect) {
    let st = ui.st;
    // Until there is an answer it only says whose words they are going to be.
    let title = if st.lyrics.is_some() { tr("No lyrics for this song") } else { st.track.as_ref().map_or("", |t| &t.title) };
    ui.empty(list, g::TEXT, title, tr("They come from lrclib.net"));
}

pub fn draw(ui: &mut Ui) {
    draw_as(look(ui.st, ui.ctx), ui);
}
fn draw_as(look: Look, ui: &mut Ui) {
    match look {
        Look::Board => draw_board(ui),
        Look::Journal => draw_journal(ui),
    }
}

fn draw_board(ui: &mut Ui) {
    let st = ui.st;
    let parts = board(st, ui.ctx);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut left = a.cut_left(LEFT);
    hero(ui, left.cut_top(parts.hero));
    if st.cfg.home.media && st.track.is_some() {
        left.cut_top(GAP);
        media(ui, left.cut_top(MEDIA));
    }
    if st.cfg.home.timer {
        left.cut_top(GAP);
        timer(ui, left.cut_top(TIMER));
    }
    if let (Some(on), Some(height)) = (tab(st), parts.list) {
        left.cut_top(GAP);
        if tabs(st).len() > 1 {
            let items: Vec<_> = tabs(st)
                .into_iter()
                .map(|t| {
                    let (_, name, n) = about(st, t);
                    (if n > 0 { format!("{name}  {n}") } else { name.to_string() }, t == on, Act::Tab(t))
                })
                .collect();
            ui.segments(left.cut_top(36.0), &items);
            left.cut_top(GAP);
        }
        list(ui, left.cut_top(height), on);
    }
    if st.cfg.home.calendar {
        a.cut_left(BETWEEN);
        if parts.air > 0.0 {
            ui.card(a);
        }
        calendar(ui, a.inset(parts.air, parts.air), Some(WEEKS));
    }
}
/// The clock on a tile of the accent. The ring fills with the day.
fn hero(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let ink = c.on_accent;
    ui.p.fill(r, 20.0, c.accent);
    let low = r.h < HERO;
    let mut a = if low { r.inset(16.0, 12.0) } else { r.inset(18.0, 14.0) };
    let size = a.h.min(104.0);
    let day = a.cut_right(size).center(size, size);
    let now = minutes(st.now);
    ui.p.ring(day.cx(), day.cy(), size / 2.0 - 4.0, if low { 5.0 } else { 7.0 }, now as f32 / 1440.0, ink, ink.alpha(0.22));
    ui.center(&st.day_number(st.today()), day, if low { 22.0 } else { 36.0 }, 600, ink);
    a.cut_right(12.0);
    let mut top = a;
    top.h = 30.0;
    let set = top.cut_right(30.0);
    ui.p.fill(set, 15.0, ink.alpha(0.16));
    ui.p.icon(g::SETTINGS, set, 14.0, ink);
    ui.spot(set, tr("Settings"), 15.0, Act::Open(What::Settings(Page::General)));
    if let Some(version) = st.update.newer().map(|r| r.version.to_string()) {
        top.cut_right(6.0);
        let b = top.cut_right(30.0);
        ui.p.fill(b, 15.0, ink);
        ui.p.icon(g::DOWNLOAD, b, 14.0, c.accent);
        ui.spot(b, &tr("Update to {}").replace("{}", &version), 15.0, Act::Open(What::Update));
    }
    top.cut_right(8.0);
    let (time, date) = (st.clock(now), dated(st));
    if low {
        let w = ui.p.measure(&time, 30.0, 600) + 10.0;
        ui.text(&time, rect(a.x, a.y, w, 30.0), 30.0, 600, ink);
        ui.text(&greeting(st), rect(a.x, a.y + 34.0, a.w, 24.0), 13.5, 600, ink);
        return;
    }
    ui.text(&greeting(st), rect(top.x, top.y + 2.0, top.w, 24.0), 16.0, 600, ink);
    ui.text(&time, rect(a.x, a.bottom() - 74.0, a.w, 54.0), 46.0, 600, ink);
    ui.text(&date, rect(a.x, a.bottom() - 18.0, a.w, 18.0), 12.5, 400, ink);
}

fn draw_journal(ui: &mut Ui) {
    let st = ui.st;
    let parts = journal(st, ui.ctx);
    let mut a = ui.p.area().inset(PAD, PAD);
    if parts.head > 0.0 {
        masthead(ui, a.cut_top(parts.head));
    }
    if st.cfg.home.calendar {
        if parts.head > 0.0 {
            a.cut_top(GAP);
        }
        calendar(ui, a.cut_top(leaf(weeks(st)) + parts.events as f32 * EVENT), None);
    }
    if parts.media {
        a.cut_top(GAP);
        media(ui, a.cut_top(MEDIA));
    }
    if parts.timer {
        a.cut_top(GAP);
        timer(ui, a.cut_top(TIMER));
    }
    if let (Some(on), true) = (tab(st), parts.list.is_some()) {
        a.cut_top(GAP);
        if tabs(st).len() > 1 {
            tab_bar(ui, a.cut_bottom(TABS), on);
            a.cut_bottom(GAP);
        }
        list(ui, a, on);
    }
}
/// The clock in the middle, with the date above it and the greeting below.
fn masthead(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let set = rect(r.right() - 34.0, r.y, 34.0, 34.0);
    ui.icon_button(set, g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    if let Some(version) = st.update.newer().map(|r| r.version.to_string()) {
        let b = rect(r.x, r.y, 34.0, 34.0).center(30.0, 30.0);
        ui.chosen(b, 15.0, 0.18);
        ui.p.icon(g::DOWNLOAD, b, 14.0, c.accent);
        ui.spot(b, &tr("Update to {}").replace("{}", &version), 15.0, Act::Open(What::Update));
    }
    let (time, date) = (st.clock(minutes(st.now)), dated(st));
    let m = r.inset(42.0, 0.0);
    if r.h < HEAD {
        ui.center(&time, rect(m.x, m.y, m.w, 34.0), 28.0, 600, c.text);
        ui.center(&date, rect(m.x, m.y + 36.0, m.w, 18.0), 12.5, 400, c.dim);
        return;
    }
    ui.center(&date, rect(m.x, m.y + 4.0, m.w, 18.0), 12.5, 600, c.accent);
    ui.center(&time, rect(m.x, m.y + 22.0, m.w, 64.0), 54.0, 600, c.text);
    ui.center(&greeting(st), rect(r.x, r.y + 88.0, r.w, 22.0), 14.5, 400, c.dim);
}
/// The chosen tab with its name, the others with their sign.
fn tab_bar(ui: &mut Ui, r: Rect, on: Tab) {
    let (st, c) = (ui.st, ui.c);
    ui.plate(r, r.h / 2.0, c.card);
    let mut a = r.inset(4.0, 4.0);
    let all = tabs(st);
    let slim = 64.0;
    let wide = a.w - slim * (all.len() - 1) as f32;
    for t in all {
        let (glyph, name, n) = about(st, t);
        let chosen = t == on;
        let b = a.cut_left(if chosen { wide } else { slim });
        let ink = if chosen { c.on_accent } else { c.dim };
        if chosen {
            ui.p.fill(b, b.h / 2.0, c.accent);
        }
        let label = match (chosen, n) {
            (true, 0) => name.to_string(),
            (true, n) => format!("{name}  {n}"),
            (false, 0) => String::new(),
            (false, n) => n.to_string(),
        };
        let gap = if label.is_empty() { 0.0 } else { 7.0 };
        let w = (ui.p.measure(&label, 13.0, 600) + 1.0).min(b.w - 40.0);
        let mut m = b.center(16.0 + gap + w, b.h);
        ui.p.icon(glyph, m.cut_left(16.0), 15.0, ink);
        m.cut_left(gap);
        ui.text(&label, m, 13.0, 600, ink);
        let s = ui.spot(b, name, b.h / 2.0, Act::Tab(t));
        s.role = Role::Radio(chosen);
        s.tip = (!chosen).then(|| name.to_string());
    }
}

/// The date of today, also in the second calendar.
fn dated(st: &State) -> String {
    let date = capital(&st.long_date(st.today()));
    match st.second(st.today()) {
        Some(d) => format!("{date} · {}", d.full),
        None => date,
    }
}
/// The sign of a tab, its name, and how many wait there.
fn about(st: &State, t: Tab) -> (char, &'static str, usize) {
    match t {
        Tab::Stash => (g::STASH, tr("Stash"), 0),
        Tab::Todo => (g::TODO, tr("To do"), st.todos.iter().filter(|t| !t.done).count()),
        Tab::Notes => (g::BELL, tr("Notifications"), st.unread()),
        Tab::Lyrics => (g::TEXT, tr("Lyrics"), 0),
    }
}
fn list(ui: &mut Ui, mut list: Rect, on: Tab) {
    let st = ui.st;
    if on == Tab::Todo {
        ui.field(list.cut_bottom(36.0), Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.0);
        list.cut_bottom(6.0);
    }
    let rows = rows(st, on);
    if on == Tab::Notes && rows > 0 {
        ui.button(list.cut_bottom(28.0).center(170.0, 28.0), None, tr("Clear everything"), Kind::Quiet, Act::NotesClear);
        list.cut_bottom(6.0);
    }
    if rows == 0 {
        match on {
            Tab::Stash => ui.empty(list, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you")),
            Tab::Todo => ui.empty(list, g::TODO, tr("All done"), tr("Write down what you must not forget")),
            Tab::Notes if st.notes_denied => {
                ui.empty(rect(list.x, list.y, list.w, list.h - 40.0), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
                let b = rect(list.cx() - 80.0, list.bottom() - 44.0, 160.0, 32.0);
                ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
            }
            Tab::Notes => ui.empty(list, g::BELL, tr("No notifications"), tr("Enjoy the quiet")),
            Tab::Lyrics => no_words(ui, list),
        }
    } else {
        let extra = if on == Tab::Stash { 34.0 } else { 0.0 };
        ui.out.body = Some((list, rows as f32 * row_height(on) + extra));
    }
}

/// How many weeks the calendar of the clock shows: always as many as the longest month has, so that it stays as it is while
/// one turns its leaves.
const WEEKS: usize = 6;
fn month_events(st: &State, ctx: Ctx) -> (usize, f32) {
    let rest = PAD + leaf(WEEKS) + PAD - 4.0;
    let most = ((crate::layout::room(st, ctx) - rest) / EVENT).max(1.0) as usize;
    let n = st.agenda(st.day).len().clamp(1, EVENTS).min(most);
    (n, rest + n as f32 * EVENT)
}
pub fn month_size(st: &State, ctx: Ctx) -> (f32, f32) {
    (384.0, month_events(st, ctx).1)
}
/// The month on its own, for the clock.
pub fn month(ui: &mut Ui) {
    let mut a = ui.p.area().inset(PAD, PAD);
    let events = month_events(ui.st, ui.ctx).0;
    calendar(ui, a.cut_top(leaf(WEEKS) + events as f32 * EVENT), Some(WEEKS));
}

fn player_target(st: &State, source: &str) -> Option<Act> {
    if source.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    if let Some(id) = smooth_core::tasks::media_owner(source, windows) {
        return Some(Act::App(id.to_owned()));
    }
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let idx = smooth_core::tasks::media_app(source, &apps)?;
    Some(Act::Launch(st.apps[idx].id.clone()))
}

/// The name of a program that plays. Some go by a file, others by a number.
pub fn player_name(st: &State, source: &str) -> String {
    match player_target(st, source) {
        Some(Act::App(id) | Act::Launch(id)) => st.app_name(&id),
        _ => st.app_name(source),
    }
}

fn media(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    let open = player_target(st, &t.app).map(|act| match act {
        Act::App(id) => Act::Playing(id),
        other => other,
    });
    ui.wash(r, 18.0, tint, 0.07);
    let mut a = r.inset(12.0, 12.0);
    // A round cover goes to the far end, like a record beside its words.
    let (cover, curve) = if round() { (a.cut_right(92.0), 46.0) } else { (a.cut_left(92.0), 13.0) };
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, curve, 1.0),
        None => {
            ui.plate(cover, curve, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(44.0, 44.0));
        }
    }
    if let Some(act) = &open {
        let s = ui.spot(cover, tr("Open"), curve, act.clone());
        s.detail = t.title.clone();
    }
    if round() {
        a.cut_right(14.0);
    } else {
        a.cut_left(14.0);
    }
    let mut top = a.cut_top(40.0);
    if t.sources > 1 {
        use smooth_platform::media::Cmd;
        // With a dot for each, one goes straight to the right one. A long row of them says nothing.
        let dots = if t.sources <= 5 { t.sources } else { 0 };
        let b = top.cut_right((dots as f32 * 13.0).max(30.0));
        ui.icon_button(rect(b.cx() - 14.0, b.y - 3.0, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(Cmd::Source(t.source.map_or(0, |i| (i + 1) % t.sources))));
        for i in 0..dots {
            let r = rect(b.cx() + (i as f32 - dots as f32 / 2.0) * 13.0, b.y + 25.0, 13.0, 15.0);
            let on = t.source == Some(i);
            ui.p.circle(r.cx(), r.cy(), if on { 3.0 } else { 2.5 }, if on { c.text } else { c.faint });
            let who = st.players.get(i).filter(|_| st.players.len() == t.sources).map(|p| player_name(st, &p.app));
            let s = ui.spot(r, who.as_deref().unwrap_or(tr("Another player")), 6.5, Act::Media(Cmd::Source(i)));
            s.role = Role::Toggle(on);
            s.tip = who;
        }
        top.cut_right(6.0);
    }
    if has_lyrics(st) {
        let on = tab(st) == Some(Tab::Lyrics);
        let b = top.cut_right(34.0);
        let b = rect(b.x, b.y - 3.0, 28.0, 28.0);
        if on {
            ui.p.fill(b, 14.0, tint.alpha(0.3));
        }
        let back = tabs(st).first().copied().unwrap_or_default();
        ui.icon_button(b, g::TEXT, tr("Lyrics"), Act::Tab(if on { back } else { Tab::Lyrics })).role = Role::Toggle(on);
    }
    let artist = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
    ui.text(&t.title, rect(top.x, top.y, top.w, 21.0), 14.5, 600, c.text);
    ui.text(artist, rect(top.x, top.y + 20.0, top.w, 18.0), 12.5, 400, c.dim);
    if let Some(act) = open {
        let tw = ui.p.measure(&t.title, 14.5, 600).max(ui.p.measure(artist, 12.5, 400));
        let hit = rect(top.x - 4.0, top.y, (tw + 8.0).min(top.w + 4.0), top.h);
        let s = ui.spot(hit, tr("Open"), 8.0, act);
        s.detail = t.title.clone();
    }
    let mut keys = a.cut_bottom(32.0);
    let now = t.now();
    if t.duration > 0.0 {
        // A song runs from left to right in every language.
        let mut ends = [now, t.duration].map(|s| countdown(s as i64));
        let w = ui.p.measure(&ends[1], 11.5, 400) + 10.0;
        if st.rtl {
            ends.reverse();
        }
        let mut row = rect(a.x, a.y + 3.0, a.w, 14.0);
        ui.text(&ends[0], row.cut_left(w), 11.5, 400, c.dim);
        ui.right(&ends[1], row.cut_right(w), 11.5, 400, c.dim);
        let line = row;
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = (now / t.duration) as f32;
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(ui.fixed(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), bar), 2.0, tint);
        if t.can_seek {
            ui.p.circle(ui.fixed(rect(bar.x + bar.w * v, bar.y, 0.0, 4.0), bar).x, bar.cy(), 5.0, tint.mix(c.text, 0.3));
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
    }
    use smooth_platform::media::Cmd;
    transport_keys(ui, keys.cut_left(128.0), t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
    keys.cut_left(18.0);
    loudness(ui, keys, &t.app);
}

/// The volume of the program that plays, not of the computer.
fn loudness(ui: &mut Ui, mut r: Rect, source: &str) {
    let (st, c) = (ui.st, ui.c);
    let app = st.apps.iter().find(|a| a.id.eq_ignore_ascii_case(source));
    let windows = st.wins.iter().flat_map(|w| [w.aumid.as_str(), st.owner.get(&w.hwnd).map_or("", String::as_str)].map(|id| (id, w.exe.as_str())));
    let programs = windows.chain(app.map(|a| (a.id.as_str(), a.target.as_str())));
    let mixer = &st.sound.sessions;
    let found = smooth_core::tasks::media_audio(source, mixer.iter().map(|s| s.exe.as_str()), programs, app.map_or("", |a| a.place.trim_end_matches('\\')));
    let Some(s) = found.and_then(|exe| mixer.iter().find(|s| s.exe == exe)) else { return };
    let (name, v) = (player_name(st, source), if s.muted { 0.0 } else { s.volume.clamp(0.0, 1.0) });
    let icon = ui.icon_button(
        r.cut_left(28.0).center(28.0, 28.0),
        if s.muted { g::MUTE } else { super::bar::loud(v) },
        &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }),
        Act::MuteApp(s.exe.clone(), !s.muted),
    );
    icon.role = Role::Toggle(s.muted);
    let line = rect(r.x + 4.0, r.y, r.w - 10.0, r.h);
    let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
    ui.p.fill(bar, 2.0, c.track);
    ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, c.dim);
    ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, c.text);
    let spot = ui.spot(line, &pair(tr("Volume"), &name), 0.0, Act::Slide(Slide::App(s.exe.clone())));
    (spot.role, spot.glow, spot.value) = (Role::Slider, None, v);
    spot.tip = Some(format!("{name}{}{}", smooth_core::i18n::comma(), super::bar::percent(v)));
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let m = keys.center(128.0, 32.0);
    // They point along the song, so they stay in their order.
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| ui.fixed(rect(m.x + x, m.y, 32.0, 32.0), m));
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
        let ink = match c.edge {
            Some(_) => c.solid,
            None if c.dark => smooth_core::color::rgb(0x111114),
            None => smooth_core::color::Color::WHITE,
        };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

fn timer(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(10.0, 9.0);
    if let Some(t) = &st.timer {
        let (time, full) = t.shown();
        let ring = a.cut_left(34.0);
        ui.p.ring(ring.cx(), ring.cy(), 13.0, 3.2, full, c.accent, c.track);
        a.cut_left(10.0);
        ui.text(&time, a.cut_left(86.0), 20.0, 600, c.text);
        ui.icon_button(a.cut_right(34.0), g::CLOSE, tr("End"), Act::TimerStop);
        a.cut_right(4.0);
        let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.icon_button(a.cut_right(34.0), gl, l, Act::TimerPause);
        let what = match t {
            t if t.focus => tr("Focus: alerts are quiet"),
            t if t.counts_up() => tr("Stopwatch"),
            _ => tr("Timer"),
        };
        ui.text(what, a, 12.5, 400, c.dim);
        return;
    }
    let label = format!("{} {}", tr("Focus"), st.cfg.home.focus_minutes);
    let focus = a.cut_right((ui.p.measure(&label, 13.0, 600) + 40.0).max(118.0));
    ui.button(focus, Some(g::FOCUS), &label, Kind::Primary, Act::Focus);
    a.cut_right(8.0);
    // A time that was typed can be started without Enter too, and has more room.
    if st.drafts.get(&Field::Timer).is_some_and(|t| !t.composing() && smooth_core::quickadd::duration(&t.text).is_some()) {
        ui.icon_button(a.cut_right(34.0), g::PLAY, tr("Set a timer"), Act::Submit(Field::Timer));
    } else {
        for n in st.cfg.home.timers.into_iter().rev() {
            let label = format!("{n} {}", tr("min"));
            let w = (ui.p.measure(&label, 13.0, 600) + 24.0).max(55.0);
            ui.button(a.cut_right(w), None, &label, Kind::Normal, Act::Timer(n * 60)).label = format!("{} {label}", tr("Timer"));
            a.cut_right(6.0);
        }
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.icon_button(a.cut_left(24.0).center(28.0, 28.0), g::TIMER, tr("Stopwatch"), Act::Stopwatch).tip = Some(tr("Stopwatch").into());
    a.cut_left(4.0);
    // Where the word for it is long, the example alone says enough.
    let hint = tr("Timer: 1h 30…");
    let short = hint.split_once([':', '：']).map_or(hint, |(_, example)| example.trim_start());
    let hint = if ui.p.measure(hint, 13.0, 400) > a.w { short } else { hint };
    ui.edit(a, Field::Timer, hint, 13.0);
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => st.todos.len(),
        Tab::Lyrics => st.lyrics.as_ref().map_or(0, |l| l.len()),
        Tab::Notes => st.note_rows().len(),
    }
}
fn row_height(t: Tab) -> f32 {
    match t {
        Tab::Stash => 46.0,
        Tab::Todo => 36.0,
        Tab::Notes => 62.0,
        Tab::Lyrics => 34.0,
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} {}", s / 60, tr("min")),
        3600..=86399 => format!("{} {}", s / 3600, tr("h")),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days"),
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = tab(st) else { return };
    let mut a = ui.p.area();
    let h = row_height(t);
    match t {
        Tab::Stash => {
            for i in &st.stash.items {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let title = super::clips::title(i);
                let sub = if matches!(i.kind, StashKind::Code { .. }) { super::clips::about(i) } else { String::new() };
                let s = ui.spot(hit, &pair(tr("Copy"), &title), 12.0, Act::StashCopy(i.id));
                s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
                s.take = Some(i.id);
                r.cut_left(6.0);
                super::clips::tile(ui, i, r.cut_left(34.0).center(34.0, 34.0), 9.0);
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::StashDelete(i.id));
                if i.pinned {
                    ui.p.icon(g::PIN, r.cut_right(20.0), 12.0, c.accent);
                }
                ui.right(&ago(st, i.at), r.cut_right(58.0), 11.5, 400, c.faint);
                r.cut_right(8.0);
                if sub.is_empty() {
                    ui.p.verbatim(|| ui.text(&title, r, 13.0, 400, c.text));
                } else {
                    ui.p.verbatim(|| ui.text(&title, rect(r.x, r.y + 5.0, r.w, 20.0), 14.0, 600, c.text));
                    ui.text(&sub, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
            let [more, clear] = a.center(a.w.min(340.0), 28.0).columns(2, 8.0)[..] else { return };
            ui.button(more, None, tr("Show everything"), Kind::Quiet, Act::Open(What::Clips));
            ui.button(clear, None, tr("Clear everything"), Kind::Quiet, Act::StashClear);
        }
        Tab::Todo => {
            for (i, t) in st.todos.iter().enumerate() {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let s = ui.spot(hit, &t.text, 10.0, Act::TodoDone(i));
                s.role = Role::Toggle(t.done);
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.faint);
                }
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::TodoDelete(i));
                ui.text(&t.text, r, 13.0, 400, if t.done { c.faint } else { c.text });
            }
        }
        Tab::Lyrics => {
            let now = st.line();
            let seek = st.track.as_ref().is_some_and(|t| t.can_seek);
            for (i, l) in st.lyrics.iter().flat_map(|l| l.iter()).enumerate() {
                let r = a.cut_top(h);
                let words = if l.text.is_empty() { "♪" } else { &l.text };
                if i == now.unwrap_or(0) {
                    ui.out.centre = Some(r);
                }
                if seek {
                    ui.spot(r.inset(0.0, 1.0), words, 10.0, Act::Seek(l.at));
                }
                let (size, weight, color) = if now == Some(i) { (14.5, 600, c.text) } else { (13.5, 400, c.dim) };
                ui.text(words, r.inset(12.0, 0.0), size, weight, color);
            }
        }
        Tab::Notes => {
            let rows = st.note_rows();
            if let Some(first) = rows.iter().position(|r| r.open) {
                let n = rows.iter().filter(|r| r.open).count();
                ui.plate(rect(a.x, a.y + first as f32 * h + 1.0, a.w, n as f32 * h - 2.0), 12.0, c.card);
            }
            for row in rows {
                let n = &st.notes[row.i];
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                ui.spot(hit, &pair(n.whole_sender(), format!("{}. {}", n.title, n.body)), 12.0, Act::NoteOpen(n.id)).alt = super::note::about(st, n, false).unwrap_or(Act::None);
                r.cut_left(8.0);
                ui.sender(n, r.cut_left(34.0).center(32.0, 32.0));
                r.cut_left(10.0);
                let close = r.cut_right(30.0).center(28.0, 28.0);
                if row.open || row.behind.is_empty() {
                    ui.icon_button(close, g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
                } else {
                    ui.icon_button(close, g::CLOSE, tr("Dismiss all"), Act::NotesDismiss(std::iter::once(n.id).chain(row.behind.iter().copied()).collect()));
                }
                ui.right(&ago(st, n.at), rect(r.right() - 60.0, r.y + 8.0, 56.0, 16.0), 11.5, 400, c.faint);
                ui.headline(&n.title, n.source.as_deref(), rect(r.x, r.y + 6.0, r.w - 64.0, 20.0), 13.0);
                let body = if n.body.is_empty() { n.app.clone() } else { n.body.replace('\n', " ") };
                let mut words = rect(r.x, r.y + 25.0, r.w, 32.0);
                if let Some(from) = row.group {
                    let b = words.cut_right(60.0);
                    let b = rect(b.x + 4.0, b.y + 3.0, 54.0, 24.0);
                    let label = if row.open { tr("Only the newest") } else { tr("Show all of them") };
                    ui.plate(b, 12.0, c.card);
                    ui.p.icon(if row.open { g::UP } else { g::DOWN }, rect(b.right() - 24.0, b.y, 20.0, b.h), 10.0, c.dim);
                    ui.right(&format!("+{}", row.behind.len()), rect(b.x, b.y, b.w - 26.0, b.h), 11.5, 600, c.dim);
                    ui.spot(b, label, 12.0, Act::Unfold(from)).detail = n.app.clone();
                }
                ui.p.text(&body, words, smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
            }
        }
    }
}

/// `fixed`: so many weeks of the whole month, whatever is chosen for the panel of the pill. The list of the day gets the
/// height that is left.
fn calendar(ui: &mut Ui, mut a: Rect, fixed: Option<usize>) {
    let (st, c) = (ui.st, ui.c);
    let (whole, weeks) = (fixed.is_some() || st.month, fixed.unwrap_or_else(|| weeks(st)));
    let today = st.today();
    ui.out.leaves = Some(rect(a.x, a.y, a.w, 34.0 + 22.0 + weeks as f32 * 40.0));
    let mut head = a.cut_top(34.0);
    let step = |n: i64| Act::Day(st.leaf(n, whole));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = st.month_year(st.day);
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    if fixed.is_none() {
        ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(st.month);
        ui.p.icon(if st.month { g::UP } else { g::DOWN }, t.cut_right(20.0), 10.0, c.dim);
        head.cut_left(8.0);
    }
    ui.text(&title, t, 14.0, 600, c.text);
    // What the chosen day is called in the second calendar, if that fits.
    if let Some(d) = st.second(st.day).filter(|d| ui.p.measure(&d.full, 12.0, 400) <= head.w) {
        ui.text(&d.full, head, 12.0, 400, c.faint);
    }

    let (from, len) = st.month_of(st.day);
    let first = if whole { from } else { st.day }.week_start(st.first_day());
    // A single week is a row of tall pills, with the name of the day in them.
    let pills = round() && !whole;
    let names = a.cut_top(22.0).columns(7, 4.0);
    if pills {
        for (i, r) in names.iter().enumerate() {
            let d = first.add(i as i64);
            let q = rect(r.cx() - 22.0, r.y, 44.0, 60.0);
            if d == st.day {
                ui.p.fill(q, 22.0, c.accent);
            } else {
                ui.plate(q, 22.0, c.card);
                if d == today {
                    ui.p.stroke(q, 22.0, 1.5, c.accent);
                }
            }
        }
    }
    for (i, r) in names.into_iter().enumerate() {
        let d = first.add(i as i64);
        let (r, ink) = if pills { (rect(r.x, r.y + 5.0, r.w, 17.0), if d == st.day { c.on_accent } else { c.dim }) } else { (r, c.faint) };
        ui.center(weekday_short(d.weekday()).trim_end_matches('.'), r, if pills { 10.5 } else { 11.5 }, 400, ink);
    }
    for week in 0..weeks {
        for (i, r) in a.cut_top(40.0).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let q = r.center(36.0, 36.0);
            let curve = if round() { 18.0 } else { 12.0 };
            if pills {
                // They are there already.
            } else if on {
                ui.p.fill(q, curve, c.accent);
            } else if d == today {
                ui.p.stroke(q, curve, 1.5, c.accent);
            }
            let col = if on {
                c.on_accent
            } else if whole && !(0..len).contains(&(d.days() - from.days())) {
                c.faint
            } else {
                c.text
            };
            let mut number = rect(q.x, q.y - 1.0, q.w, q.h - 4.0);
            let mut dots = q.bottom() - 6.5;
            let mut detail = String::new();
            // The day of the second calendar goes between the two, so that the month needs no more room.
            if let Some(o) = st.second(d) {
                number.y -= 4.5;
                dots += 2.5;
                let color = if on || col == c.faint {
                    col
                } else if o.marked(st.cfg.general.second_calendar) {
                    c.accent
                } else {
                    c.dim
                };
                // The first of a month says which one it is.
                let short = if o.first() && ui.p.measure(&o.title, 9.0, 400) <= r.w { &o.title } else { &o.number };
                ui.center(short, rect(r.x, q.y + 18.0, r.w, 12.0), 9.0, 400, color);
                detail = o.full.clone();
            }
            ui.center(&st.day_number(d), number, 13.5, 600, col);
            let n = st.count(d, 3);
            for k in 0..n {
                ui.p.circle(q.cx() + (k as f32 - (n as f32 - 1.0) / 2.0) * 5.0, dots, 1.7, if on { c.on_accent } else { c.accent });
            }
            let (hit, glow) = if pills { (rect(q.cx() - 22.0, q.y - 23.0, 44.0, 60.0), 22.0) } else { (q, curve) };
            let spot = ui.spot(hit, &st.long_date(d), glow, Act::Day(d));
            spot.role = Role::Radio(on);
            spot.detail = detail;
        }
    }
    a.cut_top(8.0);
    let foot = a.cut_bottom(40.0);
    a.cut_bottom(8.0);
    let mut list = a;
    match st.agenda(st.day).len() {
        0 => ui.text(tr("Nothing planned"), rect(list.x, list.y, list.w, EVENT).inset(4.0, 0.0), 13.0, 400, c.dim),
        n => {
            let all = n as f32 * EVENT;
            if all > list.h {
                // No row is cut in half while it does not scroll.
                list.h = (list.h / EVENT).floor().max(1.0) * EVENT;
            }
            ui.out.day = Some((list, all));
        }
    }
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(foot, Field::Agenda, hint, Some(g::ADD), 13.0);
}

/// Where a row of the list of the day is.
pub fn day_row(w: f32, i: usize) -> Rect {
    rect(0.0, i as f32 * EVENT, w, EVENT)
}
/// The list of the day, which scrolls when it is long.
pub fn day(ui: &mut Ui) {
    let (st, c, w) = (ui.st, ui.c, ui.p.area().w);
    let list = st.agenda(st.day);
    let times: Vec<(bool, String)> = list
        .iter()
        .map(|(start, end, _, _, own, _)| match part(*start, *end, st.day) {
            Part::Whole => (true, tr("All day").into()),
            // One of your own without a time is kept at midnight.
            Part::From(0) if own.is_some() => (true, tr("All day").into()),
            Part::From(m) => (false, st.clock(m)),
            Part::Until(m) => (false, format!("– {}", st.clock(m))),
        })
        .collect();
    // The titles stay in line, also behind a long time.
    let wide = times.iter().map(|t| ui.p.measure(&t.1, 12.5, 600) + 8.0).fold(62.0, f32::max);
    for (i, ((_, end, title, place, own, link), (all_day, when))) in list.iter().zip(&times).enumerate() {
        let mut r = day_row(w, i).inset(0.0, 2.0);
        ui.plate(r, 11.0, c.card);
        let past = st.day < st.today() || !all_day && *end < st.now;
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        ui.text(when, r.cut_left(wide), 12.5, 600, c.dim);
        if let Some(k) = own {
            ui.icon_button(r.cut_right(32.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::EventDelete(*k));
        }
        if let Some(link) = link.as_ref().filter(|_| !past) {
            let w = ui.p.measure(tr("Join"), 12.5, 600) + 22.0;
            ui.button(r.cut_right(w + 5.0).center(w, 26.0), None, tr("Join"), Kind::Normal, Act::Join(link.clone())).detail = title.clone();
            r.cut_right(6.0);
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};
    use smooth_core::config::Edge;
    use smooth_platform::notify::Note;

    const LOOKS: [Look; 2] = [Look::Board, Look::Journal];

    fn notes(n: u32) -> Vec<Note> {
        (1..=n)
            .map(|id| Note { id, app: "Mail".into(), aumid: String::new(), title: "Hi".into(), body: String::new(), at: 0, face: None, click: None, source: None, tray: None, asks: false })
            .collect()
    }

    #[test]
    fn many_notifications_do_not_push_the_button_to_clear_them_out_of_sight() {
        let easel = Easel::new();
        let clear = |out: &Out| out.spots.iter().find(|s| matches!(s.act, Act::NotesClear)).map(|s| s.r);
        let ctx = screen(1080.0);
        for look in LOOKS {
            let mut st = state();
            st.tab = Tab::Notes;
            assert!(clear(&easel.draw(&st, ctx, size_as(look, &st, ctx), |ui| draw_as(look, ui))).is_none(), "nothing to clear");
            st.notes = notes(5);
            let out = easel.draw(&st, ctx, size_as(look, &st, ctx), |ui| draw_as(look, ui));
            let (list, total) = out.body.unwrap();
            assert!(clear(&out).unwrap().y >= list.bottom());
            assert!(clear(&easel.draw(&st, ctx, (list.w, total), body)).is_none(), "one is enough");
        }
    }
    #[test]
    fn older_ones_of_a_sender_wait_behind_the_newest() {
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        st.tab = Tab::Notes;
        st.notes = notes(5);
        assert_eq!(st.note_rows().len(), 5, "one sender needs no group");
        st.notes[1].app = "Clock".into();
        let shown = |st: &State| easel.draw(st, ctx, (420.0, 400.0), body).spots.iter().filter_map(|s| if let Act::NoteOpen(id) = s.act { Some(id) } else { None }).collect::<Vec<_>>();
        assert_eq!(shown(&st), [1, 2]);
        let all = easel.draw(&st, ctx, (420.0, 400.0), body).spots.into_iter().find_map(|s| if let Act::NotesDismiss(ids) = s.act { Some(ids) } else { None });
        assert_eq!(all, Some(vec![1, 3, 4, 5]), "what cannot be seen goes as well");
        st.unfolded = st.note_rows()[0].group.clone();
        assert_eq!(shown(&st), [1, 3, 4, 5, 2]);
    }
    #[test]
    fn a_typed_time_has_one_button_to_start_it() {
        let easel = Easel::new();
        let (ctx, mut st) = (screen(1080.0), state());
        st.drafts.insert(Field::Timer, smooth_core::edit::TextBox::new("1h 30"));
        for look in LOOKS {
            let out = easel.draw(&st, ctx, size_as(look, &st, ctx), |ui| draw_as(look, ui));
            let buttons: Vec<_> = out.spots.iter().filter(|s| s.label == tr("Set a timer") && s.role != Role::Field).map(|s| &s.act).collect();
            assert!(matches!(buttons[..], [Act::Submit(Field::Timer)]), "{} buttons", buttons.len());
        }
    }
    #[test]
    fn the_list_grows_with_what_waits_in_it() {
        let mut st = state();
        let list = |st: &State, h: f32| journal(st, screen(h)).list.unwrap();
        let tall = |st: &State| size_as(Look::Journal, st, screen(1080.0)).1;
        let few = tall(&st);
        assert_eq!(list(&st, 1080.0), LIST);
        st.notes = notes(5);
        let five = 5.0 * row_height(Tab::Notes) + 34.0;
        assert_eq!((list(&st, 1080.0), tall(&st)), (five, few + five - LIST));
        st.tab = Tab::Notes;
        assert_eq!(list(&st, 1080.0), five, "the tabs stay where they are, whichever is chosen");
        st.notes = notes(40);
        assert_eq!(list(&st, 1080.0), LIST_MOST);
        assert_eq!(list(&st, 700.0), LIST, "a low screen keeps it as it was");
    }
    #[test]
    fn the_columns_of_the_board_end_together() {
        let easel = Easel::new();
        let mut st = state();
        for n in [0, 5, 40] {
            st.notes = notes(n);
            st.tab = Tab::Notes;
            for h in [1080.0, 864.0, 768.0, 720.0, 617.0, 540.0] {
                let ctx = screen(h);
                let (w, tall) = size_as(Look::Board, &st, ctx);
                let parts = board(&st, ctx);
                assert!(tall <= crate::layout::room(&st, ctx) && parts.list.unwrap() >= 90.0, "{tall} and {:?} on {h}", parts.list);
                let out = easel.draw(&st, ctx, (w, tall), draw_board);
                assert!(out.spots.iter().all(|s| s.r.bottom() <= tall - PAD + 1.0 && s.r.right() <= w - PAD + 1.0), "on {h}");
                assert_eq!(out.spots.iter().filter(|s| matches!(s.role, Role::Radio(_)) && matches!(s.act, Act::Day(_))).count(), 42);
            }
        }
        st.cfg.home.calendar = false;
        assert_eq!(size_as(Look::Board, &st, screen(1080.0)).0, LEFT + PAD * 2.0);
    }
    #[test]
    fn every_event_of_a_full_day_can_be_reached() {
        let easel = Easel::new();
        let mut st = state();
        st.own = (8..15).map(|h| smooth_core::store::OwnEvent { title: "Lunch".into(), start: st.day.at(h * 60) }).collect();
        let ctx = screen(1080.0);
        for look in LOOKS {
            let (list, total) = easel.draw(&st, ctx, size_as(look, &st, ctx), |ui| draw_as(look, ui)).day.unwrap();
            assert_eq!(total, 7.0 * EVENT);
            assert!(list.h >= 4.0 * EVENT && (list.h % EVENT == 0.0 || list.h >= total), "{} high", list.h);
            let rows = easel.draw(&st, ctx, (list.w, total), day).spots;
            assert_eq!(rows.iter().filter(|s| matches!(s.act, Act::EventDelete(_))).count(), 7);
        }
    }
    #[test]
    fn the_month_of_the_clock_keeps_its_height() {
        let easel = Easel::new();
        let mut st = state();
        for h in [1080.0, 617.0, 540.0] {
            let ctx = screen(h);
            // Four, five and six weeks.
            let tall: Vec<f32> = [(2027, 2), (2026, 9), (2026, 8)]
                .map(|(y, m)| {
                    st.day = smooth_core::date::Date::new(y, m, 1);
                    month_size(&st, ctx).1
                })
                .into();
            assert!(tall.iter().all(|t| *t == tall[0] && *t <= crate::layout::room(&st, ctx)), "{tall:?} on {h}");
            let out = easel.draw(&st, ctx, month_size(&st, ctx), month);
            assert_eq!(out.spots.iter().filter(|s| matches!(s.role, Role::Radio(_))).count(), 42);
            assert!(out.spots.iter().any(|s| matches!(s.act, Act::Field(Field::Agenda)) && s.r.bottom() <= tall[0]));
        }
    }
    #[test]
    fn a_new_event_can_be_typed_on_a_low_screen() {
        let easel = Easel::new();
        let mut st = state();
        // Six weeks, and more on that day than is ever shown.
        st.day = smooth_core::date::Date::new(2026, 8, 14);
        st.own = (8..14).map(|h| smooth_core::store::OwnEvent { title: "Lunch".into(), start: st.day.at(h * 60) }).collect();
        st.track = Some(smooth_platform::media::Track {
            app: String::new(),
            title: "Song".into(),
            artist: String::new(),
            cover: None,
            playing: false,
            position: 0.0,
            duration: 60.0,
            at: std::time::Instant::now(),
            can_next: false,
            can_prev: false,
            can_seek: false,
            source: Some(0),
            sources: 1,
        });
        // 1080 lines at 100, 125, 150, 175 and 200 %, and a small laptop.
        for h in [1080.0, 864.0, 768.0, 720.0, 617.0, 540.0] {
            for (month, floating, edge) in [false, true].into_iter().flat_map(|m| [(m, false, Edge::Bottom), (m, true, Edge::Bottom), (m, false, Edge::Left)]) {
                (st.month, st.cfg.bar.floating_panels, st.cfg.bar.edge) = (month, floating, edge);
                let ctx = screen(h);
                assert!(month || journal(&st, ctx).list.is_some(), "only the month takes the place of the list");
                for look in LOOKS {
                    let (w, tall) = size_as(look, &st, ctx);
                    let field = easel.draw(&st, ctx, (w, tall), |ui| draw_as(look, ui)).spots.into_iter().find(|s| matches!(s.act, Act::Field(Field::Agenda))).unwrap().r;
                    let room = crate::layout::room(&st, ctx);
                    // Beside a floating bar the lowest screen cuts a little of its edge.
                    assert!(field.h >= 36.0 && field.bottom() <= tall && field.bottom() - 8.0 <= room, "{look:?}: {field:?} in {tall} of {room} on {h}, month: {month}");
                }
            }
        }
    }
}
