// LZ78 Compression Algorithm
// Implements LZ78 compression with dictionary visualization

use std::env;
use std::io::{self, Read};

#[derive(Debug, Clone)]
struct Token {
    index: usize,
    char: char,
}

fn compress(input: &str) -> (Vec<Token>, Vec<String>) {
    let mut dictionary = Vec::new();
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        let mut longest_match = "";
        let mut longest_match_index = 0;
        let mut match_end = i;
        
        // Find longest match in dictionary
        for (j, dict_entry) in dictionary.iter().enumerate() {
            let mut match_length = 0;
            
            while i + match_length < chars.len()
                && match_length < dict_entry.len()
                && dict_entry.chars().nth(match_length) == Some(chars[i + match_length])
            {
                match_length += 1;
            }
            
            // Only consider full matches from dictionary
            if match_length == dict_entry.len() && match_length > longest_match.len() {
                longest_match = dict_entry;
                longest_match_index = j;
                match_end = i + match_length;
            }
        }
        
        // If we found a match, extend it with next character
        if !longest_match.is_empty() {
            let next_char = chars.get(match_end).copied().unwrap_or('\0');
            let token_index = longest_match_index + 1; // 1-indexed for output
            tokens.push(Token {
                index: token_index,
                char: next_char,
            });
            
            // Add new phrase to dictionary: longest_match + next_char
            if next_char != '\0' {
                let mut new_phrase = longest_match.to_string();
                new_phrase.push(next_char);
                dictionary.push(new_phrase);
            }
            
            i = match_end + 1;
        } else {
            // No match found, output (0, char)
            let char = chars[i];
            tokens.push(Token { index: 0, char });
            
            // Add single character to dictionary
            dictionary.push(char.to_string());
            i += 1;
        }
    }
    
    (tokens, dictionary)
}

fn format_tokens(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| format!("({},'{}')", t.index, t.char))
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_dictionary(dictionary: &[String]) -> String {
    dictionary
        .iter()
        .enumerate()
        .map(|(idx, entry)| format!("{}: \"{}\"", idx + 1, entry))
        .collect::<Vec<_>>()
        .join("\n")
}

fn calculate_compression_ratio(original: &str, tokens: &[Token]) -> f64 {
    let original_size = original.chars().count();
    let compressed_size = tokens.len() * 2; // Rough estimate: (index, char) per token
    let ratio = (1.0 - compressed_size as f64 / original_size as f64) * 100.0;
    ratio.max(0.0)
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
        eprintln!("Usage: lz78 \"text to compress\"");
        eprintln!("   or: echo \"text\" | lz78");
        std::process::exit(1);
    }
    
    let (tokens, dictionary) = compress(&input);
    let compression_ratio = calculate_compression_ratio(&input, &tokens);
    
    println!("Original: {}", input);
    println!("\nCompressed tokens:");
    println!("{}", format_tokens(&tokens));
    println!("\nDictionary:");
    println!("{}", format_dictionary(&dictionary));
    println!("\nCompression: {:.2}%", compression_ratio);
}

