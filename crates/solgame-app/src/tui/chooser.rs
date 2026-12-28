//! The list of games: type to search, Enter plays.
use super::{panel, BAR, DIM};
use crate::game_names::{family_name, search};
use ratatui::{
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::Line,
    widgets::{Clear, List, ListState, Paragraph, Wrap},
    Frame,
};
use solgame_app::{own_rules, spec_game::SpecGame};

pub enum Choice {
    None,
    Close,
    Play(SpecGame),
}

pub struct Chooser {
    /// Nothing is being played yet.
    pub opening: bool,
    games: Vec<SpecGame>,
    found: Vec<SpecGame>,
    typed: String,
    selected: usize,
}

impl Chooser {
    pub fn new(first: SpecGame, opening: bool) -> Self {
        let own = own_rules::saved().into_iter().map(|named| named.game);
        let games: Vec<SpecGame> = SpecGame::all().iter().copied().chain(own).collect();
        Self {
            opening,
            selected: games.iter().position(|&game| game == first).unwrap_or(0),
            found: games.clone(),
            games,
            typed: String::new(),
        }
    }

    pub fn step(&mut self, by: isize) {
        let last = self.found.len().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(by).min(last);
    }

    pub fn key(&mut self, key: KeyEvent) -> Choice {
        match key.code {
            KeyCode::Esc if self.typed.is_empty() => return Choice::Close,
            KeyCode::Esc => self.typed.clear(),
            KeyCode::Enter => {
                let game = self.found.get(self.selected);
                return game.map_or(Choice::None, |&game| Choice::Play(game));
            }
            KeyCode::Up => return self.moved(-1),
            KeyCode::Down => return self.moved(1),
            KeyCode::PageUp => return self.moved(-10),
            KeyCode::PageDown => return self.moved(10),
            KeyCode::Backspace => {
                self.typed.pop();
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.typed.push(c);
            }
            _ => return Choice::None,
        }
        self.found = search(&self.games, &self.typed);
        self.selected = 0;
        Choice::None
    }

    fn moved(&mut self, by: isize) -> Choice {
        self.step(by);
        Choice::None
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect, error: Option<&str>) {
        frame.render_widget(Clear, area);
        let [top, middle, bottom] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let search = format!("{}▏", self.typed);
        let title = format!(" {} of {} games ", self.found.len(), self.games.len());
        frame.render_widget(Paragraph::new(search).style(BAR).block(panel(&title)), top);

        let [list, about] =
            Layout::horizontal([Constraint::Percentage(45), Constraint::Fill(1)]).areas(middle);
        let names = self.found.iter().map(|game| game.title());
        let mut state = ListState::default().with_selected(Some(self.selected));
        let games = List::new(names)
            .style(BAR)
            .block(panel(" Games "))
            .highlight_style(Style::new().bg(Color::Indexed(220)).fg(super::board::BLACK));
        frame.render_stateful_widget(games, list, &mut state);

        let mut text = Vec::new();
        if let Some(game) = self.found.get(self.selected) {
            let about = game.metadata();
            let kind = format!("{}, {:?}", family_name(about.family), about.difficulty);
            text.push(super::heading(game.title()));
            text.push(Line::styled(kind, DIM));
            for part in [about.rules.summary, about.rules.objective, about.rules.tip] {
                text.push(Line::default());
                text.push(part.into());
            }
        }
        let about_game = Paragraph::new(text)
            .wrap(Wrap { trim: true })
            .style(BAR)
            .block(panel(" About "));
        frame.render_widget(about_game, about);
        let leave = if self.opening { "quits" } else { "goes back" };
        let keys = format!(" Type to search. Up and Down choose, Enter plays, Esc {leave}.");
        let line = error.map_or(keys, |error| format!(" {error}"));
        frame.render_widget(Paragraph::new(line).style(BAR), bottom);
    }
}
