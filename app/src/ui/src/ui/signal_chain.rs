//! Developer > TWS: the signal chain of a stream to a device (LE Audio or
//! Classic) as blocks in the order the audio goes through them (matrix, crossfeed,
//! playback EQ, stereo width, delay and polarity), each with a small
//! drawing of what its settings in force do. A block that changes nothing
//! is greyed. A click on the EQ opens its editor (the streaming device's),
//! one on the crossfeed a dialog to choose its preset.

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use ipc::{AuracastMixState, Crossfeed, Snapshot, StreamState};
use ui_model::eq::{GRAPH_RATE, response_curve};
use ui_model::i18n::t;
use ui_model::profile::audio_entries;
use ui_model::view::auracast::{width_pair, width_split_choice};
use ui_model::view::chain::{crossfeed_as_width, crossfeed_key, freq_pos, freqs, ms, percent, side_gain};

use crate::app;
use crate::theme::{self, ActivePalette as _, Palette};
use crate::ui::charts::{Mark, ViewBox, plot};
use crate::ui::{self, dialog, media_eq};

/// The drawing's size (its units)
const W: f64 = 100.0;
const H: f64 = 50.0;
/// The S-gain drawings: 0 at the bottom, 2 (200 %) at the top
const GAIN_MAX: f64 = 2.0;
/// The EQ drawing: ±12 dB
const EQ_DB: f64 = 12.0;
/// The outputs' delay bars: a log scale from this (ms) to the mixer's
/// longest delay, with marks at 1, 10 and 100 ms
const DELAY_MIN_MS: f64 = 0.1;
const DELAY_MAX_MS: f64 = 500.0;
const DELAY_MARKS_MS: [f64; 3] = [1.0, 10.0, 100.0];

/// Where a delay lies on the bars' scale (0 at none, 1 at the longest)
fn delay_pos(d: f64) -> f64 {
    ((1.0 + d.max(0.0) / DELAY_MIN_MS).ln() / (1.0 + DELAY_MAX_MS / DELAY_MIN_MS).ln()).clamp(0.0, 1.0)
}

/// The chain as a row of blocks (wrapping), from the TWS mixer's state and
/// the snapshot (crossfeed, the streaming profile's EQ)
pub fn signal_chain(st: Option<&AuracastMixState>, snap: Option<&Snapshot>, cx: &App) -> Div {
    let p = *cx.palette();
    let mixer_on = st.is_some_and(|s| s.enabled);
    let mut blocks: Vec<AnyElement> = Vec::new();
    let mut push = |b: AnyElement| {
        if !blocks.is_empty() {
            blocks.push(div().self_center().text_color(p.text_2).child("→").into_any_element());
        }
        blocks.push(b);
    };
    push(matrix_block(st, mixer_on, &p).into_any_element());
    push(clickable(
        "chain-crossfeed",
        crossfeed_block(snap.map_or(Crossfeed::Off, |s| s.settings.crossfeed), &p),
        &p,
        open_crossfeed,
    ));
    let eq = eq_block(snap, &p);
    push(match streaming_key(snap) {
        Some(key) => clickable("chain-eq", eq, &p, move |window, cx| media_eq::open_editor(key.clone(), window, cx)),
        None => eq.into_any_element(),
    });
    push(width_block(st, mixer_on, &p).into_any_element());
    push(output_block(st, mixer_on, &p).into_any_element());
    div().flex().flex_wrap().gap(theme::S2).children(blocks)
}

/// A block that opens its settings when clicked (its border lit under the
/// pointer)
fn clickable(
    id: impl Into<ElementId>,
    b: Div,
    p: &Palette,
    open: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let hover = p.accent_fill;
    b.id(id)
        .cursor_pointer()
        .hover(move |s| s.border_color(hover).opacity(1.0))
        .on_click(move |_, window, cx| open(window, cx))
        .into_any_element()
}

/// The device key of the entry whose profile streams now
fn streaming_key(snap: Option<&Snapshot>) -> Option<String> {
    let snap = snap.filter(|s| s.stream.state == StreamState::Streaming)?;
    let name = snap.stream.profile.as_ref()?;
    audio_entries(snap).into_iter().find(|e| e.profile.as_ref().is_some_and(|pr| &pr.name == name)).map(|e| e.key)
}

/// The crossfeed's preset to choose, in a dialog (the same setting as on
/// Developer > App)
fn open_crossfeed(window: &mut Window, cx: &mut App) {
    dialog::ask(
        dialog::Question::new(t("ui.dev.crossfeed")),
        |_, cx| {
            let now = app::core(cx).read(cx).snap().map_or(Crossfeed::Off, |s| s.settings.crossfeed);
            ui::field(
                t("ui.dev.crossfeed"),
                Some(t("ui.dev.crossfeed_hint").into()),
                None,
                ui::select(
                    "chain-crossfeed-select",
                    &now,
                    crate::screens::developer::crossfeed_choices(),
                    false,
                    |v: &Crossfeed, _, cx| {
                        let v = *v;
                        app::save_settings(move |s| s.crossfeed = v, cx);
                    },
                ),
                cx,
            )
            .into_any_element()
        },
        |_, _| {},
        window,
        cx,
    );
}

/// One block: its title, drawing and caption; greyed when `active` is not
fn block(title: String, marks: Vec<Mark>, caption: String, active: bool, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .flex_1()
        .min_w(px(160.))
        .p(theme::S2)
        .border_1()
        .border_color(if active { p.accent_fill } else { p.border })
        .rounded(theme::RADIUS)
        .bg(p.surface)
        .when(!active, |d| d.opacity(0.55))
        .child(div().text_size(theme::FS_SMALL).font_weight(FontWeight::SEMIBOLD).child(title))
        .child(div().w_full().h(px(90.)).child(plot(ViewBox::new(0.0, 0.0, W, H), marks, None).size_full()))
        .child(div().mt_auto().text_size(theme::FS_SMALL).text_color(p.text_2).child(caption))
}

fn line_color(active: bool, p: &Palette) -> Hsla {
    if active { p.accent_fill } else { p.disabled_text }
}

fn frame(p: &Palette) -> Mark {
    Mark::Rect { x: 0.0, y: 0.0, w: W, h: H, fill: Hsla { a: 0.0, ..p.border }, stroke: Some((p.border, 1.0)) }
}

/// A gain curve of S (0..[`GAIN_MAX`]) over frequency, with the 100 % line
fn gain_marks(gain: impl Fn(f64) -> f64, active: bool, p: &Palette) -> Vec<Mark> {
    let y = |g: f64| H - (g / GAIN_MAX).clamp(0.0, 1.0) * H;
    let line: Vec<(f64, f64)> = freqs(80).into_iter().map(|f| (freq_pos(f) * W, y(gain(f)))).collect();
    vec![
        frame(p),
        Mark::Line { points: vec![(0.0, y(1.0)), (W, y(1.0))], color: p.border_strong, width: 1.0, dashed: true },
        Mark::Line { points: line, color: line_color(active, p), width: 2.0, dashed: false },
    ]
}

fn matrix_block(st: Option<&AuracastMixState>, on: bool, p: &Palette) -> Div {
    let mut marks = vec![frame(p)];
    let caption = match st {
        Some(s) if on => {
            let cols: Vec<usize> = (0..8).filter(|&c| s.present.get(c).copied().unwrap_or(false)).collect();
            let n = cols.len().max(1) as f64;
            let (cw, rh) = (W / n, H / 2.0);
            for row in 0..2 {
                for (i, &c) in cols.iter().enumerate() {
                    let g = f64::from(s.effective.get(row).and_then(|r| r.get(c)).copied().unwrap_or(0.0));
                    let base = if g < 0.0 { p.bad } else { p.accent_fill };
                    marks.push(Mark::Rect {
                        x: i as f64 * cw + 1.0,
                        y: row as f64 * rh + 1.0,
                        w: cw - 2.0,
                        h: rh - 2.0,
                        fill: Hsla { a: (g.abs().min(1.0) as f32) * 0.9, ..base },
                        stroke: Some((p.border, 1.0)),
                    });
                }
            }
            format!("{} → FL FR", s.channels)
        }
        _ => t("ui.dev.chain_downmix"),
    };
    block(t("ui.dev.chain_matrix"), marks, caption, on, p)
}

fn crossfeed_block(c: Crossfeed, p: &Palette) -> Div {
    let w = crossfeed_as_width(c);
    let marks = gain_marks(|f| w.map_or(1.0, |(low, cut)| side_gain(low, 1.0, cut, f)), w.is_some(), p);
    block(t("ui.dev.crossfeed"), marks, t(crossfeed_key(c)), w.is_some(), p)
}

fn eq_block(snap: Option<&Snapshot>, p: &Palette) -> Div {
    let streaming = snap.filter(|s| s.stream.state == StreamState::Streaming);
    let eq = streaming
        .and_then(|s| s.stream.profile.as_ref().and_then(|name| s.profiles.iter().find(|pr| &pr.name == name)))
        .map(|pr| &pr.media_eq)
        .filter(|e| e.enabled && !e.bands.is_empty());
    let y = |db: f64| H / 2.0 - (db / EQ_DB).clamp(-1.0, 1.0) * H / 2.0;
    let mut marks = vec![
        frame(p),
        Mark::Line { points: vec![(0.0, y(0.0)), (W, y(0.0))], color: p.border_strong, width: 1.0, dashed: true },
    ];
    let points: Vec<(f64, f64)> = match eq {
        Some(e) => response_curve(&e.bands, 80, GRAPH_RATE).iter().map(|c| (freq_pos(c.f) * W, y(c.db))).collect(),
        None => vec![(0.0, y(0.0)), (W, y(0.0))],
    };
    marks.push(Mark::Line { points, color: line_color(eq.is_some(), p), width: 2.0, dashed: false });
    let caption = match (streaming, eq) {
        (None, _) => t("ui.dev.chain_no_stream"),
        (Some(_), None) => t("ui.dev.crossfeed_off"),
        (Some(_), Some(e)) => format!("{} {}", e.bands.len(), t("ui.dev.chain_eq_points")),
    };
    block(t("ui.dev.chain_eq"), marks, caption, eq.is_some(), p)
}

fn width_block(st: Option<&AuracastMixState>, on: bool, p: &Palette) -> Div {
    let w = st.map_or([1.0; 2], |s| width_pair(&s.mix.width));
    let split = st.map_or(300, |s| width_split_choice(s.mix.width_split_hz));
    let (low, high) = (f64::from(w[0]), f64::from(w[1]));
    let active = on && w != [1.0; 2];
    let marks = gain_marks(|f| side_gain(low, high, f64::from(split), f), active, p);
    let caption =
        if w == [1.0; 2] { percent(1.0) } else { format!("{} · {} · {split} Hz", percent(low), percent(high)) };
    block(t("ui.dev.chain_width"), marks, caption, active, p)
}

fn output_block(st: Option<&AuracastMixState>, on: bool, p: &Palette) -> Div {
    let delay = |l: usize| st.and_then(|s| s.mix.delay_ms.get(l)).map_or(0.0, |d| f64::from(*d));
    let inverted = |l: usize| st.and_then(|s| s.mix.invert.get(l)).copied().unwrap_or(false);
    let mut marks = vec![frame(p)];
    for d in DELAY_MARKS_MS {
        let x = 4.0 + delay_pos(d) * (W - 8.0);
        marks.push(Mark::Line { points: vec![(x, 0.0), (x, H)], color: p.border, width: 1.0, dashed: true });
    }
    for l in 0..2 {
        let y = 6.0 + l as f64 * 22.0;
        let color = if inverted(l) { p.bad } else { line_color(on, p) };
        let len = (delay_pos(delay(l)) * (W - 8.0)).max(2.0);
        marks.push(Mark::Rect {
            x: 4.0,
            y,
            w: len,
            h: 16.0,
            fill: Hsla { a: 0.6, ..color },
            stroke: Some((color, 1.0)),
        });
    }
    let active = on && (0..2).any(|l| delay(l) > 0.0 || inverted(l));
    let lane = |l: usize, name: &str| format!("{name} {}{}", ms(delay(l)), if inverted(l) { " (−)" } else { "" });
    let caption = format!("{}, {}", lane(0, "FL"), lane(1, "FR"));
    block(t("ui.dev.chain_output"), marks, caption, active, p)
}
