
use crate::app::{App, CurSc, CurEd};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect}, 
    style::{Color, Style}, 
    text::{Line, Span, Text}, 
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap}, 
    Frame
};

const TITLE: &str = 
"     ██╗███████╗ ██████╗ ███╗   ██╗    ███████╗██████╗ ██╗████████╗ ██████╗ ██████╗ 
     ██║██╔════╝██╔═══██╗████╗  ██║    ██╔════╝██╔══██╗██║╚══██╔══╝██╔═══██╗██╔══██╗
     ██║███████╗██║   ██║██╔██╗ ██║    █████╗  ██║  ██║██║   ██║   ██║   ██║██████╔╝
██   ██║╚════██║██║   ██║██║╚██╗██║    ██╔══╝  ██║  ██║██║   ██║   ██║   ██║██╔══██╗
╚█████╔╝███████║╚██████╔╝██║ ╚████║    ███████╗██████╔╝██║   ██║   ╚██████╔╝██║  ██║
 ╚════╝ ╚══════╝ ╚═════╝ ╚═╝  ╚═══╝    ╚══════╝╚═════╝ ╚═╝   ╚═╝    ╚═════╝ ╚═╝  ╚═╝";

pub fn ui(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(frame.area());

    // title block

    let title_block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default());

    let title = Paragraph::new(Text::styled(
            TITLE,
            Style::default().fg(Color::LightGreen),
        ))
        .block(title_block);

    frame.render_widget(title, chunks[0]);

    // list of existing pairs

    let mut list_items = Vec::<ListItem>::new();

    for key in app.pairs.keys() {
        list_items.push(ListItem::new(Line::from(Span::styled(
            format!("{: <25} : {}", key, app.pairs.get(key).unwrap()),
            Style::default().fg(Color::Yellow),
        ))));
    }
    let list = List::new(list_items);

    frame.render_widget(list, chunks[1]);

    // ███╗   ██╗ █████╗ ██╗   ██╗██╗ ██████╗  █████╗ ████████╗██╗ ██████╗ ███╗   ██╗
    // ████╗  ██║██╔══██╗██║   ██║██║██╔════╝ ██╔══██╗╚══██╔══╝██║██╔═══██╗████╗  ██║
    // ██╔██╗ ██║███████║██║   ██║██║██║  ███╗███████║   ██║   ██║██║   ██║██╔██╗ ██║
    // ██║╚██╗██║██╔══██║╚██╗ ██╔╝██║██║   ██║██╔══██║   ██║   ██║██║   ██║██║╚██╗██║
    // ██║ ╚████║██║  ██║ ╚████╔╝ ██║╚██████╔╝██║  ██║   ██║   ██║╚██████╔╝██║ ╚████║
    // ╚═╝  ╚═══╝╚═╝  ╚═╝  ╚═══╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝   ╚═╝   ╚═╝ ╚═════╝ ╚═╝  ╚═══╝
                                                                              
    let current_navigation_text = vec![
        // fisrt half of text
        match app.cur_sc {
            CurSc::Main => Span::styled("Normal Mode", Style::default().fg(Color::Green)),
            CurSc::Editing => Span::styled("Editing Mode", Style::default().fg(Color::Yellow)),
            CurSc::Exiting => Span::styled("Exiting", Style::default().fg(Color::LightRed)),
        }.to_owned(),

        // divider bar
        Span::styled(" | ", Style::default().fg(Color::White)),

        // hints on what the use is editing
        {
            if let Some(editing) = &app.cur_ed {
                match editing {
                    CurEd::Key => Span::styled("Editing Json Key", Style::default().fg(Color::Green)),
                    CurEd::Value => Span::styled("Editing Json Value", Style::default().fg(Color::LightGreen)),
                }
            } else {
                Span::styled("Not Editing Anything", Style::default().fg(Color::DarkGray))
            }
        }
    ];

    let mode_footer = Paragraph::new(Line::from(current_navigation_text))
        .block(Block::default().borders(Borders::ALL));

    let current_keys_hint = {
        match app.cur_sc {
            CurSc::Main => Span::styled("(q) to quit / (e) to make new pair", Style::default().fg(Color::Red)),
            CurSc::Editing => Span::styled("(ESC) to cancel/(Tab) to switch boxes/enter to complete", Style::default().fg(Color::Red)),
            CurSc::Exiting => Span::styled("(q) to quit / (e) to make new pair", Style::default().fg(Color::Red)),
        }
    };

    // render footer

    let key_notes_footer = Paragraph::new(Line::from(current_keys_hint))
        .block(Block::default().borders(Borders::ALL));

    let footer_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[2]);

    frame.render_widget(mode_footer, footer_chunks[0]);
    frame.render_widget(key_notes_footer, footer_chunks[1]);

    // ██████╗  ██████╗ ██████╗ ██╗   ██╗██████╗ 
    // ██╔══██╗██╔═══██╗██╔══██╗██║   ██║██╔══██╗
    // ██████╔╝██║   ██║██████╔╝██║   ██║██████╔╝
    // ██╔═══╝ ██║   ██║██╔═══╝ ██║   ██║██╔═══╝ 
    // ██║     ╚██████╔╝██║     ╚██████╔╝██║     
    // ╚═╝      ╚═════╝ ╚═╝      ╚═════╝ ╚═╝     

    if let Some(editing) = &app.cur_ed {
        let popup_block = Block::default()
            .title("Enter a key-value pair")
            .borders(Borders::NONE)
            .style(Style::default().bg(Color::DarkGray));

        let area = centered_rect(60, 25, frame.area());
        frame.render_widget(popup_block, area);

        // popup contents

        let popup_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .margin(1)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        let mut key_block = Block::default().title("Key").borders(Borders::ALL);
        let mut value_block = Block::default().title("Value").borders(Borders::ALL);

        let active_style = Style::default().bg(Color::LightMagenta).fg(Color::Black);

        match editing {
            CurEd::Key => key_block = key_block.style(active_style),
            CurEd::Value => value_block = value_block.style(active_style),
        };

        let key_text = Paragraph::new(app.key_input.clone()).block(key_block);
        frame.render_widget(key_text, popup_chunks[0]);


        let value_text = Paragraph::new(app.value_input.clone()).block(value_block);
        frame.render_widget(value_text, popup_chunks[1]);
    }

    // ███████╗██╗  ██╗██╗████████╗██╗███╗   ██╗ ██████╗ 
    // ██╔════╝╚██╗██╔╝██║╚══██╔══╝██║████╗  ██║██╔════╝ 
    // █████╗   ╚███╔╝ ██║   ██║   ██║██╔██╗ ██║██║  ███╗
    // ██╔══╝   ██╔██╗ ██║   ██║   ██║██║╚██╗██║██║   ██║
    // ███████╗██╔╝ ██╗██║   ██║   ██║██║ ╚████║╚██████╔╝
    // ╚══════╝╚═╝  ╚═╝╚═╝   ╚═╝   ╚═╝╚═╝  ╚═══╝ ╚═════╝ 
    
    if let CurSc::Exiting = &app.cur_sc {
        frame.render_widget(Clear, frame.area());
        let popup_block = Block::default()
            .title("Y/N")
            .borders(Borders::NONE)
            .style(Style::default().bg(Color::DarkGray));

        let exit_text = Text::styled(
            "Would you like to output the buffer as json? (y/n)", 
            Style::default().fg(Color::Red),
        );

        let exit_paragraph = Paragraph::new(exit_text)
            .block(popup_block)
            .wrap(Wrap { trim: false });

        let area = centered_rect(60, 25, frame.area());
        frame.render_widget(exit_paragraph, area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]

}
