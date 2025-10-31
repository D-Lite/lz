#!/usr/bin/env python3

"""
LZ78 Compression Algorithm
Implements LZ78 compression with dictionary visualization
"""

import sys

def compress(input_text):
    dictionary = []  # Dictionary of strings
    tokens = []
    i = 0
    
    while i < len(input_text):
        longest_match = ''
        longest_match_index = 0
        match_end = i
        
        # Find longest match in dictionary
        for j, dict_entry in enumerate(dictionary):
            match_length = 0
            
            while (i + match_length < len(input_text) and
                   match_length < len(dict_entry) and
                   dict_entry[match_length] == input_text[i + match_length]):
                match_length += 1
            
            # Only consider full matches from dictionary
            if match_length == len(dict_entry) and match_length > len(longest_match):
                longest_match = dict_entry
                longest_match_index = j
                match_end = i + match_length
        
        # If we found a match, extend it with next character
        if len(longest_match) > 0:
            next_char = input_text[match_end] if match_end < len(input_text) else ''
            token_index = longest_match_index + 1  # 1-indexed for output
            tokens.append({'index': token_index, 'char': next_char})
            
            # Add new phrase to dictionary: longest_match + next_char
            if next_char:
                dictionary.append(longest_match + next_char)
            
            i = match_end + 1
        else:
            # No match found, output (0, char)
            char = input_text[i]
            tokens.append({'index': 0, 'char': char})
            
            # Add single character to dictionary
            dictionary.append(char)
            i += 1
    
    return {'tokens': tokens, 'dictionary': dictionary}

def format_tokens(tokens):
    return ' '.join([f"({t['index']},'{t['char']}')" for t in tokens])

def format_dictionary(dictionary):
    return '\n'.join([f"{idx + 1}: \"{entry}\"" for idx, entry in enumerate(dictionary)])

def calculate_compression_ratio(original, tokens):
    original_size = len(original)
    compressed_size = len(tokens) * 2  # Rough estimate: (index, char) per token
    ratio = (1 - compressed_size / original_size) * 100
    return max(0, round(ratio, 2))

def main():
    if len(sys.argv) > 1:
        input_text = sys.argv[1]
    else:
        input_text = sys.stdin.read().strip()
    
    if not input_text:
        print('Usage: python3 lz78.py "text to compress"')
        print('   or: echo "text" | python3 lz78.py')
        sys.exit(1)
    
    result = compress(input_text)
    tokens = result['tokens']
    dictionary = result['dictionary']
    compression_ratio = calculate_compression_ratio(input_text, tokens)
    
    print('Original:', input_text)
    print('\nCompressed tokens:')
    print(format_tokens(tokens))
    print('\nDictionary:')
    print(format_dictionary(dictionary))
    print(f'\nCompression: {compression_ratio}%')

if __name__ == '__main__':
    main()

