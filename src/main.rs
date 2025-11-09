// #![allow(unused)]

use ratatui::{
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen}
    },
    backend::{Backend, CrosstermBackend},
    Terminal
};

use std::{io, error::Error};

use crate::app::{App, CurEd, CurSc};
use crate::ui::ui;

mod ui;
mod app;

fn main() -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stderr = io::stderr();
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    //Application post run steps
    //restore terminal to previous state
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    // handle output/err printing
    match res {
        Ok(do_print) => if do_print { app.print_json()?; },
        Err(e) => println!("{e:?}"),
    };

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<bool> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Release { continue; }
            match app.cur_sc {
                CurSc::Main => match key.code {
                    KeyCode::Char('e') => {
                        app.cur_sc = CurSc::Editing;
                        app.cur_ed = Some(CurEd::Key);
                    }
                    KeyCode::Char('q') => app.cur_sc = CurSc::Exiting,
                    _ => {}
                }
                CurSc::Exiting => match key.code {
                    KeyCode::Char('y') => return Ok(true),
                    KeyCode::Char('n') | KeyCode::Char('q') => return Ok(false),
                    _ => {}
                }
                CurSc::Editing if key.kind == KeyEventKind::Press => {
                    match key.code {
                        KeyCode::Enter => {
                            if let Some(editing) = &app.cur_ed {
                                match editing {
                                    CurEd::Key => app.toggle_editing(),
                                    CurEd::Value => {
                                        app.save_key_value();
                                        app.cur_sc = CurSc::Main;
                                    }
                                }
                            }
                        }
                        KeyCode::Backspace => {
                            if let Some(editing) = &app.cur_ed {
                                match editing {
                                    CurEd::Key => { app.key_input.pop(); }
                                    CurEd::Value => { app.value_input.pop(); }
                                }
                            }
                        }
                        KeyCode::Esc => {
                            app.cur_sc = CurSc::Main;
                            app.cur_ed = None;
                        }
                        KeyCode::Tab => { app.toggle_editing(); }
                        KeyCode::Char(value) => {
                            if let Some(editing) = &app.cur_ed {
                                match editing {
                                    CurEd::Key => app.key_input.push(value),
                                    CurEd::Value => app.value_input.push(value),
                                }
                            }
                        },
                        _ => {},
                    } 
                },
                _ => {}
            }
        }
    }
}


// ██████╗  ██████╗███████╗███████╗    ██╗██╗██╗                                
// ██╔══██╗██╔════╝██╔════╝██╔════╝    ██║██║██║                                
// ██████╔╝██║     ███████╗█████╗      ██║██║██║                                
// ██╔══██╗██║     ╚════██║██╔══╝      ██║██║██║                                
// ██████╔╝╚██████╗███████║███████╗    ██║██║██║                                
// ╚═════╝  ╚═════╝╚══════╝╚══════╝    ╚═╝╚═╝╚═╝                                
