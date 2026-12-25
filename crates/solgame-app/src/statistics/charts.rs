//! Plain charts of the recorded deals. One colour does for everything, because
//! each bar has its name and its number beside it.
use super::{civil, date};
use crate::toolkit::*;
use crate::{
    art::{centered, rgb, words},
    dialog_style,
    palette::palette,
};
use solgame_app::history::{Entry, Outcome};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const LEFT: f32 = 62.;
const RIGHT: f32 = 938.;
const TOP: f32 = 244.;
const BASELINE: f32 = 376.;
const BARS: usize = 12;

/// How much time one bar covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Span {
    Day,
    #[default]
    Week,
    Month,
}

impl Span {
    pub fn next(self) -> Self {
        match self {
            Self::Day => Self::Week,
            Self::Week => Self::Month,
            Self::Month => Self::Day,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// Spans are numbered, so that the one before has one number less.
    fn number(self, time: SystemTime) -> Option<u64> {
        let days = time.duration_since(UNIX_EPOCH).ok()?.as_secs() / 86400;
        Some(match self {
            Self::Day => days,
            // The first day was a Thursday; weeks begin on Monday.
            Self::Week => (days + 3) / 7,
            Self::Month => {
                let (year, month, _) = civil(days);
                year * 12 + month - 1
            }
        })
    }

    fn name(self, number: u64) -> String {
        let day = match self {
            Self::Day => number,
            Self::Week => (number * 7).saturating_sub(3),
            Self::Month => return format!("{:04}-{:02}", number / 12, number % 12 + 1),
        };
        let start = date(Some(UNIX_EPOCH + Duration::from_secs(day * 86400)));
        start[5..].to_owned()
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Bar {
    name: String,
    won: usize,
    played: usize,
}

fn over_time(log: &[&Entry], span: Span, now: SystemTime) -> Vec<Bar> {
    let last = span.number(now).unwrap_or_default();
    let first = (last + 1).saturating_sub(BARS as u64);
    let mut bars: Vec<_> = (first..=last)
        .map(|number| Bar {
            name: span.name(number),
            ..Bar::default()
        })
        .collect();
    for entry in log {
        let number = entry.recorded.and_then(|time| span.number(time));
        let place = number.and_then(|number| number.checked_sub(first));
        if let Some(bar) = place.and_then(|place| bars.get_mut(place as usize)) {
            bar.played += 1;
            bar.won += usize::from(entry.outcome == Outcome::Won);
        }
    }
    bars
}

/// Helped deals count in no statistics.
const ENDINGS: [Outcome; 3] = [Outcome::Won, Outcome::Lost, Outcome::Abandoned];

pub fn draw(log: &[&Entry], span: Span, now: SystemTime) {
    let [ink, muted, accent] = [palette().ink, palette().muted, palette().accent].map(rgb);
    if log.is_empty() {
        words("No recorded deals here yet.", LEFT, 240., 22., ink);
        return;
    }
    let title = format!("Wins per {}, out of the deals that ended", span.label());
    words(&title, LEFT, 214., 18., accent);
    let bars = over_time(log, span, now);
    let most = bars.iter().map(|bar| bar.won).max().unwrap_or(0).max(1);
    let step = (RIGHT - LEFT) / bars.len() as f32;
    for (i, bar) in bars.iter().enumerate() {
        let middle = LEFT + step * (i as f32 + 0.5);
        let height = (BASELINE - TOP) * bar.won as f32 / most as f32;
        draw_rectangle(middle - 16., BASELINE - height, 32., height, accent);
        let (count, color) = if bar.played == 0 {
            ("0".to_owned(), muted)
        } else {
            (format!("{} of {}", bar.won, bar.played), ink)
        };
        centered(&count, middle, BASELINE - height - 7., 16., color);
        centered(&bar.name, middle, BASELINE + 18., 15., muted);
    }
    dialog_style::rule(LEFT, BASELINE, RIGHT - LEFT);

    words("How the deals ended", LEFT, 430., 18., accent);
    let counts = ENDINGS.map(|how| log.iter().filter(|entry| entry.outcome == how).count());
    let most = counts.into_iter().max().unwrap_or(0).max(1);
    for (i, (how, count)) in ENDINGS.into_iter().zip(counts).enumerate() {
        let y = 444. + 27. * i as f32;
        words(how.label(), LEFT, y + 14., 16., ink);
        let width = 640. * count as f32 / most as f32;
        draw_rectangle(160., y, width, 18., accent);
        let share = 100. * count as f32 / log.len() as f32;
        words(
            &format!("{count} · {share:.1}%"),
            168. + width,
            y + 14.,
            16.,
            ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solgame_app::history::{Attempt, Deal};
    use solgame_app::spec_game::SpecGame;

    fn at(days: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(days * 86400 + 60)
    }

    #[test]
    fn spans_have_names_and_begin_where_they_should() {
        // 20808 days after 1970 began is Monday 2026-12-21.
        let monday = 20808;
        assert_eq!(date(Some(at(monday))), "2026-12-21");
        for day in monday..monday + 7 {
            let week = Span::Week.number(at(day)).unwrap();
            assert_eq!(Span::Week.name(week), "12-21");
        }
        assert_ne!(
            Span::Week.number(at(monday - 1)),
            Span::Week.number(at(monday))
        );
        let month = Span::Month.number(at(monday)).unwrap();
        assert_eq!(Span::Month.name(month), "2026-12");
        assert_eq!(Span::Month.name(month + 1), "2027-01");
        assert_eq!(Span::Day.name(monday), "12-21");
    }

    #[test]
    fn each_deal_is_counted_in_the_span_it_ended_in() {
        let entry = |day, outcome| Entry {
            warned: false,
            deal: Attempt::start(Deal {
                variant: SpecGame::DRAW_ONE,
                shuffle_version: 1,
                seed: 1,
            })
            .progress(4),
            outcome,
            recorded: Some(at(day)),
        };
        let log = [
            entry(20808, Outcome::Won),
            entry(20809, Outcome::Lost),
            entry(20807, Outcome::Won),
            entry(20000, Outcome::Won),
        ];
        let log: Vec<_> = log.iter().collect();
        let bars = over_time(&log, Span::Week, at(20810));
        assert_eq!(bars.len(), BARS);
        assert_eq!((bars[11].won, bars[11].played), (1, 2));
        assert_eq!((bars[10].won, bars[10].played), (1, 1));
        assert_eq!(bars.iter().map(|bar| bar.played).sum::<usize>(), 3);
        // The clock may have been wrong when a deal was saved.
        assert_eq!(over_time(&log, Span::Day, at(3)).len(), 4);
    }
}
