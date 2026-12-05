use std::io::{stdout, Write, Result};
use crossterm::{
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    ExecutableCommand,
    terminal,
    event::{self, Event, KeyCode, KeyEvent}
};
use std::sync::mpsc;
use std::thread::spawn;


fn display(width: u16, height: u16, map: &Vec<u16>, size: &usize, cursor: (u16, u16)) -> Result<()> {
    print!("There are {} mines total, {} remaining.\r\n", map[*size], map[*size+1]);
    for y in 0..height {
        for x in 0..width {
            let mut content_a = " ";
            let mut content_b = " ";
            let mut content_c = " ";
            let cell_data = map[(y * width + x) as usize];
            if cursor == (x, y) {
                content_a = ">";
                content_c = "<";
            }
            match cell_data {
                0 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::White))?
                        .execute(Print(content_a.to_owned() + " " + content_c))?
                        .execute(ResetColor)?;
                },
                1 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 68, g: 150, b: 170}))?
                        .execute(Print(content_a.to_owned() + "1" + content_c))?
                        .execute(ResetColor)?;
                },
                2 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 68, g: 170, b: 102}))?
                        .execute(Print(content_a.to_owned() + "2" + content_c))?
                        .execute(ResetColor)?;
                },
                3 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 68, g: 170, b: 102}))?
                        .execute(Print(content_a.to_owned() + "3" + content_c))?
                        .execute(ResetColor)?;
                },
                4 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 200, g: 223, b: 73}))?
                        .execute(Print(content_a.to_owned() + "4" + content_c))?
                        .execute(ResetColor)?;
                },
                5 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 212, g: 138, b: 25}))?
                        .execute(Print(content_a.to_owned() + "5" + content_c))?
                        .execute(ResetColor)?;
                },
                6 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 212, g: 138, b: 25}))?
                        .execute(Print(content_a.to_owned() + "6" + content_c))?
                        .execute(ResetColor)?;
                },
                7 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 167, g: 53, b: 33}))?
                        .execute(Print(content_a.to_owned() + "7" + content_c))?
                        .execute(ResetColor)?;
                },
                8 => {
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 167, g: 53, b: 33}))?
                        .execute(Print(content_a.to_owned() + "8" + content_c))?
                        .execute(ResetColor)?;
                },
                9 => {
                    stdout()
                        .execute(SetForegroundColor(Color::Rgb {r: 255, g: 53, b: 33}))?
                        .execute(Print(content_a.to_owned() + "*" + content_c))?
                        .execute(ResetColor)?;
                }
                _ => {
                    if cell_data >= 20 {
                        content_b = "#";
                    }
                    // print!("{}", (content_a.to_owned() + content_b + content_c).on_blue());
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 71, g: 120, b: 245}))?
                        .execute(Print(content_a.to_owned() + content_b + content_c))?
                        .execute(ResetColor)?;
                }
            }
        }
        print!("\r\n");
    }
    Ok(())
}

fn count_mines(width: u16, height: u16, map: &[u16], x: u16, y: u16) -> Result<u16> {
    let mut count = 0;
    for dx in -1i16..=1 {
        for dy in -1i16..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let cx = x as i16 + dx;
            let cy = y as i16 + dy;
            if cx < 0 || cx >= width as i16 || cy < 0 || cy >= height as i16 {
                continue;
            }
            if map[(cy * width as i16 + cx) as usize] % 10 == 9 {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn fill_counts(width: u16, height: u16, map: &mut Vec<u16>) -> Result<()> {
    for x in 0..width {
        for y in 0..height {
            if map[(y * width + x) as usize] % 10 == 0 {
                let count = count_mines(width, height, &map, x, y)?;
                map[(y * width + x) as usize] += count;
            }
        }        
    }
    Ok(())
}

fn generate_map(width: u16, height: u16, density: u8) -> Result<Vec<u16>> {
    let mut map = vec![];
    let mut mine_count: u16 = 0;
    for _x in 0..width {
        for _y in 0..height {
            let a: u8 = rand::random();
            let is_mine: bool = a < density;
            if is_mine {
                map.push(19);//19
                mine_count += 1;
            } else {
                map.push(0);//10
            }
        }
    }
    map.push(mine_count);
    map.push(mine_count);
    fill_counts(width, height, &mut map)?;
    Ok(map)
}

fn kb_listen(tx: mpsc::Sender<Event>) {
    loop {
        match event::read().unwrap() {
            Event::Key(key) => {
                if tx.send(Event::Key(key)).is_err() {
                    break; // receiver is gone, stop listening
                }
            }
            _ => {}
        }
    }
}


fn main() -> Result<()> {
    terminal::enable_raw_mode()?;
    let (tx, rx) = mpsc::channel::<Event>();
    spawn(move || kb_listen(tx));

    let _ = stdout().flush();
    //TODO: menu, settings
    let dim = (5u16, 5u16);
    let size: usize = (dim.0 * dim.1).into();
    let map = generate_map(dim.0, dim.1, 40)?;
    let mut cursor = (dim.0 / 2, dim.1 / 2);
    print!("{:?}\r\n", map);
    let _ = display(dim.0, dim.1, &map, &size, cursor);

    while let Ok(event) = rx.recv() {
        if let Event::Key(key) = event {
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('w') => {
                    if cursor.1 > 0 {
                        cursor.1 -= 1;
                    }
                },
                KeyCode::Char('a') => {
                    if cursor.0 > 0 {
                        cursor.0 -= 1;
                    }
                },
                KeyCode::Char('s') => {
                    if cursor.1 < dim.1 - 1 {
                        cursor.1 += 1;
                    }
                },
                KeyCode::Char('d') => {
                    if cursor.0 < dim.0 - 1 {
                        cursor.0 += 1;
                    }
                },
                _ => todo!()
            }
        }
        let _ = display(dim.0, dim.1, &map, &size, cursor);
    }

    terminal::disable_raw_mode()?;
    Ok(())
}



// map :    0       discovered, safe
//          1-8     discovered, n mines around
//          9       discovered, mine
//          10      undiscovered, safe
//          11-18   undiscovered, n mines around
//          19      undiscovered, mine
//          20      undiscovered, marked, safe
//          21-28   undiscovered, marked, n mines around
//          29      undiscovered, marked, mine

// wsad or arrows to move cursor, shift to mark, space to discover

// map generates
// calculate around
// display
// player clicks somewhere (or selects with the cursor)
// remove if mine on click, maybe move it
// propagate