use std::time::Instant;
use std::fs;

#[derive(Debug, Clone, PartialEq, PartialOrd)]
#[repr(usize)]
enum PangramStatus {
    NotEvenClose = 0,
    Imperfect = 1,
    Perfect = 2
}

fn pangram_status(input: &str) -> PangramStatus {
    const ALL_CHARS_MASK: u32 = (1u32 << 26) - 1;
    const ASCII_CASE_MASK: u8 = 0b0010_0000;
    let mut charset = 0u32;
    let mut duplicates = 0u32;
    //Treat the string as bytes to avoid the overhead of utf-8 decoding
    for c in input.as_bytes() {
        //Convert to uppercase
        //This will break non-alphabetic characters, but we will filter them out later anyway
        let uc = c & !ASCII_CASE_MASK;
        //All non-alphabetic characters will get an index >= 26 and will be masked away in the final check using ALL_CHARS_MASK
        let index = uc.wrapping_sub(b'A');
        //Unfortunately, shifting by more than u32::BITS will truncate the right-hand side instead of saturating the result
        //unbounded_shl works around this issue but introduces an internal branch
        let mask = 1u32.unbounded_shl(index as u32);
        duplicates |= charset & mask;
        charset |= mask;
    }

    match charset & ALL_CHARS_MASK == ALL_CHARS_MASK {
        true => match duplicates & ALL_CHARS_MASK != 0 {
            true => PangramStatus::Imperfect,
            false => PangramStatus::Perfect
        }
        false => PangramStatus::NotEvenClose,
    }
}



fn main() {

    let _path = "./list.json";    
 
    let Ok(_contents) = fs::read_to_string(_path) else {
        println!("Failed to read file - aborting");
        return;
    };

    let Ok(_array_of_strings) = serde_json::from_str::<Vec<String>>(&_contents) else {
        println!("Failed to parse file - aborting");
        return;
    };

    let mut _counters: [u16; 3] = [0; 3];

    let _starttime = Instant::now();

    for _v in &_array_of_strings {

        let _state = pangram_status(_v);
        _counters[_state as usize] += 1;

    }

    let _endtime = Instant::now();

    println!("Time taken:                     {:?}", (_endtime - _starttime));
    println!("Amount of non Panagrams:        {:>3}", _counters[PangramStatus::NotEvenClose as usize]);
    println!("Amount of imperfect Panagrams:  {:>3}", _counters[PangramStatus::Imperfect as usize]);
    println!("Amount of perfect Panagrams:    {:>3}", _counters[PangramStatus::Perfect as usize]);
}


