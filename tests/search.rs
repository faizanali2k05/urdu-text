//! Regression tests for the search and reusable-buffer APIs.

use urdu_text::{
    eq_normalized_with, normalize, normalize_for_search, normalize_into, normalize_with,
    word_tokens, Options,
};

#[test]
fn search_preserves_zero_width_word_boundaries() {
    // Arabic keyboard kaf, a zero-width space, and Urdu digits.
    let input = "\u{0643}\u{062A}\u{0627}\u{0628}\u{200B}\u{06F2}\u{06F0}\u{06F2}\u{06F4}";
    assert_eq!(normalize_for_search(input), "کتاب 2024");
    // The 0.1.0 default is intentionally unchanged.
    assert_eq!(normalize(input), "کتاب۲۰۲۴");
}

#[test]
fn search_handles_pdf_glyphs_and_mixed_digits() {
    let input = "\u{FEFF}\u{FEFB}\u{06C1}\u{0648}\u{0631} \u{0662}\u{06F4}";
    assert_eq!(normalize_for_search(input), "لاہور 24");
}

#[test]
fn search_preserves_meaningful_urdu_letters_and_hamza() {
    // آم, کے, کی, تھا, and decomposed کوئی.
    let input = "آم کے کی تھا \u{06A9}\u{0648}\u{06CC}\u{0654}";
    assert_eq!(normalize_for_search(input), input);
}

#[test]
fn search_is_idempotent_and_trims_separators() {
    for input in [
        "",
        "\u{200B}\u{200F}\u{200B}",
        "\u{200B}  كتاب\u{200B}\u{200B}اردو \u{200B}",
        "کتاب، ۲۰۲۴!",
        "\u{FEFB}\u{200B} \u{FEFF}",
    ] {
        let once = normalize_for_search(input);
        assert_eq!(normalize_for_search(&once), once);
    }
    assert_eq!(normalize_for_search("\u{200B}\u{200F}\u{200B}"), "");
    assert_eq!(
        normalize_for_search("\u{200B}  كتاب\u{200B}\u{200B}اردو \u{200B}"),
        "کتاب اردو"
    );
}

#[test]
fn tokenizer_splits_punctuation_and_mixed_script() {
    let normalized = normalize_for_search("كتاب، زبان۔ Rust-۲۰۲۴!");
    let words: Vec<_> = word_tokens(&normalized).collect();
    assert_eq!(words, ["کتاب", "زبان", "Rust", "2024"]);
}

#[test]
fn tokenizer_preserves_combining_hamza_and_aerab() {
    let input = "\u{06A9}\u{0648}\u{06CC}\u{0654}، کِتاب";
    let words: Vec<_> = word_tokens(input).collect();
    assert_eq!(words, ["\u{06A9}\u{0648}\u{06CC}\u{0654}", "کِتاب"]);
}

#[test]
fn tokenizer_empty_and_punctuation_only_inputs() {
    assert_eq!(word_tokens("").count(), 0);
    assert_eq!(word_tokens(" ،۔! \n\t").count(), 0);
}

#[test]
fn reusable_buffer_clears_old_contents_and_preserves_capacity() {
    let mut output = String::with_capacity(128);
    let capacity = output.capacity();
    output.push_str("old content");
    normalize_into("كتاب", &Options::default(), &mut output);
    assert_eq!(output, "کتاب");
    assert_eq!(output.capacity(), capacity);
    normalize_into("", &Options::default(), &mut output);
    assert!(output.is_empty());
    assert_eq!(output.capacity(), capacity);
}

#[test]
fn reusable_buffer_matches_normalize_with_for_all_option_combinations() {
    let mut output = String::new();
    for flags in 0..128 {
        let options = Options {
            expand_presentation_forms: flags & 1 != 0,
            fold_letters: flags & 2 != 0,
            strip_aerab: flags & 4 != 0,
            strip_tatweel: flags & 8 != 0,
            strip_format_marks: flags & 16 != 0,
            ascii_digits: flags & 32 != 0,
            collapse_whitespace: flags & 64 != 0,
        };
        let input = "\u{FEFF} \u{FEFB} \u{0643}\u{0650}\u{0640}\u{200B} \u{0661}\u{06F2}";
        normalize_into(input, &options, &mut output);
        let expected = normalize_with(input, &options);
        assert_eq!(output, expected, "flags {flags}");
        assert_eq!(
            normalize_with(&output, &options),
            output,
            "idempotence with flags {flags}"
        );
    }
}

#[test]
fn comparison_uses_caller_options() {
    let digits = Options {
        ascii_digits: true,
        ..Options::default()
    };
    let preserve_marks = Options {
        strip_aerab: false,
        ..Options::default()
    };
    assert!(eq_normalized_with("۲۰۲۴", "2024", &digits));
    assert!(!eq_normalized_with("۲۰۲۴", "2024", &Options::default()));
    assert!(!eq_normalized_with("كتاب", "کتاب", &Options::none()));
    assert!(!eq_normalized_with("کِتاب", "کتاب", &preserve_marks));
}
