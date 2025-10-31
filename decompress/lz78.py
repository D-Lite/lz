#!/usr/bin/env python3

"""
LZ78 Decompression Algorithm
Decompresses LZ78 tokens back to original text
"""

import sys
import re

def decompress(tokens):
    dictionary = []
    output = []
    
    for token in tokens:
        index = token['index']
        char = token['char']
        
        if index == 0:
            # New entry: single character
            phrase = char
        else:
            # Look up in dictionary (index is 1-indexed)
            dict_entry = dictionary[index - 1]
            phrase = dict_entry + char
        
        output.append(phrase)
        
        # Add to dictionary
        dictionary.append(phrase)
    
    return ''.join(output)

def parse_tokens(token_string):
    # Parse format: (index,'char')
    pattern = r"\((\d+),'(.*?)'\)"
    tokens = []
    
    for match in re.finditer(pattern, token_string):
        tokens.append({
            'index': int(match.group(1)),
            'char': match.group(2)
        })
    
    return tokens

def main():
    if len(sys.argv) > 1:
        input_text = sys.argv[1]
    else:
        input_text = sys.stdin.read().strip()
    
    if not input_text:
        print('Usage: python3 lz78.py "compressed tokens"')
        print('   or: echo "tokens" | python3 lz78.py')
        sys.exit(1)
    
    tokens = parse_tokens(input_text)
    decompressed = decompress(tokens)
    
    print('Compressed tokens:', input_text)
    print('\nDecompressed:', decompressed)

if __name__ == '__main__':
    main()

