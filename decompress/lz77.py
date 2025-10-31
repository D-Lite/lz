#!/usr/bin/env python3

"""
LZ77 Decompression Algorithm
Decompresses LZ77 tokens back to original text
"""

import sys
import re

def decompress(tokens):
    window = []
    output = []
    
    for token in tokens:
        distance = token['distance']
        length = token['length']
        char = token['char']
        
        if distance == 0 or length == 0:
            # Literal character
            output.append(char)
            window.append(char)
        else:
            # Copy from window
            start = len(window) - distance
            match = window[start:start + length]
            output.extend(match)
            output.append(char)
            
            # Add to window
            window.extend(match)
            window.append(char)
        
        # Keep window size manageable
        if len(window) > 4096:
            window = window[-4096:]
    
    return ''.join(output)

def parse_tokens(token_string):
    # Parse format: (distance,length,'char')
    pattern = r"\((\d+),(\d+),'(.*?)'\)"
    tokens = []
    
    for match in re.finditer(pattern, token_string):
        tokens.append({
            'distance': int(match.group(1)),
            'length': int(match.group(2)),
            'char': match.group(3)
        })
    
    return tokens

def main():
    if len(sys.argv) > 1:
        input_text = sys.argv[1]
    else:
        input_text = sys.stdin.read().strip()
    
    if not input_text:
        print('Usage: python3 lz77.py "compressed tokens"')
        print('   or: echo "tokens" | python3 lz77.py')
        sys.exit(1)
    
    tokens = parse_tokens(input_text)
    decompressed = decompress(tokens)
    
    print('Compressed tokens:', input_text)
    print('\nDecompressed:', decompressed)

if __name__ == '__main__':
    main()

