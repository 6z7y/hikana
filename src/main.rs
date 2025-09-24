mod list;

use std::{
    io::{self, Write},
    time::{Instant, SystemTime, UNIX_EPOCH}
};

use crate::list::{load_chars, load_numbers, load_sentences};

struct Kana {
    kana: &'static str,
    romaji: &'static str,
    meaning: &'static str
}

impl Kana {
    fn check_answer(&self, input: &str)-> bool{
        self.romaji == input
    }
}

fn promptu(text: &str)-> String{
    print!("{text}");
    let mut input = String::new();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_lowercase().to_string()
}

fn main() {
    let choice = promptu("Select Mode: (1. Character), (2. Numbers) (3. Sentence): ");
    let kana_list = match choice.as_str() {
        "1" => load_chars(),
        "2" => load_numbers(),
        "3" => load_sentences(),
        other => {
            println!("unknow input '{other}', defult 1");
            load_chars()
        }
    };

    let mut each_try = 0;
    let mut each_failed = 0;
    let time = Instant::now();

    loop {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let index = (nanos % kana_list.len() as u128) as usize;
        let question = &kana_list[index];

        println!("What is the romaji for: {}", question.kana);
        let input = promptu("> ");

        if input == "exit" {
            break;
        }

        each_try += 1;

        if question.check_answer(&input) {
            println!("correct! ({})\n", question.meaning)
        } else {
            println!("wrong! Answer was: {}\n", question.romaji);
            each_failed += 1
        }
    }
    println!("\n---result---");
    println!("each try: {each_try}, each failed: {each_failed}");
    println!("used program about time: {:.2?}", time.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input() {
        let k = Kana { kana: "あ", romaji: "a", meaning: "hiragana a" };
        assert!(k.check_answer("a"));
        assert!(!k.check_answer("e"));
    }
}
