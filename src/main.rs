use exitcode;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::process;

struct Beams {
    beam_indexes: Vec<usize>,
}

impl Beams {
    /// returns amount of beams after next itteration
    fn next(&mut self, slice: &Vec<MapType>) -> usize {
        for i in 0..self.beam_indexes.len() {
            if let MapType::Splitter = slice[self.beam_indexes[i]] {
                self.split_beam(self.beam_indexes[i]);
            }
        }
        self.beam_indexes.len()
    }

    // returns (amount splitted, amount of paths after)
    fn next_indexed(&mut self, slice: &Vec<usize>) -> (usize, usize) {
        let mut counter = 0;
        for i in 0..slice.len() {
            if self.split_beam(slice[i]) {
                counter += 1;
            }
        }
        (counter, self.beam_indexes.len())
    }

    fn split_beam(&mut self, index: usize) -> bool {
        if !self.beam_indexes.contains(&index) {
            return false;
        }
        let beam_index= self.beam_indexes.iter().enumerate().find(|i| *i.1 == index).unwrap().0;
        self.beam_indexes.remove(beam_index);
        if index != 0 {
            self.add_beam(index - 1);
        }
        self.add_beam(index + 1);
        return true;
    }
    fn add_beam(&mut self, index: usize) {
        if self.beam_indexes.contains(&index) {
            return;
        }
        self.beam_indexes.push(index);
    }
}
#[derive(PartialEq)]
enum MapType {
    Empty,
    Start,
    Splitter,
}

/// returns arrays of numbers with the last being the symbol
/// => [[Val(1)],[Val(2)],[Val(3)],[Sym(+)]]
fn parse_file(file_path: &str) -> Vec<Vec<MapType>> {
    let file: File = match File::open(file_path) {
        Ok(value) => value,
        Err(error) => {
            let message = error.to_string();
            eprintln!("Failed to open file: '{file_path}'\nReason: {message}");
            process::exit(exitcode::IOERR);
        }
    };
    let mut buffer = BufReader::new(file);
    buffer
        .lines()
        .map(|l| l.unwrap())
        .map(|l| {
            l.chars()
                .map(|c| match c {
                    'S' => MapType::Start,
                    '^' => MapType::Splitter,
                    _ => MapType::Empty,
                })
                .collect::<Vec<MapType>>()
        })
        .collect::<Vec<Vec<MapType>>>()
}
fn print_help(exec_path: &str) {
    println!(
        "Usage: {exec_path} [options] input_file
        Options:
        --help | -h\t prints help screen

        Input File:
        A single line of <num>-<num> ranges delimited by ','"
    );
}

fn main() {
    let mut args = std::env::args();
    let mut file_path = String::new();
    let exec_path = match args.next() {
        Some(value) => value,
        None => process::exit(exitcode::OSERR),
    };
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help(&exec_path);
                process::exit(exitcode::OK);
            }
            _ => file_path = arg,
        }
    }
    if file_path.is_empty() {
        println!("No input file specified!");
        print_help(&exec_path);
        process::exit(exitcode::USAGE);
    }
    // open file
    let file_data = parse_file(&file_path);
    let mut beams: Beams = Beams {
        beam_indexes: Vec::new(),
    };
    for i in file_data.first().unwrap().iter().enumerate() {
        if *i.1 == MapType::Start {
            beams.add_beam(i.0);
        println!("hit");
        }
        println!("miss");
    }

    let after = beams.beam_indexes.len();
    println!(":: {after}");
    let (splitted, total) = file_data.iter().map(|l| {
        l.iter()
            .enumerate()
            .fold(Vec::<usize>::new(), |mut acc, c| {
                match *c.1 {
                    MapType::Splitter => acc.push(c.0),
                    _ => (),
                };
                acc
            })
    }).fold((0usize,0usize), |acc , s| {
        let temp = beams.next_indexed(&s);
        (temp.0 + acc.0, temp.1 + acc.1)
    });

    let after = beams.beam_indexes.len();
    println!(":: {after}");
    println!("split: {splitted}");
    println!("total: {total}");
}
