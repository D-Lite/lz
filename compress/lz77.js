#!/usr/bin/env node

/**
 * LZ77 Compression Algorithm
 * Implements LZ77 compression with sliding window visualization
 */

function compress(input, windowSize = 4096, lookaheadSize = 258) {
  const tokens = [];
  const window = [];
  let inputIndex = 0;
  
  while (inputIndex < input.length) {
    const searchBufferStart = Math.max(0, window.length - windowSize);
    const searchBuffer = window.slice(searchBufferStart);
    const lookaheadStart = inputIndex;
    const lookaheadEnd = Math.min(input.length, inputIndex + lookaheadSize);
    const lookahead = input.slice(lookaheadStart, lookaheadEnd);
    
    let bestMatch = { distance: 0, length: 0, char: lookahead[0] || '' };
    
    // Find longest match in search buffer
    for (let i = 0; i < searchBuffer.length; i++) {
      let matchLength = 0;
      while (
        matchLength < lookahead.length &&
        i + matchLength < searchBuffer.length &&
        searchBuffer[i + matchLength] === lookahead[matchLength]
      ) {
        matchLength++;
      }
      
      if (matchLength > bestMatch.length) {
        const distance = searchBuffer.length - i;
        const nextChar = lookahead[matchLength] || '';
        bestMatch = { distance, length: matchLength, char: nextChar };
      }
    }
    
    tokens.push(bestMatch);
    
    // Update window and input position
    const charsToAdd = lookahead.slice(0, bestMatch.length + 1);
    window.push(...charsToAdd);
    
    // Keep window size within limit
    if (window.length > windowSize) {
      window.splice(0, window.length - windowSize);
    }
    
    inputIndex += bestMatch.length + 1;
  }
  
  return { tokens, window: window.join('') };
}

function formatTokens(tokens) {
  return tokens.map(t => `(${t.distance},${t.length},'${t.char}')`).join(' ');
}

function calculateCompressionRatio(original, tokens) {
  const originalSize = original.length;
  const compressedSize = tokens.length * 3; // Rough estimate: (distance, length, char) per token
  const ratio = ((1 - compressedSize / originalSize) * 100).toFixed(2);
  return Math.max(0, parseFloat(ratio));
}

function main() {
  const input = process.argv[2] || require('fs').readFileSync(0, 'utf-8').trim();
  
  if (!input) {
    console.error('Usage: node lz77.js "text to compress"');
    console.error('   or: echo "text" | node lz77.js');
    process.exit(1);
  }
  
  const { tokens, window } = compress(input);
  const compressionRatio = calculateCompressionRatio(input, tokens);
  
  console.log('Original:', input);
  console.log('\nCompressed tokens:');
  console.log(formatTokens(tokens));
  console.log('\nSliding window:', window.slice(-100)); // Show last 100 chars
  console.log(`\nCompression: ${compressionRatio}%`);
}

if (require.main === module) {
  main();
}

module.exports = { compress, formatTokens, calculateCompressionRatio };

