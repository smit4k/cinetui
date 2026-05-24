use crate::{
    app::{App, Mode},
    domain::{LibraryEntry, SearchResult},
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

pub fn render(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(area);
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(33), Constraint::Percentage(67)])
        .split(vertical[0]);

    render_left_panel(frame, panes[0], app);
    render_right_panel(frame, panes[1], app);
    render_status(frame, vertical[1], app);

    if app.mode == Mode::EditRating {
        render_rating_popup(frame, area, app);
    }

    if app.mode == Mode::SelectStatus {
        render_status_popup(frame, area, app);
    }

    if app.mode == Mode::ConfirmDelete {
        render_delete_popup(frame, area, app);
    }
}

fn render_left_panel(frame: &mut Frame<'_>, area: Rect, app: &App) {
    match app.mode {
        Mode::Search => render_search_panel(frame, area, app),
        _ => render_library_panel(frame, area, app),
    }
}

fn render_library_panel(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let items = if app.library.is_empty() {
        vec![ListItem::new("Press / to search OMDb and add a title")]
    } else {
        app.library.iter().map(library_item).collect()
    };
    let mut state = ListState::default();
    if !app.library.is_empty() {
        state.select(Some(app.selected));
    }

    let list = List::new(items)
        .block(Block::default().title(" Library ").borders(Borders::ALL))
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, area, &mut state);
}

fn library_item(entry: &LibraryEntry) -> ListItem<'_> {
    ListItem::new(vec![
        Line::from(Span::styled(
            entry.title.as_str(),
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::raw(format!("{}  ", entry.year)),
            Span::styled(entry.status.to_string(), Style::default().fg(Color::Yellow)),
            Span::raw(format!("  {}/10", entry.rating)),
        ]),
    ])
}

fn render_search_panel(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let title = format!(" Search: {} ", app.search_query);
    let items = if app.search_results.is_empty() {
        vec![ListItem::new("Type a title and press Enter")]
    } else {
        app.search_results.iter().map(search_item).collect()
    };
    let mut state = ListState::default();
    if !app.search_results.is_empty() {
        state.select(Some(app.search_selected));
    }

    let list = List::new(items)
        .block(Block::default().title(title).borders(Borders::ALL))
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, area, &mut state);
}

fn search_item(result: &SearchResult) -> ListItem<'_> {
    ListItem::new(vec![
        Line::from(Span::styled(
            result.title.as_str(),
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("{}  {}", result.year, result.media_type)),
    ])
}

fn render_right_panel(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let block = Block::default().title(" Details ").borders(Borders::ALL);
    let lines = match app.mode {
        Mode::Search => search_details_lines(app),
        _ => library_details_lines(app.selected_entry()),
    };

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

fn search_details_lines(app: &App) -> Vec<Line<'_>> {
    let Some(result) = app.selected_search_result() else {
        return vec![
            Line::from("Search OMDb by title."),
            Line::from("Enter runs the search; Enter again adds the selected result."),
        ];
    };

    vec![
        heading(&result.title),
        Line::from(format!("Year: {}", result.year)),
        Line::from(format!("Type: {}", result.media_type)),
        Line::from(""),
        Line::from("Press Enter to fetch full details and add this title."),
    ]
}

fn library_details_lines(entry: Option<&LibraryEntry>) -> Vec<Line<'_>> {
    let Some(entry) = entry else {
        return vec![
            Line::from("No titles in your library yet."),
            Line::from("Press / to search OMDb and add a movie or TV show."),
        ];
    };

    let details = &entry.details;
    vec![
        title_line(entry),
        Line::from(""),
        section("OMDb"),
        detail_line("Type", entry.media_type.to_string()),
        detail_line("Year", entry.year.clone()),
        detail_line("Rated", display_opt(details.rated.as_deref())),
        detail_line("Runtime", display_opt(details.runtime.as_deref())),
        detail_line("Genre", display_opt(details.genre.as_deref())),
        detail_line("IMDb rating", display_opt(details.imdb_rating.as_deref())),
        detail_line("Box office", display_opt(details.box_office.as_deref())),
        Line::from(""),
        section("Description"),
        Line::from(display_opt(details.plot.as_deref())),
        Line::from(""),
        section("Main cast"),
        Line::from(display_opt(details.actors.as_deref())),
        Line::from(""),
        Line::from("Keys: s status, r rating, R refresh, d delete, / search"),
    ]
}

fn render_status(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let mode = match app.mode {
        Mode::Browse => "Browse",
        Mode::Search => "Search",
        Mode::SelectStatus => "Status",
        Mode::EditRating => "Rating",
        Mode::ConfirmDelete => "Delete",
    };
    let message = app.message.as_deref().unwrap_or("");
    let status = Paragraph::new(Line::from(vec![
        Span::styled(format!(" {mode} "), Style::default().bg(Color::Blue)),
        Span::raw(format!(" {message}")),
    ]));
    frame.render_widget(status, area);
}

fn render_rating_popup(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let area = centered_rect(42, 5, area);
    let paragraph = Paragraph::new(vec![
        Line::from("Rating must be from 0 to 10."),
        Line::from(format!("New rating: {}", app.rating_input)),
    ])
    .block(
        Block::default()
            .title(" Edit rating ")
            .borders(Borders::ALL),
    )
    .alignment(Alignment::Center);

    frame.render_widget(Clear, area);
    frame.render_widget(paragraph, area);
}

fn render_status_popup(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let area = centered_rect(34, 9, area);
    let items = crate::domain::WatchStatus::ALL
        .iter()
        .map(|status| ListItem::new(status.to_string()))
        .collect::<Vec<_>>();
    let mut state = ListState::default();
    state.select(Some(app.status_selected));
    let list = List::new(items)
        .block(
            Block::default()
                .title(" Select status ")
                .borders(Borders::ALL),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    frame.render_widget(Clear, area);
    frame.render_stateful_widget(list, area, &mut state);
}

fn render_delete_popup(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let area = centered_rect(48, 5, area);
    let title = app
        .selected_entry()
        .map(|entry| entry.title.as_str())
        .unwrap_or("selected item");
    let paragraph = Paragraph::new(vec![
        Line::from(format!("Delete {title}?")),
        Line::from("Press y to delete, n or Esc to cancel."),
    ])
    .block(
        Block::default()
            .title(" Confirm delete ")
            .borders(Borders::ALL),
    )
    .alignment(Alignment::Center);

    frame.render_widget(Clear, area);
    frame.render_widget(paragraph, area);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let popup_width = width.min(area.width.saturating_sub(2));
    let popup_height = height.min(area.height.saturating_sub(2));
    let x = area.x + area.width.saturating_sub(popup_width) / 2;
    let y = area.y + area.height.saturating_sub(popup_height) / 2;

    Rect::new(x, y, popup_width, popup_height)
}

fn heading(value: &str) -> Line<'static> {
    Line::from(Span::styled(
        value.to_string(),
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    ))
}

fn title_line(entry: &LibraryEntry) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{} ({})", entry.title, entry.year),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" | ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            entry.status.to_string(),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" | ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{}/10", entry.rating),
            Style::default()
                .fg(rating_color(entry.rating))
                .add_modifier(Modifier::BOLD),
        ),
    ])
}

fn rating_color(rating: u8) -> Color {
    match rating {
        0..=4 => Color::Red,
        5..=7 => Color::Yellow,
        _ => Color::Green,
    }
}

fn label(value: &str) -> Span<'static> {
    Span::styled(
        value.to_string(),
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )
}

fn section(value: &str) -> Line<'static> {
    Line::from(Span::styled(
        value.to_string(),
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD),
    ))
}

fn detail_line(label_text: &str, value: String) -> Line<'static> {
    Line::from(vec![
        label(&format!("{label_text:<12}")),
        Span::raw("  "),
        Span::raw(value),
    ])
}

fn display_opt(value: Option<&str>) -> String {
    value.unwrap_or("Not available").to_string()
}
