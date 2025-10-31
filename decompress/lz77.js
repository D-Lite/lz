#!/usr/bin/env node

/**
 * LZ77 Decompression Algorithm
 * Decompresses LZ77 tokens back to original text
 */

function decompress(tokens) {
  const window = [];
  let output = '';
  
  for (const token of tokens) {
    const { distance, length, char } = token;
    
    if (distance === 0 || length === 0) {
      // Literal character
      output += char;
      window.push(char);
    } else {
      // Copy from window
      const start = window.length - distance;
      const match = window.slice(start, start + length);
      output += match.join('') + char;
      
      // Add to window
      window.push(...match, char);
    }
    
    // Keep window size manageable
    if (window.length > 4096) {
      window.splice(0, window.length - 4096);
    }
  }
  
  return output;
}

function parseTokens(tokenString) {
  // Parse format: (distance,length,'char')
  const regex = /\((\d+),(\d+),'(.*?)'\)/g;
  const tokens = [];
  let match;
  
  while ((match = regex.exec(tokenString)) !== null) {
    tokens.push({
      distance: parseInt(match[1]),
      length: parseInt(match[2]),
      char: match[3]
    });
  }
  
  return tokens;
}

function main() {
  const input = process.argv[2] || require('fs').readFileSync(0, 'utf-8').trim();
  
  if (!input) {
    console.error('Usage: node lz77.js "compressed tokens"');
    console.error('   or: echo "tokens" | node lz77.js');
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

