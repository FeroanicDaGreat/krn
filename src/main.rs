use crossterm::{
    cursor::{self, MoveToColumn, MoveToNextLine},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::Command;

fn main() -> io::Result<()> {
    let username = env::var("USERNAME").unwrap_or_else(|_| "user".to_string());
    let mut stdout = io::stdout();

    // Cold boot terminal cleanup
    terminal::enable_raw_mode()?;
    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
    terminal::disable_raw_mode()?;

    println!("Windows PowerShell (krn Enhanced Shell Engine)");
    println!("Copyright (C) Microsoft Corporation. All rights reserved.");
    println!();
    println!("=======================================================");
    println!(" krn terminal layout engine [Version 0.1.0]");
    println!(" [TAB] Fancy Dropdown Menu | [F2] Toggle Auto-Fill");
    println!("=======================================================");
    println!();

    let prompt = format!("PS C:\\Users\\{}> ", username);

    let mut input_buffer = String::new();
    let mut autofill_enabled = true;
    
    let mut menu_active = false;
    let mut matches: Vec<String> = Vec::new();
    let mut selected_index = 0;

    loop {
        // ULTIMATE FIX: Move cursor to column 0, and aggressively wipe the entire line clean!
        execute!(stdout, MoveToColumn(0), Clear(ClearType::CurrentLine))?;
        print!("{}", prompt);
        
        // Paint our highlighted words onto the freshly vacuumed line matrix
        for token in input_buffer.split_inclusive(char::is_whitespace) {
            let trimmed = token.trim();
            if trimmed.parse::<i64>().is_ok() || trimmed.parse::<f64>().is_ok() {
                execute!(stdout, SetForegroundColor(Color::Cyan), Print(token))?;
            } else if trimmed.starts_with('"') || trimmed.starts_with('\'') {
                execute!(stdout, SetForegroundColor(Color::Green), Print(token))?;
            } else if ["function", "if", "else", "for", "while", "return", "cd", "ls", "dir", "exit"].contains(&trimmed) {
                execute!(stdout, SetForegroundColor(Color::Magenta), Print(token))?;
            } else {
                execute!(stdout, SetForegroundColor(Color::White), Print(token))?;
            }
        }
        execute!(stdout, ResetColor)?;
        stdout.flush()?;

        // Paint the interactive menu box cleanly underneath the text prompt row
        if menu_active && !matches.is_empty() {
            execute!(stdout, cursor::SavePosition)?; 
            print!("\n\r\x1b[90m┌── Suggestions ────────────────────────────────────┐\x1b[0m");
            for (i, item) in matches.iter().enumerate() {
                if i == selected_index {
                    print!("\n\r\x1b[90m│\x1b[0m \x1b[44m\x1b[37m ➔ {} \x1b[0m", item);
                } else {
                    print!("\n\r\x1b[90m│\x1b[0m   ➔ \x1b[33m{}\x1b[0m", item);
                }
            }
            print!("\n\r\x1b[90m└── [Tab / Arrows] Navigate | [Enter] Confirm ──────┘\x1b[0m");
            execute!(stdout, cursor::RestorePosition)?;
            stdout.flush()?;
        }

        // Lock keyboard focus for raw input capture
        terminal::enable_raw_mode()?;
        let raw_event = event::read();
        terminal::disable_raw_mode()?;

        if let Ok(Event::Key(KeyEvent { code, kind, .. })) = raw_event {
            // Drop duplicate release hooks sent by modern Windows Terminal backends
            if kind == KeyEventKind::Release {
                continue;
            }

            match code {
                KeyCode::Char(c) => {
                    menu_active = false;
                    input_buffer.push(c);
                }
                KeyCode::Backspace => {
                    menu_active = false;
                    input_buffer.pop();
                    // Explicitly wipe the character behind cursor position manually
                    execute!(stdout, Print("\x08 \x08"))?;
                }
                KeyCode::F(2) => {
                    autofill_enabled = !autofill_enabled;
                    menu_active = false;
                    execute!(stdout, MoveToNextLine(1), MoveToColumn(0))?;
                    if autofill_enabled {
                        println!("[krn system]: Dropdown Auto-Fill ON");
                    } else {
                        println!("[krn system]: Dropdown Auto-Fill OFF");
                    }
                }
                KeyCode::Tab => {
                    if !autofill_enabled { continue; }

                    if menu_active && !matches.is_empty() {
                        selected_index = (selected_index + 1) % matches.len();
                    } else {
                        let last_word = input_buffer.split_whitespace().last().unwrap_or("").to_lowercase();
                        matches.clear();
                        if let Ok(entries) = fs::read_dir(".") {
                            for entry in entries.flatten() {
                                if let Some(name) = entry.file_name().to_str() {
                                    if name.to_lowercase().starts_with(&last_word) {
                                        matches.push(name.to_string());
                                    }
                                }
                            }
                        }
                        if !matches.is_empty() {
                            menu_active = true;
                            selected_index = 0;
                        }
                    }
                }
                KeyCode::Down => {
                    if menu_active && !matches.is_empty() {
                        selected_index = (selected_index + 1) % matches.len();
                    }
                }
                KeyCode::Up => {
                    if menu_active && !matches.is_empty() {
                        if selected_index == 0 {
                            selected_index = matches.len() - 1;
                        } else {
                            selected_index -= 1;
                        }
                    }
                }
                KeyCode::Enter => {
                    if menu_active && !matches.is_empty() {
                        if let Some(last_word) = input_buffer.split_whitespace().last() {
                            let len_to_remove = last_word.len();
                            for _ in 0..len_to_remove { input_buffer.pop(); }
                        }
                        input_buffer.push_str(&matches[selected_index]);
                        menu_active = false;
                    } else {
                        let command_to_run = input_buffer.trim().to_string();
                        input_buffer.clear();
                        
                        execute!(stdout, MoveToNextLine(1), MoveToColumn(0))?;

                        if command_to_run == "exit" {
                            break;
                        }
                        if command_to_run.is_empty() {
                            continue;
                        }

                        let _ = Command::new("powershell")
                            .arg("-NoProfile")
                            .arg("-Command")
                            .arg(&command_to_run)
                            .status();

                        execute!(stdout, MoveToNextLine(1))?;
                    }
                }
                KeyCode::Esc => {
                    menu_active = false;
                }
                _ => {}
            }
        }
    }
    Ok(())
}