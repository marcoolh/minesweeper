use colored_text::Colorize;

fn display(width: u16, height: u16, map: Vec<u8>, cursor: (u16, u16)) {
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
                0 => print!("{}", (content_a.to_owned() + " " + content_c).on_hex("#cccccc")),
                1 => print!("{}", (content_a.to_owned() + "1" + content_c).on_hex("#4496aa")),
                2 => print!("{}", (content_a.to_owned() + "2" + content_c).on_hex("#44aa66")),
                3 => print!("{}", (content_a.to_owned() + "3" + content_c).on_hex("#44aa66")),
                4 => print!("{}", (content_a.to_owned() + "4" + content_c).on_hex("#c8df49")),
                5 => print!("{}", (content_a.to_owned() + "5" + content_c).on_hex("#d48a19")),
                6 => print!("{}", (content_a.to_owned() + "6" + content_c).on_hex("#d48a19")),
                7 => print!("{}", (content_a.to_owned() + "7" + content_c).on_hex("#a73521")),
                8 => print!("{}", (content_a.to_owned() + "8" + content_c).on_hex("#a73521")),
                9 => print!("{}", (content_a.to_owned() + "*" + content_c).red()),
                _ => {
                    if cell_data < 20 {
                        content_b = "#";
                    }
                    print!("{}", (content_a.to_owned() + content_b + content_c).on_blue());
                }
            }
        }
        println!();
    }
}

fn count_mines(width: u16, height: u16, map: &[u8], x: u16, y: u16) -> u8 {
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
    count
}

fn fill_counts(width: u16, height: u16, map: Vec<u8>) -> Vec<u8> {
    let mut map_filled = map.clone();
    for x in 0..width {
        for y in 0..height {
            if map_filled[(y * width + x) as usize] % 10 == 0 {
                let count = count_mines(width, height, &map_filled.clone(), x, y);
                map_filled[(y * width + x) as usize] += count;
            }
        }        
    }
    map_filled
}

fn generate_map(width: u16, height: u16, density: u8) -> Vec<u8> {
    let mut map = vec![];
    for _x in 0..width {
        for _y in 0..height {
            let a: u8 = rand::random();
            let is_mine: bool = a < density;
            if is_mine {
                map.push(9);//29
            } else {
                map.push(0);//20
            }
        }
    }
    let map_complete = fill_counts(width, height, map);
    map_complete
}

fn main() {
    //TODO: menu, settings
    let dim = (30u16, 20u16);
    let size = dim.0*dim.1;
    let mut map = generate_map(dim.0, dim.1, 30);
    let cursor = (dim.0 / 2, dim.1 / 2);
    display(dim.0, dim.1, map, cursor);    
}



// map :    0       discovered, safe
//          1-8     discovered, n mines around
//          9       discovered, mine
//          10      undiscovered, marked, safe
//          11-18   undiscovered, marked, n mines around
//          19      undiscovered, marked, mine
//          20      undiscovered, safe
//          21-28   undiscovered, n mines around
//          29      undiscovered, mine

// wsad or arrows to move cursor, shift to mark, space to discover

// display
// map generates
// calculate around
// player clicks somewhere (or selects with the cursor)
// remove if mine on click, maybe move it
// propagate