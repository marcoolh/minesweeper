use std::io::{stdout, Write, Result};
use crossterm::{
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    ExecutableCommand,
    terminal::{self, Clear, ClearType},
    execute,
    cursor,
    event::{self, Event, KeyCode}
};
use std::sync::mpsc;
use std::thread::spawn;


fn clear_screen() -> Result<()> {
    execute!(
        stdout(),
        Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )?;
    Ok(())
}

fn display(width: u16, height: u16, map: &Vec<u16>, cursor: (u16, u16)) -> Result<()> {
    let size = (width * height) as usize;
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
                        .execute(SetForegroundColor(Color::Black))?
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
                        // different fgc
                    }
                    stdout()
                        .execute(SetBackgroundColor(Color::Rgb {r: 71, g: 120, b: 245}))?
                        // .execute(SetForegroundColor(fgc))?
                        .execute(Print(content_a.to_owned() + content_b + content_c))?
                        .execute(ResetColor)?;
                }
            }
        }
        print!("\r\n");
    }
    print!("There are {} mines total, {} remaining.\r\n", map[size], remaining(map, size));
    print!("Use WASD to move, E to mark a tile, SPACE to discover a tile\r\n");
    print!("Press C to check.\r\n");
    print!("Q to quit.\r\n");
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
                map.push(10);//10
            }
        }
    }
    map.push(mine_count);
    Ok(map)
}

fn reveal_tile(width: u16, height: u16, map: &mut Vec<u16>, x: u16, y: u16) -> Result<()> {
    let idx = (y * width + x) as usize;
    if map[idx] <= 9 || map[idx] >= 20 {
        return Ok(());
    }
    map[idx] -= 10;
    if map[idx] == 0 {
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
                reveal_tile(width, height, map, cx as u16, cy as u16)?;
            }
        }
    }
    Ok(())
}

fn kb_listen(tx: mpsc::Sender<Event>) {
    loop {
        match event::read().unwrap() {
            Event::Key(key) => {
                if tx.send(Event::Key(key)).is_err() {
                    break;
                }
            }
            _ => {}
        }
    }
}

fn remaining(map: &[u16], size: usize) -> u16 {
    let flags = map[..size].iter().filter(|&&c| c >= 20).count() as u16;
    map[size].saturating_sub(flags)
}

fn check_game(map: &[u16], size: usize) -> bool {
    (0..size).all(|i| (map[i] % 10 == 9) == (map[i] >= 20))
}

fn game_loop(dim: (u16, u16), map: &mut Vec<u16>, cursor: &mut (u16, u16), rx: mpsc::Receiver<Event>) -> Result<i8>{
    let size: usize = (dim.0 * dim.1).into();
    let mut moves = 0;

    while let Ok(event) = rx.recv() {
        clear_screen()?;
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
                KeyCode::Char('e') => {
                    let idx = (cursor.1 * dim.0 + cursor.0) as usize;
                    if map[idx] >= 20 {
                        map[idx] -= 10;
                    } else if map[idx] >= 10 && remaining(map, size) > 0 {
                        map[idx] += 10;
                    }
                },
                KeyCode::Char('c') => {
                    if check_game(map, size) {
                        return Ok(1);
                    }
                    print!("The game is not complete, {} mines left to find.\r\n", remaining(map, size));
                },
                KeyCode::Char(' ') => {
                    let idx = (cursor.1 * dim.0 + cursor.0) as usize;
                    if map[idx] >= 20 {
                        display(dim.0, dim.1, map, *cursor)?;
                        continue; // flagged tiles can't be discovered
                    }
                    if moves == 0 {
                        if map[idx] % 10 == 9 {
                            map[idx] = 10; // no mine on 1st move
                            map[size] -= 1;
                        }
                        fill_counts(dim.0, dim.1, map)?;
                    }
                    reveal_tile(dim.0, dim.1, map, cursor.0, cursor.1)?;
                    if map[idx] == 9 {
                        for i in 0..size {
                            if map[i] % 10 == 9 {
                                map[i] = 9;
                            }
                        }
                        return Ok(2);
                    }
                    moves += 1;
                },
                _ => {
                    clear_screen()?;
                    display(dim.0, dim.1, map, *cursor)?;
                }
            }
            display(dim.0, dim.1, map, *cursor)?;
        }
    }
    return Ok(0);
}

fn menu(rx: &mpsc::Receiver<Event>) -> Result<i8> {
    let mut selection: i8 = 0;
    clear_screen()?;
    stdout()
        .execute(Print("Choose difficulty\r\n"))?
        .execute(ResetColor)?;
    stdout()
        .execute(SetForegroundColor(if selection == 0 {Color::Cyan} else {Color::Reset}))?
        .execute(Print("Easy\r\n"))?
        .execute(ResetColor)?;
    stdout()
        .execute(SetForegroundColor(if selection == 1 {Color::Yellow} else {Color::Reset}))?
        .execute(Print("Medium\r\n"))?
        .execute(ResetColor)?;
    stdout()
        .execute(SetForegroundColor(if selection == 2 {Color::Red} else {Color::Reset}))?
        .execute(Print("Hard\r\n"))?
        .execute(ResetColor)?;
    stdout()
        .execute(SetForegroundColor(if selection == 3 {Color::Magenta} else {Color::Reset}))?
        .execute(Print("Quit\r\n"))?
        .execute(ResetColor)?;
    while let Ok(event) = rx.recv() {
        if let Event::Key(key) = event {
            match key.code {
                KeyCode::Up => {
                    if selection > 0 {
                        selection -= 1;
                    }
                },
                KeyCode::Down => {
                    if selection < 3 {
                        selection += 1;
                    }
                },
                KeyCode::Enter => {
                    clear_screen()?;
                    return Ok(selection);
                },
                _ => continue
            }
        }
        clear_screen()?;
        stdout()
            .execute(Print("Choose difficulty\r\n"))?
            .execute(ResetColor)?;
        stdout()
            .execute(SetForegroundColor(if selection == 0 {Color::Cyan} else {Color::Reset}))?
            .execute(Print("Easy\r\n"))?
            .execute(ResetColor)?;
        stdout()
            .execute(SetForegroundColor(if selection == 1 {Color::Yellow} else {Color::Reset}))?
            .execute(Print("Medium\r\n"))?
            .execute(ResetColor)?;
        stdout()
            .execute(SetForegroundColor(if selection == 2 {Color::Red} else {Color::Reset}))?
            .execute(Print("Hard\r\n"))?
            .execute(ResetColor)?;
        stdout()
            .execute(SetForegroundColor(if selection == 3 {Color::Magenta} else {Color::Reset}))?
            .execute(Print("Quit\r\n"))?
            .execute(ResetColor)?;
    
    }
    Ok(3)
}

fn get_settings(difficulty: i8) -> Result<Vec<u16>> {
    let settings = vec![(10*difficulty) as u16, (5*difficulty) as u16, (30 * difficulty) as u16];
    return Ok(settings);
}

fn main() -> Result<()> {
    terminal::enable_raw_mode()?;
    let (tx, rx) = mpsc::channel::<Event>();
    spawn(move || kb_listen(tx));

    stdout().flush()?;
    let select = menu(&rx)?;

    if select != 3 {
        let settings = get_settings(select+1)?;
        let dim = (settings[0], settings[1]);
        let amount = settings[2] as u8;    // 0-255
        let mut map = generate_map(dim.0, dim.1, amount)?;
        let mut cursor = (dim.0 / 2, dim.1 / 2);
        display(dim.0, dim.1, &map, cursor)?;
        
        let status = game_loop(dim, &mut map, &mut cursor, rx)?;

        display(dim.0, dim.1, &map, cursor)?;

        if status == 1 {
            print!("\r\nYou won !\r\n");
        } else if status == 2 {
            print!("\r\nYou have unfortunately been obliterated by a mine.\r\n");
            //TODO: more death messages
        } else if status == -1 {
            print!("Error");
        }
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