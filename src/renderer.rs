use ratatui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Terminal,
};

use crate::{app::App, editor::Editor};

pub fn render<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &App,
    editor: &mut Editor,
) -> Result<(), std::io::Error> {
    let p = app.theme.palette.clone();

    terminal.draw(|frame| {
        let area = frame.area();

        let (explorer_area, main_area) = if app.explorer_visible() {
            let outer = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Length(app.explorer_width), Constraint::Min(1)])
                .split(area);
            (Some(outer[0]), outer[1])
        } else {
            (None, area)
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(app.header_height),
                Constraint::Min(1),
                Constraint::Length(app.footer_height),
            ])
            .split(main_area);

        let header_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(2), Constraint::Length(2)])
            .split(chunks[0]);

        let (editor_area, search_area) = if app.search.visible {
            let body = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Min(1), Constraint::Length(app.search_panel_width)])
                .split(chunks[1]);
            (body[0], Some(body[1]))
        } else {
            (chunks[1], None)
        };

        let visible_lines = (editor_area.height as usize).saturating_sub(2);
        if editor.cursor_row >= editor.scroll + visible_lines {
            editor.scroll = editor.cursor_row.saturating_sub(visible_lines).saturating_add(1);
        }
        if editor.cursor_row < editor.scroll {
            editor.scroll = editor.cursor_row;
        }

        let title = Paragraph::new(Line::from(vec![
            Span::styled(
                " Lumen",
                Style::default().fg(p.title_fg).add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(
                app.file_path.as_deref().unwrap_or("untitled"),
                Style::default().fg(p.fg),
            ),
            Span::styled(
                if app.modified { "  *" } else { "" },
                Style::default().fg(p.modified),
            ),
        ]))
        .style(Style::default().bg(p.title_bg))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(p.border)).title("Lumen"));
        frame.render_widget(title, header_chunks[0]);

        let status = Paragraph::new(Line::from(vec![
            Span::styled(" Cursor: ", Style::default().fg(p.status_fg)),
            Span::styled(
                format!("{},{}", editor.cursor_row + 1, editor.cursor_col + 1),
                Style::default().fg(p.accent),
            ),
            Span::raw("  │  "),
            Span::styled(
                &app.status_message,
                Style::default().fg(p.fg),
            ),
        ]))
        .style(Style::default().bg(p.status_bg))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(p.border)).title("Status"));
        frame.render_widget(status, header_chunks[1]);

        let matches = if app.search.visible && !app.search.query.is_empty() {
            app.highlight_matches(&app.search.query)
        } else {
            Vec::new()
        };

        let body_lines: Vec<Line<'_>> = if app.text().is_empty() {
            vec![
                Line::from(""),
                Line::from(Span::styled(
                    " Welcome to Lumen",
                    Style::default().fg(p.accent2).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "  A comfortable, beginner-friendly text editor.",
                    Style::default().fg(p.fg),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled("    Ctrl+S", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::raw("  Save      "),
                    Span::styled("Ctrl+Q", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::raw("  Quit"),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+F", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::raw("  Find      "),
                    Span::styled("Ctrl+H", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::raw("  Replace"),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+G", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::raw("  Help      "),
                    Span::styled("Ctrl+E", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::raw("  Explorer"),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    "  Start typing to begin editing.",
                    Style::default().fg(p.line_num),
                )),
                Line::from(""),
            ]
        } else {
            let mut lines = Vec::new();
            for (i, text_line) in app.text().lines().enumerate() {
                if app.line_numbers {
                    let num_str = if app.relative_numbers && editor.cursor_row > 0 {
                        let diff = if i < editor.cursor_row {
                            editor.cursor_row - i
                        } else if i > editor.cursor_row {
                            i - editor.cursor_row
                        } else {
                            0
                        };
                        if diff == 0 {
                            format!("{:>4} ", editor.cursor_row + 1)
                        } else {
                            format!("{:>4} ", diff)
                        }
                    } else {
                        format!("{:>4} ", i + 1)
                    };

                    let num_style = if i == editor.cursor_row {
                        Style::default().fg(p.accent).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(p.line_num)
                    };

                    let mut spans: Vec<Span<'_>> = vec![
                        Span::styled(num_str, num_style),
                        Span::raw("│ "),
                    ];

                    if !matches.is_empty() {
                        let line_matches: Vec<&(usize, usize, usize)> = matches.iter()
                            .filter(|(r, _, _)| *r == i)
                            .collect();

                        if line_matches.is_empty() {
                            spans.push(Span::raw(text_line.to_string()));
                        } else {
                            let mut col = 0;
                            for &(_, start, len) in &line_matches {
                                if col < *start {
                                    spans.push(Span::styled(
                                        text_line[col..*start].to_string(),
                                        Style::default().fg(p.fg),
                                    ));
                                }
                                spans.push(Span::styled(
                                    text_line[*start..*start + len].to_string(),
                                    Style::default().bg(p.search_highlight).fg(p.bg).add_modifier(Modifier::BOLD),
                                ));
                                col = start + len;
                            }
                            if col < text_line.len() {
                                spans.push(Span::styled(
                                    text_line[col..].to_string(),
                                    Style::default().fg(p.fg),
                                ));
                            }
                        }
                    } else {
                        spans.push(Span::styled(text_line.to_string(), Style::default().fg(p.fg)));
                    }

                    lines.push(Line::from(spans));
                } else {
                    if !matches.is_empty() {
                        let line_matches: Vec<&(usize, usize, usize)> = matches.iter()
                            .filter(|(r, _, _)| *r == i)
                            .collect();

                        if line_matches.is_empty() {
                            lines.push(Line::from(Span::styled(text_line, Style::default().fg(p.fg))));
                        } else {
                            let mut spans: Vec<Span<'_>> = Vec::new();
                            let mut col = 0;
                            for &(_, start, len) in &line_matches {
                                if col < *start {
                                    spans.push(Span::styled(
                                        text_line[col..*start].to_string(),
                                        Style::default().fg(p.fg),
                                    ));
                                }
                                spans.push(Span::styled(
                                    text_line[*start..*start + len].to_string(),
                                    Style::default().bg(p.search_highlight).fg(p.bg).add_modifier(Modifier::BOLD),
                                ));
                                col = start + len;
                            }
                            if col < text_line.len() {
                                spans.push(Span::styled(
                                    text_line[col..].to_string(),
                                    Style::default().fg(p.fg),
                                ));
                            }
                            lines.push(Line::from(spans));
                        }
                    } else {
                        lines.push(Line::from(Span::styled(text_line, Style::default().fg(p.fg))));
                    }
                }
            }
            lines
        };

        let body_title = if app.line_numbers {
            " Editor (line numbers on) "
        } else {
            " Editor "
        };

        let body = Paragraph::new(body_lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(p.border))
                    .title(Span::styled(
                        body_title,
                        Style::default().fg(p.title_fg).add_modifier(Modifier::BOLD),
                    )),
            )
            .scroll((editor.scroll as u16, 0))
            .style(Style::default().bg(p.bg));
        frame.render_widget(body, editor_area);

        let cursor_col_offset = if app.line_numbers { 8 } else { 1 };
        let cursor_row = editor.cursor_row.saturating_sub(editor.scroll);
        frame.set_cursor_position((
            editor_area.x + cursor_col_offset + editor.cursor_col as u16,
            editor_area.y + 1 + cursor_row as u16,
        ));

        let footer = Paragraph::new(Line::from(vec![
            Span::styled("^S", Style::default().fg(p.shortcut_key)),
            Span::raw(" Save  "),
            Span::styled("^Q", Style::default().fg(p.shortcut_key)),
            Span::raw(" Quit  "),
            Span::styled("^F", Style::default().fg(p.shortcut_key)),
            Span::raw(" Find  "),
            Span::styled("^H", Style::default().fg(p.shortcut_key)),
            Span::raw(" Replace  "),
            Span::styled("^E", Style::default().fg(p.shortcut_key)),
            Span::raw(" Files  "),
            Span::styled("^G", Style::default().fg(p.shortcut_key)),
            Span::raw(" Help"),
        ]))
        .style(Style::default().bg(p.title_bg))
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(p.border)).title("Shortcuts"));
        frame.render_widget(footer, chunks[2]);

        if app.search.visible {
            let search_area = search_area.expect("search_area defined when visible");
            let search_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Length(3),
                    Constraint::Min(1),
                ])
                .split(search_area);

            let query_input = Paragraph::new(Line::from(vec![
                Span::styled(" Find: ", Style::default().fg(p.status_fg)),
                Span::styled(
                    format!("{}█", app.search.query),
                    Style::default().fg(p.accent),
                ),
            ]))
            .style(Style::default().bg(p.title_bg))
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(p.accent)).title("Search"));
            frame.render_widget(query_input, search_chunks[0]);

            if app.search.replace_mode {
                let replace_input = Paragraph::new(Line::from(vec![
                    Span::styled(" Repl: ", Style::default().fg(p.status_fg)),
                    Span::styled(
                        format!("{}█", app.search.replacement),
                        Style::default().fg(p.accent2),
                    ),
                ]))
                .style(Style::default().bg(p.title_bg))
                .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(p.accent2)).title("Replace"));
                frame.render_widget(replace_input, search_chunks[1]);
            }

            let match_info = if app.search.query.is_empty() {
                "Type to search..."
            } else if app.search.total_matches == 0 {
                "No matches"
            } else {
                "Enter: next  Esc: close"
            };
            let info = Paragraph::new(Line::from(Span::styled(
                match_info,
                Style::default().fg(p.line_num),
            )))
            .style(Style::default().bg(p.bg));
            let info_idx = if app.search.replace_mode { 2 } else { 1 };
            if info_idx < search_chunks.len() {
                frame.render_widget(info, search_chunks[info_idx]);
            }
        }

        if app.show_help {
            let popup = centered_rect(60, 60, area);
            frame.render_widget(Clear, popup);
            let help = Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    "  Lumen Keyboard Shortcuts",
                    Style::default().fg(p.accent).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(vec![
                    Span::styled("    Ctrl+S      ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Save file", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+Q      ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Quit editor", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+F      ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Search", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+H      ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Search & Replace", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+E      ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("File explorer", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+G/F1   ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Toggle help", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+Z      ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Undo", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Ctrl+Y      ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Redo", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Arrow keys  ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Move cursor", Style::default().fg(p.fg)),
                ]),
                Line::from(vec![
                    Span::styled("    Esc          ", Style::default().fg(p.shortcut_key).add_modifier(Modifier::BOLD)),
                    Span::styled("Close panels/help", Style::default().fg(p.fg)),
                ]),
                Line::from(""),
            ])
            .style(Style::default().bg(p.bg))
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(p.accent)).title("Help"));
            frame.render_widget(help, popup);
        }

        if let Some(explorer_area) = explorer_area {
            let explorer = app.explorer_entries();
            let selected = app.explorer_selected();
            let root_name = app.explorer_root_name();

            let mut explorer_lines: Vec<Line<'_>> = Vec::new();
            for (i, (name, is_dir)) in explorer.iter().enumerate() {
                let icon = if *is_dir { "📁 " } else { "   " };
                let style = if i == selected {
                    Style::default().fg(p.bg).bg(p.accent).add_modifier(Modifier::BOLD)
                } else if *is_dir {
                    Style::default().fg(p.accent2)
                } else {
                    Style::default().fg(p.fg)
                };
                explorer_lines.push(Line::from(vec![
                    Span::styled(format!("{}{}", icon, name), style),
                ]));
            }

            let explorer_widget = Paragraph::new(explorer_lines)
                .style(Style::default().bg(p.bg))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(p.border))
                        .title(Span::styled(
                            format!(" {} ", root_name),
                            Style::default().fg(p.title_fg).add_modifier(Modifier::BOLD),
                        )),
                );
            frame.render_widget(explorer_widget, explorer_area);
        }
    })?;

    Ok(())
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
