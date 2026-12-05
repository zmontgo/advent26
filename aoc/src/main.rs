use std::{
  io::{self, IsTerminal},
  time::Instant,
};

use clap::Parser;
use common::Input;
use crossterm::{
  cursor,
  event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode,
    KeyModifiers,
  },
  execute,
  style::Print,
  terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

/// Run an Advent of Code solution against input read from stdin.
#[derive(Parser)]
#[command(name = "day", bin_name = "day")]
struct Cli {
  /// Which day to run
  day: u8,
}

fn main() {
  let cli = Cli::parse();
  let day = cli.day;

  let solve = match day {
    1 => day_1::solve,
    d => {
      eprintln!("day {d} is not implemented");
      std::process::exit(1);
    }
  };

  // An interactive paste prompt on a terminal, otherwise all of stdin (so
  // `day 1 < input.txt` works).
  let interactive = io::stdin().is_terminal();
  let read = if interactive {
    prompt_input(day)
  } else {
    io::read_to_string(io::stdin()).map(Some)
  };

  let input = match read {
    Ok(Some(raw)) => Input::new(raw),
    Ok(None) => {
      eprintln!("{DIM}Day {day} cancelled{RESET}");
      std::process::exit(130);
    }
    Err(err) => {
      eprintln!("failed to read input: {err}");
      std::process::exit(1);
    }
  };

  let started = Instant::now();
  let answer = solve(&input);
  let elapsed = started.elapsed();

  if interactive {
    let lines = input.raw().lines().count();
    eprintln!(
      "{GREEN}✓{RESET} {BOLD}Day {day}{RESET} {DIM}· {lines} lines · solved \
       in {elapsed:.1?}{RESET}"
    );
  }

  if io::stdout().is_terminal() {
    println!("\n  {CYAN}▌{RESET} {BOLD}{answer}{RESET}\n");
  } else {
    println!("{answer}");
  }
}

const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const REVERSE: &str = "\x1b[7m";
const CYAN: &str = "\x1b[36m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RESET: &str = "\x1b[0m";

/// Puts the terminal into paste-capture mode until dropped: alternate screen
/// (so the preview disappears afterwards), raw mode, and bracketed paste (so
/// a multi-line paste arrives as a single event).
struct PasteScreen;

impl PasteScreen {
  fn enter() -> io::Result<Self> {
    terminal::enable_raw_mode()?;
    let screen = Self;
    execute!(
      io::stderr(),
      EnterAlternateScreen,
      EnableBracketedPaste,
      cursor::Hide
    )?;
    Ok(screen)
  }
}

impl Drop for PasteScreen {
  fn drop(&mut self) {
    let _ = execute!(
      io::stderr(),
      cursor::Show,
      DisableBracketedPaste,
      LeaveAlternateScreen
    );
    let _ = terminal::disable_raw_mode();
  }
}

/// Prompts for the puzzle input. Returns `None` if the user cancels.
fn prompt_input(day: u8) -> io::Result<Option<String>> {
  let _screen = PasteScreen::enter()?;
  let mut pasted: Option<String> = None;

  loop {
    draw(day, pasted.as_deref())?;

    match event::read()? {
      Event::Paste(text) if !text.trim().is_empty() => {
        // Terminals send pasted line breaks as carriage returns.
        pasted = Some(text.replace("\r\n", "\n").replace('\r', "\n"));
      }
      Event::Key(key) => match key.code {
        KeyCode::Enter if pasted.is_some() => return Ok(pasted),
        KeyCode::Esc => return Ok(None),
        KeyCode::Char('c' | 'd')
          if key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
          return Ok(None);
        }
        _ => {}
      },
      _ => {}
    }
  }
}

/// Screen rows used by everything except the preview's input lines.
const CHROME_ROWS: usize = 13;

/// Redraws the whole paste screen: header, input preview, and key hints.
fn draw(day: u8, pasted: Option<&str>) -> io::Result<()> {
  let (cols, rows) = terminal::size()?;
  let mut frame = banner(day);
  // The placeholder line sits directly below the banner.
  let prompt_row = frame.lines().count() as u16;

  match pasted {
    None => {
      frame += &format!("  {CYAN}❯{RESET} {DIM}waiting for paste…{RESET}\n\n");
      frame += &format!("  {REVERSE} Ctrl-C {RESET} {DIM}cancel{RESET}\n");
    }
    Some(text) => {
      frame += &preview(text, cols as usize, rows as usize);
      frame += &format!(
        "\n  {REVERSE} Enter {RESET} {DIM}run{RESET}   {REVERSE} Ctrl-C \
         {RESET} {DIM}cancel{RESET}   {DIM}paste again to replace{RESET}\n"
      );
    }
  }

  execute!(
    io::stderr(),
    cursor::MoveTo(0, 0),
    terminal::Clear(terminal::ClearType::All),
    // Raw mode needs explicit carriage returns.
    Print(frame.replace('\n', "\r\n"))
  )?;

  // While waiting, park the real cursor on the start of the placeholder text
  // (after the indent and "❯ "); hide it once there is a preview.
  if pasted.is_none() {
    execute!(io::stderr(), cursor::MoveTo(4, prompt_row), cursor::Show)
  } else {
    execute!(io::stderr(), cursor::Hide)
  }
}

/// The header panel at the top of the paste screen.
fn banner(day: u8) -> String {
  const WIDTH: usize = 44;
  let rule = "─".repeat(WIDTH);
  let inner = WIDTH - 2;
  let title = format!("Day {day}");
  let hint = "Paste your puzzle input";

  format!(
    "\n  {YELLOW}★{RESET} {BOLD}{GREEN}Advent of Code{RESET} \
     {YELLOW}★{RESET}\n  {DIM}╭{rule}╮{RESET}\n  {DIM}│{RESET}  \
     {BOLD}{CYAN}{title:<inner$}{RESET}{DIM}│{RESET}\n  {DIM}│{RESET}  \
     {hint:<inner$}{DIM}│{RESET}\n  {DIM}╰{rule}╯{RESET}\n\n"
  )
}

/// A line-numbered preview of the pasted input, cut to fit the screen.
fn preview(text: &str, cols: usize, rows: usize) -> String {
  let total = text.lines().count();
  let visible = rows.saturating_sub(CHROME_ROWS).max(3);
  let gutter = total.to_string().len();
  // Indent, line number, " │ ", and one spare column.
  let width = cols.saturating_sub(gutter + 6).max(1);
  let mut out = String::new();

  for (index, line) in text.lines().take(visible).enumerate() {
    let number = index + 1;
    let shown: String = line.chars().take(width).collect();
    let cut = if line.chars().count() > width { "…" } else { "" };
    out +=
      &format!("  {DIM}{number:>gutter$} │{RESET} {shown}{DIM}{cut}{RESET}\n");
  }

  if total > visible {
    let more = total - visible;
    out += &format!("  {DIM}{:>gutter$} ┆ … {more} more lines{RESET}\n", "");
  }

  out += &format!(
    "\n  {GREEN}✓{RESET} {BOLD}{total} lines{RESET} {DIM}· {} bytes{RESET}\n",
    text.len()
  );
  out
}
