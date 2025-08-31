#!/usr/bin/env python3

import os
import string
import sys

def main():
    # Paths to the files
    words_file = os.path.join(os.path.dirname(__file__), '..', 'assets', 'words.txt')
    three_letter_file = os.path.join(os.path.dirname(__file__), '..', 'assets', '3_letter.txt')

    # Read existing words
    existing_words = set()
    try:
        with open(words_file, 'r') as f:
            for line in f:
                word = line.strip()
                if word:
                    existing_words.add(word)
    except FileNotFoundError:
        print(f"Warning: {words_file} not found. Creating new file.")

    # Read 3-letter words file
    new_words = set()
    try:
        with open(three_letter_file, 'r') as f:
            content = f.read()
            # Split on whitespace to get individual words
            words_from_file = content.split()

            for word in words_from_file:
                word = word.strip()

                # Skip empty words
                if not word:
                    continue

                # Normalize to lowercase
                word = word.lower()

                # Check for punctuation
                if any(char in string.punctuation for char in word):
                    print(f"  Skipping '{word}' (contains punctuation)")
                    continue

                # Check if it's only letters
                if not word.isalpha():
                    print(f"  Skipping '{word}' (contains non-letter characters)")
                    continue

                # Only add if it's not already in the dictionary
                if word not in existing_words:
                    new_words.add(word)
                    print(f"  Added '{word}'")
                else:
                    print(f"  Skipping '{word}' (already in dictionary)")

    except FileNotFoundError:
        print(f"Error: {three_letter_file} not found.")
        sys.exit(1)
    except IOError as e:
        print(f"Error reading {three_letter_file}: {e}")
        sys.exit(1)

    if not new_words:
        print("No new words to add.")
        return

    # Combine existing and new words
    all_words = existing_words.union(new_words)

    # Sort the words
    sorted_words = sorted(all_words)

    # Write back to file
    try:
        with open(words_file, 'w') as f:
            for word in sorted_words:
                f.write(word + '\n')

        print(f"\nAdded {len(new_words)} new words from {three_letter_file}")
        print(f"Total words in dictionary: {len(sorted_words)}")

    except IOError as e:
        print(f"Error writing to {words_file}: {e}")
        sys.exit(1)

if __name__ == "__main__":
    main()
