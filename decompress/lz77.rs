// LZ77 Decompression Algorithm
// Decompresses LZ77 tokens back to original text

use std::env;
use std::io::{self, Read};
use regex::Regex;

#[derive(Debug, Clone)]
struct Token {
    distance: usize,
    length: usize,
    char: char,
}

fn decompress(tokens: &[Token]) -> String {
    let mut window = Vec::new();
    let mut output = Vec::new();
    
    for token in tokens {
        if token.distance == 0 || token.length == 0 {
            // Literal character
            output.push(token.char);
            window.push(token.char);
        } else {
            // Copy from window
            let start = window.len() - token.distance;
            let match_chars: Vec<char> = window[start..start + token.length].to_vec();
            output.extend(match_chars.iter());
            output.push(token.char);
            
            // Add to window
            window.extend(match_chars.iter());
            window.push(token.char);
        }
        
        // Keep window size manageable
        if window.len() > 4096 {
            window = window[window.len() - 4096..].to_vec();
        }
    }
    
    output.iter().collect()
}

fn parse_tokens(token_string: &str) -> Vec<Token> {
    let re = Regex::new(r"\((\d+),(\d+),'(.*?)'\)").unwrap();
    let mut tokens = Vec::new();
    
    for cap in re.captures_iter(token_string) {
        tokens.push(Token {
            distance: cap[1].parse().unwrap(),
            length: cap[2].parse().unwrap(),
            char: cap[3].chars().next().unwrap_or('\0'),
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
        eprintln!("Usage: lz77 \"compressed tokens\"");
        eprintln!("   or: echo \"tokens\" | lz77");
        std::process::exit(1);
    }
    
    let tokens = parse_tokens(&input);
    let decompressed = decompress(&tokens);
    
    println!("Compressed tokens: {}", input);
    println!("\nDecompressed: {}", decompressed);
}

