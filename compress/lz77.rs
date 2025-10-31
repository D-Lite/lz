// LZ77 Compression Algorithm
// Implements LZ77 compression with sliding window visualization

use std::env;
use std::io::{self, Read};

#[derive(Debug, Clone)]
struct Token {
    distance: usize,
    length: usize,
    char: char,
}

fn compress(input: &str, window_size: usize, lookahead_size: usize) -> (Vec<Token>, String) {
    let mut tokens = Vec::new();
    let mut window = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut input_index = 0;
    
    while input_index < chars.len() {
        let search_buffer_start = if window.len() > window_size {
            window.len() - window_size
        } else {
            0
        };
        let search_buffer = &window[search_buffer_start..];
        let lookahead_start = input_index;
        let lookahead_end = std::cmp::min(chars.len(), input_index + lookahead_size);
        let lookahead = &chars[lookahead_start..lookahead_end];
        
        let mut best_match = Token {
            distance: 0,
            length: 0,
            char: lookahead.get(0).copied().unwrap_or('\0'),
        };
        
        // Find longest match in search buffer
        for i in 0..search_buffer.len() {
            let mut match_length = 0;
            while match_length < lookahead.len()
                && i + match_length < search_buffer.len()
                && search_buffer[i + match_length] == lookahead[match_length]
            {
                match_length += 1;
            }
            
            if match_length > best_match.length {
                let distance = search_buffer.len() - i;
                let next_char = lookahead.get(match_length).copied().unwrap_or('\0');
                best_match = Token {
                    distance,
                    length: match_length,
                    char: next_char,
                };
            }
        }
        
        tokens.push(best_match.clone());
        
        // Update window and input position
        let chars_to_add: Vec<char> = lookahead[..std::cmp::min(best_match.length + 1, lookahead.len())]
            .iter()
            .copied()
            .collect();
        window.extend(chars_to_add.iter());
        
        // Keep window size within limit
        if window.len() > window_size {
            window = window[window.len() - window_size..].to_vec();
        }
        
        input_index += best_match.length + 1;
    }
    
    let window_str: String = window.iter().collect();
    (tokens, window_str)
}

fn format_tokens(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| format!("({},{},'{}')", t.distance, t.length, t.char))
        .collect::<Vec<_>>()
        .join(" ")
}

fn calculate_compression_ratio(original: &str, tokens: &[Token]) -> f64 {
    let original_size = original.chars().count();
    let compressed_size = tokens.len() * 3; // Rough estimate: (distance, length, char) per token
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
        eprintln!("Usage: lz77 \"text to compress\"");
        eprintln!("   or: echo \"text\" | lz77");
        std::process::exit(1);
    }
    
    let (tokens, window) = compress(&input, 4096, 258);
    let compression_ratio = calculate_compression_ratio(&input, &tokens);
    
    println!("Original: {}", input);
    println!("\nCompressed tokens:");
    println!("{}", format_tokens(&tokens));
    
    let window_display: String = window.chars().rev().take(100).collect::<Vec<_>>().iter().rev().collect();
    println!("\nSliding window: {}", window_display);
    println!("\nCompression: {:.2}%", compression_ratio);
}

