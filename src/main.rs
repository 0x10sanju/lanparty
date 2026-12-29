use std::time::Duration;

use color_eyre::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyModifiers};
use tokio::time::sleep;

use lanparty::app::core::App;
use lanparty::ui::layout::{MIN_HEIGHT, MIN_WIDTH};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();

    let mut app = App::new();

    while !app.should_quit {
        app.drain_events();

        if let Err(err) = app.render(&mut terminal) {
            app.ui_state.error = Some(err);
            break;
        }

        app.tick_sessions();

        if event::poll(Duration::from_millis(16)).unwrap_or(false)
            && let Event::Key(key_event) = event::read()?
        {
            if app.ui_state.error.is_some() {
                app.should_quit = true;
                continue;
            }

            if key_event.code == KeyCode::Char('c') && key_event.modifiers == KeyModifiers::CONTROL
            {
                app.should_quit = true;
                continue;
            }

            let too_small = terminal
                .size()
                .map(|s| s.width < MIN_WIDTH || s.height < MIN_HEIGHT)
                .unwrap_or(false);
            if too_small {
                continue;
            }

            app.handle_key(key_event);
        } else {
            sleep(Duration::from_millis(8)).await;
        }
    }

    app.network.shutdown();
    ratatui::restore();

    if app.ui_state.error.is_some() {
        println!("An error occurred while rendering the terminal.");
    } else {
        println!("Bye from LAN Party!");
    }

    Ok(())
}
