#!/usr/bin/env python3

import os
import string
import sys

def main():
    # Path to the words file
    words_file = os.path.join(os.path.dirname(__file__), '..', 'assets', 'words.txt')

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

    print("Enter words to add to the dictionary, one per line.")
    print("Press Enter on an empty line to finish.")
    print()

    new_words = set()

    while True:
        try:
            word = input("Word: ").strip()

            # Empty line means we're done
            if not word:
                break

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

            # Add to new words set
            new_words.add(word)
            print(f"  Added '{word}'")

        except KeyboardInterrupt:
            print("\nAborted.")
            sys.exit(1)
        except EOFError:
            break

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

        print(f"\nAdded {len(new_words)} new words to {words_file}")
        print(f"Total words in dictionary: {len(sorted_words)}")

    except IOError as e:
        print(f"Error writing to {words_file}: {e}")
        sys.exit(1)

if __name__ == "__main__":
    main()
