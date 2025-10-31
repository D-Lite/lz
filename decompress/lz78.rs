// LZ78 Decompression Algorithm
// Decompresses LZ78 tokens back to original text

use std::env;
use std::io::{self, Read};
use regex::Regex;

#[derive(Debug, Clone)]
struct Token {
    index: usize,
    char: char,
}

fn decompress(tokens: &[Token]) -> String {
    let mut dictionary = Vec::new();
    let mut output = Vec::new();
    
    for token in tokens {
        let phrase = if token.index == 0 {
            // New entry: single character
            token.char.to_string()
        } else {
            // Look up in dictionary (index is 1-indexed)
            let dict_entry = &dictionary[token.index - 1];
            let mut phrase = dict_entry.clone();
            phrase.push(token.char);
            phrase
        };
        
        output.push(phrase.clone());
        
        // Add to dictionary
        dictionary.push(phrase);
    }
    
    output.join("")
}

fn parse_tokens(token_string: &str) -> Vec<Token> {
    let re = Regex::new(r"\((\d+),'(.*?)'\)").unwrap();
    let mut tokens = Vec::new();
    
    for cap in re.captures_iter(token_string) {
        tokens.push(Token {
            index: cap[1].parse().unwrap(),
            char: cap[2].chars().next().unwrap_or('\0'),
        });
    }
    
    tokens
}

fn main() {
    let input = if env::args().len() > 1 {
        env::args().nth(1).unwrap()
    } else {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).unwrap();
        buffer.trim().to_string()
    };
    
    if input.is_empty() {
        eprintln!("Usage: lz78 \"compressed tokens\"");
        eprintln!("   or: echo \"tokens\" | lz78");
        std::process::exit(1);
    }
    
    let tokens = parse_tokens(&input);
    let decompressed = decompress(&tokens);
    
    println!("Compressed tokens: {}", input);
    println!("\nDecompressed: {}", decompressed);
}

