#!/usr/bin/env node

/**
 * LZ78 Compression Algorithm
 * Implements LZ78 compression with dictionary visualization
 */

function compress(input) {
  const dictionary = []; // Dictionary of strings
  const tokens = [];
  let i = 0;
  
  while (i < input.length) {
    let longestMatch = '';
    let longestMatchIndex = 0;
    let matchEnd = i;
    
    // Find longest match in dictionary
    for (let j = 0; j < dictionary.length; j++) {
      const dictEntry = dictionary[j];
      let matchLength = 0;
      
      while (
        i + matchLength < input.length &&
        matchLength < dictEntry.length &&
        dictEntry[matchLength] === input[i + matchLength]
      ) {
        matchLength++;
      }
      
      // Only consider full matches from dictionary
      if (matchLength === dictEntry.length && matchLength > longestMatch.length) {
        longestMatch = dictEntry;
        longestMatchIndex = j;
        matchEnd = i + matchLength;
      }
    }
    
    // If we found a match, extend it with next character
    if (longestMatch.length > 0) {
      const nextChar = input[matchEnd] || '';
      const tokenIndex = longestMatchIndex + 1; // 1-indexed for output
      tokens.push({ index: tokenIndex, char: nextChar });
      
      // Add new phrase to dictionary: longestMatch + nextChar
      if (nextChar) {
        dictionary.push(longestMatch + nextChar);
      }
      
      i = matchEnd + 1;
    } else {
      // No match found, output (0, char)
      const char = input[i];
      tokens.push({ index: 0, char });
      
      // Add single character to dictionary
      dictionary.push(char);
      i++;
    }
  }
  
  return { tokens, dictionary };
}

function formatTokens(tokens) {
  return tokens.map(t => `(${t.index},'${t.char}')`).join(' ');
}

function formatDictionary(dictionary) {
  return dictionary.map((entry, idx) => `${idx + 1}: "${entry}"`).join('\n');
}

function calculateCompressionRatio(original, tokens) {
  const originalSize = original.length;
  const compressedSize = tokens.length * 2; // Rough estimate: (index, char) per token
  const ratio = ((1 - compressedSize / originalSize) * 100).toFixed(2);
  return Math.max(0, parseFloat(ratio));
}

function main() {
  const input = process.argv[2] || require('fs').readFileSync(0, 'utf-8').trim();
  
  if (!input) {
    console.error('Usage: node lz78.js "text to compress"');
    console.error('   or: echo "text" | node lz78.js');
    process.exit(1);
  }
  
  const { tokens, dictionary } = compress(input);
  const compressionRatio = calculateCompressionRatio(input, tokens);
  
  console.log('Original:', input);
  console.log('\nCompressed tokens:');
  console.log(formatTokens(tokens));
  console.log('\nDictionary:');
  console.log(formatDictionary(dictionary));
  console.log(`\nCompression: ${compressionRatio}%`);
}

if (require.main === module) {
  main();
}

module.exports = { compress, formatTokens, formatDictionary, calculateCompressionRatio };

