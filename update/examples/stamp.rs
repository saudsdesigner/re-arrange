//! Signs a new version. Only the maker of the program runs this.
//!
//!   stamp --new-key <key file>                       makes the key, prints its open half
//!   stamp <key file> <system> <file> <version> <ar> <en>
//!                                                    prints the letter for windows, macos or linux

use ed25519_dalek::SigningKey;
use re_arrange_update::{
    letter::{hex, unhex},
    Letter, LINUX, MACOS, WINDOWS,
};
use sha2::{Digest, Sha512};
use std::{fs, io::Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["--new-key", file] => {
            let mut secret = [0; 32];
            getrandom::fill(&mut secret).unwrap();
            // Never over one that is there: without it no program out there takes an update again.
            let mut out = fs::File::options().write(true).create_new(true).open(file).unwrap();
            out.write_all(hex(&secret).as_bytes()).unwrap();
            println!("{}", hex(SigningKey::from_bytes(&secret).verifying_key().as_bytes()));
        }
        [key, system, program, version, ar, en] => {
            let parcel = match system {
                "windows" => WINDOWS,
                "macos" => MACOS,
                "linux" => LINUX,
                _ => panic!("windows, macos or linux"),
            };
            let secret = unhex(&fs::read_to_string(key).unwrap()).expect("not a key");
            let program = fs::read(program).unwrap();
            let letter = Letter {
                version: version.parse().expect("not a version"),
                size: program.len() as u64,
                hash: Sha512::digest(&program).into(),
                news: [ar.into(), en.into()],
            };
            let text = letter.write(&SigningKey::from_bytes(&secret), parcel.first);
            // The programs out there only know the open half that was built into them.
            let known = unhex(include_str!("../key.txt")).expect("no open half in key.txt");
            Letter::read(text.as_bytes(), &known, parcel.first).expect("key.txt is the open half of another key");
            print!("{text}");
        }
        _ => {
            eprintln!("stamp --new-key <key file>\nstamp <key file> <system> <file> <version> <ar> <en>");
            std::process::exit(2);
        }
    }
}
