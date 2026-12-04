use std::{collections::HashMap, fs};

fn main() -> anyhow::Result<()> {
    println!("{}", find_ids_part_2("src/test_input.txt")?);
    println!("{}", find_ids_part_2("src/input.txt")?);
    Ok(())
}

fn find_ids(filename: &str) -> anyhow::Result<u64> {
    let raw_file = fs::read_to_string(filename)?;

    let mut id_tracker: HashMap<&str, u8> = HashMap::new();

    raw_file.lines().into_iter().for_each(|id| {
        let tracked = id_tracker.entry(id).or_insert(1);
        *tracked += 1;
    });

    let mut tt = TopThree::default();

    for (key, value) in id_tracker {
        tt.keep_top((key, value));
    }

    Ok(tt.compute())
}

fn find_ids_part_2(filename: &str) -> anyhow::Result<u64> {
    let raw_file = fs::read_to_string(filename)?;

    let mut id_tracker: HashMap<&str, u8> = HashMap::new();

    raw_file.lines().into_iter().for_each(|id| {
        let tracked = id_tracker.entry(id).or_insert(1);
        *tracked += 1;
    });

    let mut tt = TopThree {
        first: ("", u8::MAX),
        second: ("", u8::MAX),
        third: ("", u8::MAX),
    };

    for (key, value) in id_tracker {
        tt.keep_bottom((key, value));
    }

    Ok(tt.compute())
}

#[derive(Default)]
struct TopThree<'a> {
    first: (&'a str, u8),
    second: (&'a str, u8),
    third: (&'a str, u8),
}

impl<'a> TopThree<'a> {
    fn keep_top(&mut self, incoming: (&'a str, u8)) {
        if self.third.1 > incoming.1 {
            return;
        }
        if self.second.1 > incoming.1 {
            self.third = incoming;
            return;
        }
        self.third = self.second;
        if self.first.1 > incoming.1 {
            self.second = incoming;
            return;
        }
        self.second = self.first;
        self.first = incoming;
    }

    fn keep_bottom(&mut self, incoming: (&'a str, u8)) {
        if self.third.1 < incoming.1 {
            return;
        }
        if self.second.1 < incoming.1 {
            self.third = incoming;
            return;
        }
        self.third = self.second;
        if self.first.1 < incoming.1 {
            self.second = incoming;
            return;
        }
        self.second = self.first;
        self.first = incoming;
    }

    fn compute(&self) -> u64 {
        self.first.0.parse::<u64>().unwrap()
            * self.second.0.parse::<u64>().unwrap()
            * self.third.0.parse::<u64>().unwrap()
    }
}
