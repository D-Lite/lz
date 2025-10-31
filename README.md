# LZ77 and LZ78 Compression Algorithms

Implementation of LZ77 and LZ78 compression algorithms in JavaScript, Python, and Rust.

## Overview

This project provides implementations of two classic compression algorithms:
- **LZ77**: Uses a sliding window approach for lossless data compression
- **LZ78**: Uses a dictionary-based approach for lossless data compression

Both algorithms are implemented in three languages (JavaScript, Python, Rust) with CLI interfaces for compression and decompression.

## Author

**Daniel Olabemiwo**

## Features

- ✅ LZ77 compression and decompression
- ✅ LZ78 compression and decompression
- ✅ Compression percentage calculation
- ✅ Sliding window visualization (LZ77)
- ✅ Dictionary visualization (LZ78)
- ✅ Multi-language support (JavaScript, Python, Rust)
- ✅ CLI testable with command-line arguments or stdin

## Project Structure

```
lz/
├── compress/
│   ├── lz77.js
│   ├── lz77.py
│   ├── lz77.rs
│   ├── lz78.js
│   ├── lz78.py
│   ├── lz78.rs
│   └── Cargo.toml
├── decompress/
│   ├── lz77.js
│   ├── lz77.py
│   ├── lz77.rs
│   ├── lz78.js
│   ├── lz78.py
│   ├── lz78.rs
│   └── Cargo.toml
└── README.md
```

## Prerequisites

- **Node.js** (for JavaScript implementations)
- **Python 3** (for Python implementations)
- **Rust** (for Rust implementations - install via [rustup.rs](https://rustup.rs/))

## Usage

### JavaScript

#### LZ77 Compression
```bash
node compress/lz77.js "Ade is a boy"
# or with stdin
echo "Ade is a boy" | node compress/lz77.js
```

#### LZ77 Decompression
```bash
node decompress/lz77.js "(0,0,'A') (0,0,'d') (0,0,'e') ..."
```

#### LZ78 Compression
```bash
node compress/lz78.js "Ade is a boy"
```

#### LZ78 Decompression
```bash
node decompress/lz78.js "(0,'A') (0,'d') (0,'e') ..."
```

### Python

#### LZ77 Compression
```bash
python3 compress/lz77.py "Ade is a boy"
# or with stdin
echo "Ade is a boy" | python3 compress/lz77.py
```

#### LZ77 Decompression
```bash
python3 decompress/lz77.py "(0,0,'A') (0,0,'d') (0,0,'e') ..."
```

#### LZ78 Compression
```bash
python3 compress/lz78.py "Ade is a boy"
```

#### LZ78 Decompression
```bash
python3 decompress/lz78.py "(0,'A') (0,'d') (0,'e') ..."
```

### Rust

#### Building

First, build the Rust binaries:

```bash
# For compression tools
cd compress
cargo build --release

# For decompression tools
cd ../decompress
cargo build --release
```

#### Running

```bash
# LZ77 Compression
cd compress
cargo run --bin lz77 -- "Ade is a boy"

# LZ77 Decompression
cd decompress
cargo run --bin lz77 -- "(0,0,'A') (0,0,'d') ..."

# LZ78 Compression
cd compress
cargo run --bin lz78 -- "Ade is a boy"

# LZ78 Decompression
cd decompress
cargo run --bin lz78 -- "(0,'A') (0,'d') ..."
```

Or after building, run the binaries directly:

```bash
# After building, binaries are in target/release/
./compress/target/release/lz77 "Ade is a boy"
./decompress/target/release/lz77 "(0,0,'A') (0,0,'d') ..."
```

## Testing

### Quick Test

Test LZ77 with a simple example:

```bash
# Compress
node compress/lz77.js "Ade is a boy"

# Expected output shows:
# - Original text
# - Compressed tokens
# - Sliding window
# - Compression percentage
```

### Full Round-Trip Test

Test compression and decompression cycle:

```bash
# Test LZ77
ORIGINAL="Ade is a boy"
COMPRESSED=$(node compress/lz77.js "$ORIGINAL" | grep "Compressed tokens:" | sed 's/Compressed tokens: //')
node decompress/lz77.js "$COMPRESSED"

# Test LZ78
ORIGINAL="Ade is a boy"
COMPRESSED=$(node compress/lz78.js "$ORIGINAL" | grep "Compressed tokens:" | sed 's/Compressed tokens: //')
node decompress/lz78.js "$COMPRESSED"
```

### Test with Repetitive Text

Test compression with repetitive patterns:

```bash
# This should show better compression
node compress/lz77.js "Ade is a boy and Ade is a boy and Ade is a boy"
node compress/lz78.js "Ade is a boy and Ade is a boy and Ade is a boy"
```

### Cross-Language Testing

Verify all implementations produce correct results:

```bash
# Test JavaScript
node compress/lz77.js "Ade is a boy" > js_output.txt

# Test Python
python3 compress/lz77.py "Ade is a boy" > py_output.txt

# Compare outputs (tokens should match or be equivalent)
```

### Example Output

**LZ77 Compression:**
```
Original: Ade is a boy

Compressed tokens:
(0,0,'A') (0,0,'d') (0,0,'e') (0,0,' ') (0,0,'i') (0,0,'s') (3,1,'a') (5,1,'b') (0,0,'o') (0,0,'y')

Sliding window: Ade is a boy

Compression: 0%
```

**LZ78 Compression:**
```
Original: Ade is a boy

Compressed tokens:
(0,'A') (0,'d') (0,'e') (0,' ') (0,'i') (0,'s') (4,'a') (4,'b') (0,'o') (0,'y')

Dictionary:
1: "A"
2: "d"
3: "e"
4: " "
5: "i"
6: "s"
7: " a"
8: " b"
9: "o"
10: "y"

Compression: 0%
```

## Algorithm Details

### LZ77

LZ77 uses a sliding window approach:
- **Search Buffer**: Previously seen characters (sliding window)
- **Lookahead Buffer**: Characters to be compressed
- **Token Format**: `(distance, length, next_char)`
  - `distance`: How far back to find the match
  - `length`: Length of the match
  - `next_char`: The character following the match

### LZ78

LZ78 uses a dictionary-based approach:
- Builds a dictionary of phrases as it compresses
- **Token Format**: `(index, char)`
  - `index`: Index in dictionary (0 for new characters)
  - `char`: Next character after the matched phrase

## Contributing

Contributions are welcome! If you'd like to contribute to this project, please follow these guidelines:

### How to Contribute

1. **Fork the repository** and clone it locally
2. **Create a branch** for your feature or bugfix:
   ```bash
   git checkout -b feature/your-feature-name
   ```
3. **Make your changes** following the existing code style
4. **Test your changes** thoroughly with various inputs
5. **Ensure all implementations** (JS, Python, Rust) are consistent
6. **Write clear commit messages** describing your changes
7. **Submit a pull request** with a description of what you changed and why

### Contribution Ideas

- Performance optimizations
- Additional language implementations
- Better compression ratio calculations
- Unit tests and test suites
- Documentation improvements
- Bug fixes and edge case handling
- Additional compression algorithms

### Code Style

- Maintain consistency across all three language implementations
- Add comments for complex logic
- Keep functions focused and modular
- Ensure CLI interface remains consistent

### Testing Requirements

- All implementations should produce equivalent results
- Round-trip compression/decompression should restore original text
- Edge cases (empty strings, single characters, repetitive patterns) should be handled

## License

This project is open source and available for educational and research purposes.

## Acknowledgments

- LZ77 algorithm by Abraham Lempel and Jacob Ziv (1977)
- LZ78 algorithm by Abraham Lempel and Jacob Ziv (1978)

---

**Happy Compressing Comrade!** 

