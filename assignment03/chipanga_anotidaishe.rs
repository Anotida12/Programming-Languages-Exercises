// Homework 3 — Word count with a HashMap
// Anotidaishe Chipanga

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Subtask 1 — count_words (2 pt)
// ---------------------------------------------------------------------------

/// Counts how many times each word appears in `text`.
/// Words are separated by whitespace and case does not matter,
/// so every word is stored in lowercase.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        // entry() returns the existing count, or inserts 0 the first time
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

// ---------------------------------------------------------------------------
// Subtask 2 — count_of (1 pt)
// ---------------------------------------------------------------------------

/// How many times `word` appears; 0 if it never appears.
/// The word is lowercased too, so count_of(&c, "THE") == count_of(&c, "the").
fn count_of(counts: &HashMap<String, usize>, word: &str) -> usize {
    counts.get(&word.to_lowercase()).copied().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Subtask 3 — total_words (1 pt)
// ---------------------------------------------------------------------------

/// Total number of words = the sum of all the counts.
fn total_words(counts: &HashMap<String, usize>) -> usize {
    counts.values().sum()
}

// ---------------------------------------------------------------------------
// Subtask 4 — sorted_words (1 pt)
// ---------------------------------------------------------------------------

/// All words with their counts: most common first, and words with the same
/// count in alphabetical order.
fn sorted_words(counts: &HashMap<String, usize>) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> =
        counts.iter().map(|(w, &c)| (w.clone(), c)).collect();
    // compare counts in reverse (b vs a) for "biggest first",
    // and if the counts are equal, compare the words alphabetically
    list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    list
}

// ---------------------------------------------------------------------------

fn main() {
    for text in ["the cat The dog THE end", "Rust is fun and Rust is fast", ""] {
        let counts = count_words(text);
        println!("text:   {text:?}");
        println!("total:  {}", total_words(&counts));
        println!("sorted: {:?}", sorted_words(&counts));
        println!();
    }

    let counts = count_words("the cat The dog THE end");
    println!("count_of(\"the\")   = {}", count_of(&counts, "the"));
    println!("count_of(\"horse\") = {}", count_of(&counts, "horse"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(items: &[(&str, usize)]) -> Vec<(String, usize)> {
        items.iter().map(|&(w, c)| (w.to_string(), c)).collect()
    }

    #[test]
    fn count_words_ignores_case() {
        let counts = count_words("the cat The dog THE end");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn count_words_empty() {
        assert!(count_words("").is_empty());
    }

    #[test]
    fn count_of_works() {
        let counts = count_words("the cat The dog THE end");
        assert_eq!(count_of(&counts, "the"), 3);
        assert_eq!(count_of(&counts, "horse"), 0);
    }

    #[test]
    fn test_case_1() {
        let counts = count_words("the cat The dog THE end");
        assert_eq!(total_words(&counts), 6);
        assert_eq!(
            sorted_words(&counts),
            pairs(&[("the", 3), ("cat", 1), ("dog", 1), ("end", 1)])
        );
    }

    #[test]
    fn test_case_2() {
        let counts = count_words("Rust is fun and Rust is fast");
        assert_eq!(total_words(&counts), 7);
        assert_eq!(
            sorted_words(&counts),
            pairs(&[("is", 2), ("rust", 2), ("and", 1), ("fast", 1), ("fun", 1)])
        );
    }

    #[test]
    fn test_case_empty() {
        let counts = count_words("");
        assert_eq!(total_words(&counts), 0);
        assert_eq!(sorted_words(&counts), vec![]);
    }
}
