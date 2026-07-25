//! Integration tests for `urdu-text`.
//!
//! Assertions use `\u{...}` escapes rather than pasted Urdu. Right-to-left text
//! does not display in memory order, so a test written with literals is a test
//! you cannot review by eye. The comments carry the human-readable form.

use urdu_text::{
    eq_normalized, expand_ligature, fold_letter, is_aerab_char, normalize, normalize_with,
    presentation_base, strip_aerab, strip_tatweel, to_ascii_digit, Options, TATWEEL,
};

// Letters referenced often enough to deserve names.
const KEHEH: char = '\u{06A9}'; // ک  Urdu kaf
const ARABIC_KAF: char = '\u{0643}'; // ك  Arabic kaf
const FARSI_YEH: char = '\u{06CC}'; // ی  Urdu choti ye
const BARI_YEH: char = '\u{06D2}'; // ے  Urdu bari ye
const GOL_HE: char = '\u{06C1}'; // ہ  Urdu gol he
const DO_CHASHMI_HE: char = '\u{06BE}'; // ھ  Urdu do-chashmi he
const ALEF: char = '\u{0627}'; // ا
const ALEF_MADDA: char = '\u{0622}'; // آ
const LAM: char = '\u{0644}'; // ل
const HAMZA_ABOVE: char = '\u{0654}'; // combining hamza

// ===========================================================================
// The folds that MUST happen
// ===========================================================================

#[test]
fn kaf_family_folds_to_keheh() {
    assert_eq!(fold_letter(ARABIC_KAF), KEHEH); // ك -> ک
    assert_eq!(fold_letter('\u{06AA}'), KEHEH); // ڪ swash kaf -> ک
    assert_eq!(fold_letter(KEHEH), KEHEH); // already canonical
}

#[test]
fn ye_family_folds_to_farsi_yeh() {
    assert_eq!(fold_letter('\u{064A}'), FARSI_YEH); // ي Arabic yeh
    assert_eq!(fold_letter('\u{0649}'), FARSI_YEH); // ى alef maksura
    assert_eq!(fold_letter('\u{06D0}'), FARSI_YEH); // ې e
    assert_eq!(fold_letter('\u{063D}'), FARSI_YEH);
    assert_eq!(fold_letter('\u{063F}'), FARSI_YEH);
    assert_eq!(fold_letter(FARSI_YEH), FARSI_YEH);
}

#[test]
fn he_family_folds_to_gol_he() {
    assert_eq!(fold_letter('\u{0647}'), GOL_HE); // ه Arabic heh
    assert_eq!(fold_letter('\u{06D5}'), GOL_HE); // ە ae
    assert_eq!(fold_letter(GOL_HE), GOL_HE);
}

#[test]
fn izafat_and_teh_marbuta_fold() {
    assert_eq!(fold_letter('\u{06C0}'), '\u{06C2}'); // ۀ -> ۂ
    assert_eq!(fold_letter('\u{0629}'), '\u{06C3}'); // ة -> ۃ
}

#[test]
fn arabic_indic_digits_fold_to_urdu_digits() {
    for i in 0..10u32 {
        let arabic = char::from_u32(0x0660 + i).unwrap();
        let urdu = char::from_u32(0x06F0 + i).unwrap();
        assert_eq!(fold_letter(arabic), urdu, "digit {i}");
        assert_eq!(fold_letter(urdu), urdu, "digit {i} already Urdu");
    }
}

#[test]
fn kaf_and_keheh_compare_equal_in_a_real_word() {
    // كتاب (Arabic keyboard) vs کتاب (Urdu keyboard) — "book".
    let arabic_typed = "\u{0643}\u{062A}\u{0627}\u{0628}";
    let urdu_typed = "\u{06A9}\u{062A}\u{0627}\u{0628}";

    assert_ne!(arabic_typed, urdu_typed, "precondition: different bytes");
    assert!(eq_normalized(arabic_typed, urdu_typed));
    assert_eq!(normalize(arabic_typed), urdu_typed);
}

// ===========================================================================
// The folds that MUST NEVER happen — the reason this crate exists
// ===========================================================================

#[test]
fn alef_madda_is_never_plain_alef() {
    // آم "mango" must not collapse to ام.
    assert_eq!(fold_letter(ALEF_MADDA), ALEF_MADDA);

    let mango = "\u{0622}\u{0645}"; // آم
    let other = "\u{0627}\u{0645}"; // ام
    assert!(!eq_normalized(mango, other));
    assert_eq!(normalize(mango), mango);
}

#[test]
fn bari_yeh_is_never_choti_yeh() {
    // کے "of" must not collapse to کی "whose".
    assert_eq!(fold_letter(BARI_YEH), BARI_YEH);

    let ke = "\u{06A9}\u{06D2}"; // کے
    let ki = "\u{06A9}\u{06CC}"; // کی
    assert!(!eq_normalized(ke, ki));
    assert_eq!(normalize(ke), ke);
}

#[test]
fn do_chashmi_he_is_never_gol_he() {
    // تھا "was" must not become تہا, which is not a word.
    assert_eq!(fold_letter(DO_CHASHMI_HE), DO_CHASHMI_HE);

    let tha = "\u{062A}\u{06BE}\u{0627}"; // تھا
    let nonsense = "\u{062A}\u{06C1}\u{0627}"; // تہا
    assert!(!eq_normalized(tha, nonsense));
    assert_eq!(normalize(tha), tha);
}

#[test]
fn hamza_is_not_an_aerab() {
    assert!(!is_aerab_char(HAMZA_ABOVE)); // U+0654 hamza above
    assert!(!is_aerab_char('\u{0655}')); // hamza below

    // کوئی "someone", spelled with a combining hamza rather than U+0626.
    let koi = "\u{06A9}\u{0648}\u{06CC}\u{0654}"; // ک و ی + hamza
    assert_eq!(strip_aerab(koi), koi);
    assert_eq!(normalize(koi), koi);

    // ...and the same word with the precomposed ئ U+0626 is left alone too.
    let koi_precomposed = "\u{06A9}\u{0648}\u{0626}\u{06CC}";
    assert_eq!(normalize(koi_precomposed), koi_precomposed);
}

#[test]
fn the_aerab_range_has_a_hole_exactly_at_hamza() {
    // The two neighbours on each side are aerab; hamza itself is not. If a
    // future edit widens the range by one, this test is the tripwire.
    assert!(is_aerab_char('\u{0652}'));
    assert!(is_aerab_char('\u{0653}'));
    assert!(!is_aerab_char('\u{0654}'));
    assert!(!is_aerab_char('\u{0655}'));
    assert!(is_aerab_char('\u{0656}'));
    assert!(is_aerab_char('\u{0657}'));
}

// ===========================================================================
// Aerab and tatweel
// ===========================================================================

#[test]
fn aerab_are_stripped() {
    assert!(is_aerab_char('\u{064E}')); // zabar / fatha
    assert!(is_aerab_char('\u{0650}')); // zer / kasra
    assert!(is_aerab_char('\u{064F}')); // pesh / damma
    assert!(is_aerab_char('\u{0651}')); // shadda
    assert!(is_aerab_char('\u{0652}')); // sukun / jazm
    assert!(is_aerab_char('\u{0670}')); // khari zabar
    assert!(is_aerab_char('\u{06D6}')); // Quranic mark
    assert!(is_aerab_char('\u{08E0}')); // Arabic Extended-A mark

    assert!(!is_aerab_char(KEHEH));
    assert!(!is_aerab_char('a'));
    assert!(!is_aerab_char(' '));

    // کِتاب -> کتاب
    let with_zer = "\u{06A9}\u{0650}\u{062A}\u{0627}\u{0628}";
    let plain = "\u{06A9}\u{062A}\u{0627}\u{0628}";
    assert_eq!(strip_aerab(with_zer), plain);
    assert_eq!(normalize(with_zer), plain);
}

#[test]
fn tatweel_is_stripped() {
    assert_eq!(TATWEEL, '\u{0640}');

    // کتـــاب -> کتاب
    let stretched = "\u{06A9}\u{062A}\u{0640}\u{0640}\u{0640}\u{0627}\u{0628}";
    let plain = "\u{06A9}\u{062A}\u{0627}\u{0628}";
    assert_eq!(strip_tatweel(stretched), plain);
    assert_eq!(normalize(stretched), plain);
}

#[test]
fn strip_helpers_do_only_their_own_job() {
    // strip_tatweel must not fold letters.
    assert_eq!(strip_tatweel("\u{0643}\u{0640}"), "\u{0643}");
    // strip_aerab must not fold letters either.
    assert_eq!(strip_aerab("\u{0643}\u{064E}"), "\u{0643}");
}

// ===========================================================================
// Presentation forms and ligatures
// ===========================================================================

#[test]
fn every_presentation_form_maps_to_an_arabic_base() {
    for cp in 0xFE80..=0xFEF4u32 {
        let ch = char::from_u32(cp).unwrap();
        let base =
            presentation_base(ch).unwrap_or_else(|| panic!("U+{cp:04X} has no base in the table"));
        assert!(
            ('\u{0621}'..='\u{064A}').contains(&base),
            "U+{cp:04X} mapped to U+{:04X}, outside the Arabic letter block",
            base as u32
        );
    }
}

#[test]
fn presentation_forms_outside_the_range_return_none() {
    assert_eq!(presentation_base(KEHEH), None);
    assert_eq!(presentation_base('a'), None);
    assert_eq!(presentation_base('\u{FE7F}'), None); // just below the range
    assert_eq!(presentation_base('\u{FEF5}'), None); // ligature, not a letter
    assert_eq!(presentation_base('\u{FEFF}'), None); // BOM
}

#[test]
fn presentation_forms_then_folding_reach_urdu_codepoints() {
    // ﻛ U+FEDB kaf initial -> ك U+0643 -> ک U+06A9
    assert_eq!(presentation_base('\u{FEDB}'), Some(ARABIC_KAF));
    assert_eq!(fold_letter(presentation_base('\u{FEDB}').unwrap()), KEHEH);

    // ﻫ U+FEEB heh initial -> ه U+0647 -> ہ U+06C1
    assert_eq!(fold_letter(presentation_base('\u{FEEB}').unwrap()), GOL_HE);

    // ﻲ U+FEF2 yeh final -> ي U+064A -> ی U+06CC
    assert_eq!(
        fold_letter(presentation_base('\u{FEF2}').unwrap()),
        FARSI_YEH
    );

    // ﺁ U+FE81 alef-madda isolated -> آ, and stays آ.
    assert_eq!(presentation_base('\u{FE81}'), Some(ALEF_MADDA));
    assert_eq!(fold_letter(ALEF_MADDA), ALEF_MADDA);
}

#[test]
fn all_eight_lam_alef_ligatures_expand() {
    for cp in 0xFEF5..=0xFEFCu32 {
        let ch = char::from_u32(cp).unwrap();
        let (first, second) =
            expand_ligature(ch).unwrap_or_else(|| panic!("U+{cp:04X} did not expand"));
        assert_eq!(first, LAM, "U+{cp:04X} should start with lam");
        assert!(
            matches!(second, '\u{0622}' | '\u{0623}' | '\u{0625}' | '\u{0627}'),
            "U+{cp:04X} expanded to an unexpected second letter"
        );
    }

    assert_eq!(expand_ligature('\u{FEFB}'), Some((LAM, ALEF)));
    assert_eq!(expand_ligature('\u{FEF5}'), Some((LAM, ALEF_MADDA))); // madda kept
    assert_eq!(expand_ligature(LAM), None);
    assert_eq!(expand_ligature('a'), None);
}

#[test]
fn ligature_expands_inside_a_word() {
    // ﻻہور -> لاہور  ("Lahore")
    let from_pdf = "\u{FEFB}\u{06C1}\u{0648}\u{0631}";
    let spelled = "\u{0644}\u{0627}\u{06C1}\u{0648}\u{0631}";

    assert_eq!(normalize(from_pdf), spelled);
    assert!(eq_normalized(from_pdf, spelled));
    // The expansion also fixes the character count.
    assert_eq!(normalize(from_pdf).chars().count(), 5);
}

// ===========================================================================
// Digits
// ===========================================================================

#[test]
fn digits_are_not_ascii_folded_by_default() {
    let urdu_2024 = "\u{06F2}\u{06F0}\u{06F2}\u{06F4}"; // ۲۰۲۴
    assert_eq!(normalize(urdu_2024), urdu_2024);
}

#[test]
fn ascii_digits_is_opt_in_and_covers_both_blocks() {
    let options = Options {
        ascii_digits: true,
        ..Options::default()
    };

    assert_eq!(
        normalize_with("\u{06F2}\u{06F0}\u{06F2}\u{06F4}", &options),
        "2024"
    );
    // Arabic-Indic input folds to Urdu digits first, then to ASCII.
    assert_eq!(
        normalize_with("\u{0662}\u{0660}\u{0662}\u{0664}", &options),
        "2024"
    );

    for i in 0..10u32 {
        let expected = char::from_u32(u32::from(b'0') + i).unwrap();
        assert_eq!(
            to_ascii_digit(char::from_u32(0x0660 + i).unwrap()),
            Some(expected)
        );
        assert_eq!(
            to_ascii_digit(char::from_u32(0x06F0 + i).unwrap()),
            Some(expected)
        );
    }
    assert_eq!(to_ascii_digit('7'), None);
    assert_eq!(to_ascii_digit(KEHEH), None);
}

#[test]
fn ascii_digits_works_without_letter_folding() {
    // With fold_letters off, to_ascii_digit must still handle the Arabic-Indic
    // block directly rather than relying on the fold to U+06Fx.
    let options = Options {
        ascii_digits: true,
        fold_letters: false,
        ..Options::default()
    };
    assert_eq!(
        normalize_with("\u{0662}\u{0660}\u{0662}\u{0664}", &options),
        "2024"
    );
}

// ===========================================================================
// Format marks and whitespace
// ===========================================================================

#[test]
fn invisible_marks_are_stripped() {
    let plain = "\u{06A9}\u{062A}\u{0627}\u{0628}";
    for mark in [
        '\u{200B}', // zero-width space
        '\u{200C}', // ZWNJ
        '\u{200D}', // ZWJ
        '\u{200E}', // LRM
        '\u{200F}', // RLM
        '\u{061C}', // Arabic letter mark
        '\u{202B}', // RLE
        '\u{202E}', // RLO
        '\u{2067}', // RLI
        '\u{FEFF}', // BOM
    ] {
        let polluted = format!("\u{06A9}\u{062A}{mark}\u{0627}\u{0628}");
        assert_eq!(
            normalize(&polluted),
            plain,
            "U+{:04X} was not stripped",
            mark as u32
        );
    }
}

#[test]
fn whitespace_is_collapsed_and_trimmed() {
    // اردو زبان with ragged spacing.
    let ragged = "  \u{0627}\u{0631}\u{062F}\u{0648}   \u{0632}\u{0628}\u{0627}\u{0646}  ";
    let tidy = "\u{0627}\u{0631}\u{062F}\u{0648} \u{0632}\u{0628}\u{0627}\u{0646}";
    assert_eq!(normalize(ragged), tidy);

    // Tabs, newlines and NBSP all become one plain space.
    assert_eq!(normalize("a\t\n\u{00A0} b"), "a b");

    // A zero-width space wedged inside a run of blanks must not defeat it.
    assert_eq!(normalize("a \u{200B} b"), "a b");
}

#[test]
fn whitespace_can_be_left_alone() {
    let options = Options {
        collapse_whitespace: false,
        ..Options::default()
    };
    assert_eq!(normalize_with("  a   b  ", &options), "  a   b  ");
}

// ===========================================================================
// Options
// ===========================================================================

#[test]
fn defaults_are_what_the_docs_say() {
    let d = Options::default();
    assert!(d.expand_presentation_forms);
    assert!(d.fold_letters);
    assert!(d.strip_aerab);
    assert!(d.strip_tatweel);
    assert!(d.strip_format_marks);
    assert!(d.collapse_whitespace);
    assert!(!d.ascii_digits, "ascii_digits must be opt-in");
}

#[test]
fn options_none_is_the_identity() {
    let none = Options::none();
    let messy = "  \u{FEFB}\u{0643}\u{0640}\u{064E}\u{06F1}  \t ";
    assert_eq!(normalize_with(messy, &none), messy);
}

#[test]
fn options_can_be_built_with_struct_update_syntax() {
    // This is the compile-time reason Options is not #[non_exhaustive].
    let o = Options {
        strip_aerab: false,
        ..Options::default()
    };
    // Arabic kaf + zabar. The zabar stays, but the kaf still folds.
    let with_aerab = "\u{0643}\u{064E}";
    assert_eq!(normalize_with(with_aerab, &o), "\u{06A9}\u{064E}");
}

#[test]
fn each_step_can_be_isolated() {
    let sample = "\u{FEFB}\u{0643}\u{0640}\u{064E}"; // ligature, kaf, tatweel, zabar

    let only_ligature = Options {
        expand_presentation_forms: true,
        ..Options::none()
    };
    assert_eq!(
        normalize_with(sample, &only_ligature),
        "\u{0644}\u{0627}\u{0643}\u{0640}\u{064E}"
    );

    let only_tatweel = Options {
        strip_tatweel: true,
        ..Options::none()
    };
    assert_eq!(
        normalize_with(sample, &only_tatweel),
        "\u{FEFB}\u{0643}\u{064E}"
    );

    let only_folding = Options {
        fold_letters: true,
        ..Options::none()
    };
    assert_eq!(
        normalize_with(sample, &only_folding),
        "\u{FEFB}\u{06A9}\u{0640}\u{064E}"
    );
}

// ===========================================================================
// Whole-function properties
// ===========================================================================

/// Inputs that exercise every branch, kept in one place so the property tests
/// below all run over the same material.
const CORPUS: &[&str] = &[
    "",
    " ",
    "\t\n  \t",
    "hello world",
    "ASCII with 123 digits",
    "\u{0643}\u{062A}\u{0627}\u{0628}",                     // كتاب
    "\u{06A9}\u{062A}\u{0627}\u{0628}",                     // کتاب
    "\u{06A9}\u{062A}\u{0640}\u{0640}\u{0627}\u{0628}",     // کتـــاب
    "\u{FEFB}\u{06C1}\u{0648}\u{0631}",                     // ﻻہور
    "\u{0622}\u{0645}",                                     // آم
    "\u{06A9}\u{06D2}",                                     // کے
    "\u{062A}\u{06BE}\u{0627}",                             // تھا
    "\u{06A9}\u{0648}\u{06CC}\u{0654}",                     // کوئی, combining hamza
    "\u{06F2}\u{06F0}\u{06F2}\u{06F4}",                     // ۲۰۲۴
    "\u{0662}\u{0660}\u{0662}\u{0664}",                     // ٢٠٢٤
    "\u{FEFF}\u{200F}  \u{06A9}\u{0650}\u{062A}  \u{200B}", // BOM, RLM, aerab, ZWSP
    "mixed \u{06A9}\u{062A}\u{0627}\u{0628} and English",
];

#[test]
fn normalize_is_idempotent() {
    for input in CORPUS {
        let once = normalize(input);
        let twice = normalize(&once);
        assert_eq!(once, twice, "not idempotent for {input:?}");
    }
}

#[test]
fn every_preset_is_idempotent() {
    let presets = [
        Options::default(),
        Options::none(),
        Options {
            ascii_digits: true,
            ..Options::default()
        },
        Options {
            collapse_whitespace: false,
            strip_aerab: false,
            ..Options::default()
        },
    ];

    for options in &presets {
        for input in CORPUS {
            let once = normalize_with(input, options);
            let twice = normalize_with(&once, options);
            assert_eq!(once, twice, "not idempotent for {input:?} with {options:?}");
        }
    }
}

#[test]
fn empty_input_stays_empty() {
    assert_eq!(normalize(""), "");
    assert_eq!(strip_aerab(""), "");
    assert_eq!(strip_tatweel(""), "");
    assert!(eq_normalized("", ""));
}

#[test]
fn whitespace_only_input_collapses_to_empty() {
    assert_eq!(normalize("   "), "");
    assert_eq!(normalize("\t\n\r "), "");
    assert_eq!(normalize("\u{200B}\u{FEFF}"), "");
}

#[test]
fn ascii_and_latin_text_is_untouched() {
    assert_eq!(normalize("hello world"), "hello world");
    assert_eq!(normalize("Rust 1.0 (2015)"), "Rust 1.0 (2015)");
    assert_eq!(
        normalize("caf\u{00E9} na\u{00EF}ve"),
        "caf\u{00E9} na\u{00EF}ve"
    );

    for ch in "abcXYZ0123456789 .,;:!?()[]{}-_/\\@#$%^&*+=".chars() {
        assert_eq!(fold_letter(ch), ch, "{ch:?} should not fold");
        assert!(!is_aerab_char(ch), "{ch:?} should not be aerab");
    }
}

#[test]
fn already_normalized_urdu_is_unchanged() {
    // اردو زبان — clean Urdu going in should come out byte-identical.
    let clean = "\u{0627}\u{0631}\u{062F}\u{0648} \u{0632}\u{0628}\u{0627}\u{0646}";
    assert_eq!(normalize(clean), clean);
}

#[test]
fn eq_normalized_is_reflexive_and_symmetric() {
    for a in CORPUS {
        assert!(eq_normalized(a, a), "not reflexive for {a:?}");
        for b in CORPUS {
            assert_eq!(
                eq_normalized(a, b),
                eq_normalized(b, a),
                "not symmetric for {a:?} / {b:?}"
            );
        }
    }
}

#[test]
fn a_realistic_pdf_paste_normalizes_to_typed_text() {
    // What comes out of a PDF: BOM, presentation forms, a ligature, tatweel,
    // a stray RLM, and ragged whitespace.
    let from_pdf = "\u{FEFF}\u{FEDB}\u{062A}\u{0640}\u{0627}\u{0628}  \u{200F} \u{FEFB}\u{06C1}\u{0648}\u{0631}";
    // What someone types: کتاب لاہور
    let typed = "\u{06A9}\u{062A}\u{0627}\u{0628} \u{0644}\u{0627}\u{06C1}\u{0648}\u{0631}";

    assert_eq!(normalize(from_pdf), typed);
    assert!(eq_normalized(from_pdf, typed));
}
