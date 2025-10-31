#!/usr/bin/env node

/**
 * LZ78 Decompression Algorithm
 * Decompresses LZ78 tokens back to original text
 */

function decompress(tokens) {
  const dictionary = [];
  let output = '';
  
  for (const token of tokens) {
    const { index, char } = token;
    
    let phrase = '';
    if (index === 0) {
      // New entry: single character
      phrase = char;
    } else {
      // Look up in dictionary (index is 1-indexed)
      const dictEntry = dictionary[index - 1];
      phrase = dictEntry + char;
    }
    
    output += phrase;
    
    // Add to dictionary
    dictionary.push(phrase);
  }
  
  return output;
}

function parseTokens(tokenString) {
  // Parse format: (index,'char')
  const regex = /\((\d+),'(.*?)'\)/g;
  const tokens = [];
  let match;
  
  while ((match = regex.exec(tokenString)) !== null) {
    tokens.push({
      index: parseInt(match[1]),
      char: match[2]
    });
  }
  
  return tokens;
}

function main() {
  const input = process.argv[2] || require('fs').readFileSync(0, 'utf-8').trim();
  
  if (!input) {
    console.error('Usage: node lz78.js "compressed tokens"');
    console.error('   or: echo "tokens" | node lz78.js');
    process.exit(1);
  }
  
  const tokens = parseTokens(input);
  const decompressed = decompress(tokens);
  
  console.log('Compressed tokens:', input);
  console.log('\nDecompressed:', decompressed);
}

if (require.main === module) {
  main();
}

module.exports = { decompress, parseTokens };

