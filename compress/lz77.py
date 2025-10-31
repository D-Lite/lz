#!/usr/bin/env python3

"""
LZ77 Compression Algorithm
Implements LZ77 compression with sliding window visualization
"""

import sys

def compress(input_text, window_size=4096, lookahead_size=258):
    tokens = []
    window = []
    input_index = 0
    
    while input_index < len(input_text):
        search_buffer_start = max(0, len(window) - window_size)
        search_buffer = window[search_buffer_start:]
        lookahead_start = input_index
        lookahead_end = min(len(input_text), input_index + lookahead_size)
        lookahead = input_text[lookahead_start:lookahead_end]
        
        best_match = {'distance': 0, 'length': 0, 'char': lookahead[0] if lookahead else ''}
        
        # Find longest match in search buffer
        for i in range(len(search_buffer)):
            match_length = 0
            while (match_length < len(lookahead) and
                   i + match_length < len(search_buffer) and
                   search_buffer[i + match_length] == lookahead[match_length]):
                match_length += 1
            
            if match_length > best_match['length']:
                distance = len(search_buffer) - i
                next_char = lookahead[match_length] if match_length < len(lookahead) else ''
                best_match = {'distance': distance, 'length': match_length, 'char': next_char}
        
        tokens.append(best_match)
        
        # Update window and input position
        chars_to_add = lookahead[:best_match['length'] + 1]
        window.extend(chars_to_add)
        
        # Keep window size within limit
        if len(window) > window_size:
            window = window[-window_size:]
        
        input_index += best_match['length'] + 1
    
    return {'tokens': tokens, 'window': ''.join(window)}

def format_tokens(tokens):
    return ' '.join([f"({t['distance']},{t['length']},'{t['char']}')" for t in tokens])

def calculate_compression_ratio(original, tokens):
    original_size = len(original)
    compressed_size = len(tokens) * 3  # Rough estimate: (distance, length, char) per token
    ratio = (1 - compressed_size / original_size) * 100
    return max(0, round(ratio, 2))

def main():
    if len(sys.argv) > 1:
        input_text = sys.argv[1]
    else:
        input_text = sys.stdin.read().strip()
    
    if not input_text:
        print('Usage: python3 lz77.py "text to compress"')
        print('   or: echo "text" | python3 lz77.py')
        sys.exit(1)
    
    result = compress(input_text)
    tokens = result['tokens']
    window = result['window']
    compression_ratio = calculate_compression_ratio(input_text, tokens)
    
    print('Original:', input_text)
    print('\nCompressed tokens:')
    print(format_tokens(tokens))
    print('\nSliding window:', window[-100:])  # Show last 100 chars
    print(f'\nCompression: {compression_ratio}%')

if __name__ == '__main__':
    main()

