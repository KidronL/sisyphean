use std::io::{ self, Read };
use crossterm::terminal::enable_raw_mode;
use crossterm::terminal::disable_raw_mode;

fn main() {
    //.unwrap() is used to trigger a panic! if some value is expected and None or an Err is received, but return the inner value if Some or Ok are recieved
    enable_raw_mode().unwrap();
    for b in io::stdin().bytes() {
        let c = b.unwrap() as char;
        println!("{}", c);
        if c == 'q' {
            disable_raw_mode().unwrap();
            break;
        } 
    }
}
