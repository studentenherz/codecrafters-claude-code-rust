use std::fs::{self, File};
use std::io::BufReader;

use serde_json::{Value, from_reader};

pub fn get_tools() -> Vec<Value> {
    let mut tools = vec![];

    for entry in fs::read_dir("./tools/").expect("Error reading 'tools' directory.") {
        let file = File::open(entry.expect("Error reading directory entry").path())
            .expect("Error opening tool file");
        let reader = BufReader::new(file);

        tools.push(from_reader(reader).expect("Error parsing json tool"));
    }

    tools
}
