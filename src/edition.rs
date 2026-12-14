//! Which `cmr4.exe` this is, and the one fix the launcher applies to it.
//!
//! Builds are identified by SHA-256 (`rea_launcher::identify`); the fix is
//! a `rea_launcher::patch::PatchSet`, applied from the pristine bytes to the
//! private runtime copy only. A build the table doesn't know gets the fix
//! only where its [`SIGNATURE`] (the whole instruction around the site,
//! unique in every known build) occurs exactly once
//! (`patch::signature_toggle`, issue #5); otherwise it runs as it is,
//! without the widescreen view. Either way the player is asked to report
//! the digest, and `launcher.log` says what was done and where.

use rea_launcher::identify::{self, Known, hex, hex32};
use rea_launcher::patch::{self, At, PatchError, PatchSet, PatchSite, Toggle};
use rea_launcher::pe::{Format, Pe};

/// `cmr4.exe` 1.0.0.0, 3,756,032 bytes, as installed (the build the
/// community 16:9 fix and this launcher were tested on).
pub const V1_0: [u8; 32] =
    hex32("7dca9f4cab16bc1a98df8871f3d20aec4cd931a818ea0899db86c83c1f712b41");
/// The same build with the widescreen fix applied (by this launcher, or
/// by hand with the community fix before).
pub const V1_0_WIDESCREEN: [u8; 32] =
    hex32("60e0267bebb5894aa4e2f2b791ca9e338c9469433c9b9192c5772174c1bcc0b2");
/// Czech retail DVD re-release (`cmr4.exe`, 7,290,880 bytes; issue #3),
/// verified byte-identical at `0x07_7826` (`24 c7 44 24 04 00 00 80 3f e8 60 02 0a 00`).
pub const CZECH_DVD: [u8; 32] =
    hex32("9da6d7dc272c9899eb316fdd3d095f8e629a5b2163f29eddc6adee4cfe26e6ac");

/// Every known `cmr4.exe`, by its own SHA-256.
pub static EDITIONS: [Known<&str>; 3] = [
    Known::new(
        "7dca9f4cab16bc1a98df8871f3d20aec4cd931a818ea0899db86c83c1f712b41",
        "cmr4.exe 1.0.0.0",
    ),
    Known::new(
        "60e0267bebb5894aa4e2f2b791ca9e338c9469433c9b9192c5772174c1bcc0b2",
        "cmr4.exe 1.0.0.0 with the 16:9 fix already applied",
    ),
    Known::new(
        "9da6d7dc272c9899eb316fdd3d095f8e629a5b2163f29eddc6adee4cfe26e6ac",
        "cmr4.exe (Czech retail DVD)",
    ),
];

/// The camera constant the community "16:9 Low" fix changes:
/// `mov dword [esp+4], 1.0f` → `0.75f` (VA 0x477826).
pub const ORIGINAL: [u8; 6] = [0x04, 0x00, 0x00, 0x80, 0x3f, 0xe8];
pub const PATCHED: [u8; 6] = [0x04, 0x00, 0x00, 0x40, 0x3f, 0xe8];

/// AuToMaNiAk005's 16:9 Low fix: the camera's horizontal factor 1.0 →
/// 0.75. Correct only when the game renders 4:3 and dgVoodoo stretches the
/// frame to 16:9 (`registry::game_mode`).
pub const WIDESCREEN: PatchSet = PatchSet {
    name: "widescreen",
    summary: "The full 16:9 view: the game draws a 4:3 frame that is stretched to fill a 16:9 screen",
    editions: &[V1_0, CZECH_DVD],
    sites: &[PatchSite {
        at: At::Offset(0x07_7826),
        original: &ORIGINAL,
        patched: &PATCHED,
        note: "camera horizontal factor 1.0 → 0.75 (16:9 Low)",
    }],
    caves: &[],
    results: &[(V1_0, V1_0_WIDESCREEN)],
};

/// The widescreen site with its instruction context, for builds the table
/// doesn't know: `sub esp, 0x24; mov dword [esp+4], 1.0f; call` (the start
/// of the camera setup function, file offset 0x07_7820 in 1.0.0.0 and the
/// Czech DVD). Exactly one occurrence in 1.0.0.0 and in its widescreen
/// build (`the_signature_is_unique_in_the_real_build`); the 6-byte
/// [`ORIGINAL`] alone would also match there, but the prologue makes a
/// stray match in another build far less likely.
pub const SIGNATURE: [u8; 12] = [
    0x83, 0xec, 0x24, 0xc7, 0x44, 0x24, 0x04, 0x00, 0x00, 0x80, 0x3f, 0xe8,
];
/// [`SIGNATURE`] with the fix: the same bytes as [`PATCHED`] at the site.
pub const SIGNATURE_PATCHED: [u8; 12] = [
    0x83, 0xec, 0x24, 0xc7, 0x44, 0x24, 0x04, 0x00, 0x00, 0x40, 0x3f, 0xe8,
];
/// Where [`ORIGINAL`] starts inside [`SIGNATURE`].
pub const SIGNATURE_SITE: usize = 6;

/// How the fix was found in a build the table doesn't know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signature {
    /// A known build: the table's offset is used, no search.
    NotSearched,
    /// [`SIGNATURE`] (or its patched form) occurs exactly once; the site
    /// is at this file offset.
    Unique(usize),
    /// Not exactly one occurrence: the build runs unpatched.
    NotUnique { original: usize, patched: usize },
    /// One occurrence, but not inside an executable section of a 32-bit
    /// PE image (the site would be at this file offset): the build runs
    /// unpatched.
    NotCode(usize),
}

/// Where players report a build the launcher doesn't know.
pub const ISSUE_URL: &str =
    "https://github.com/akitaonrails/rea-colin-mcrae-4/issues/new?template=unknown-edition.yml";

/// What the launcher found and will run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    /// SHA-256 of the game's own `cmr4.exe`, lower-case hex.
    pub sha256: String,
    /// The build's name, or None for an unknown build.
    pub edition: Option<&'static str>,
    /// The bytes for the runtime's `cmr4.exe`.
    pub bytes: Vec<u8>,
    /// Whether `bytes` carry the widescreen fix.
    pub widescreen: bool,
    /// For an unknown build, whether the fix's site was found.
    pub signature: Signature,
}

impl Prepared {
    /// The line for `launcher.log`.
    pub fn describe(&self) -> String {
        let fix = if self.widescreen {
            "applied"
        } else {
            "not applied"
        };
        let how = match self.signature {
            Signature::NotSearched => String::new(),
            Signature::Unique(at) => format!(
                " (unknown build: located by its signature, one match, site at file offset 0x{at:06x})"
            ),
            Signature::NotUnique { original, patched } => format!(
                " (unknown build: its signature matched {original} time(s) unpatched and {patched} time(s) patched, not exactly once, so nothing was changed)"
            ),
            Signature::NotCode(at) => format!(
                " (unknown build: its signature matched once, at file offset 0x{at:06x}, but not in the code of a 32-bit Windows program, so nothing was changed)"
            ),
        };
        format!(
            "cmr4.exe SHA-256 {}: {}; widescreen fix {fix}{how}",
            self.sha256,
            self.edition.unwrap_or("unknown build"),
        )
    }

    /// Whether an unknown build still gets the widescreen fix (its site
    /// was found by [`SIGNATURE`]).
    pub fn fixable(&self) -> bool {
        matches!(self.signature, Signature::Unique(_))
    }
}

/// The issue form with the build's SHA-256 already filled in (GitHub issue
/// forms take a field's value from a query parameter named by its `id`).
pub fn report_url(sha256: &str) -> String {
    format!("{ISSUE_URL}&sha256={sha256}")
}

/// The window's one-line note for an unknown build; the code travels in
/// the Report button's link ([`report_url`]) and `launcher.log`.
/// `fixable`: the widescreen fix's site was found ([`Prepared::fixable`]).
pub fn unknown_short(fixable: bool) -> &'static str {
    if fixable {
        "A cmr4.exe the launcher doesn't know yet: the widescreen fix was found in it and is used."
    } else {
        "A cmr4.exe the launcher doesn't know yet: it plays without the widescreen fix."
    }
}

/// The plain-language note for an unknown build, with the report link.
pub fn unknown_message(sha256: &str, fixable: bool) -> String {
    let view = if fixable {
        "The widescreen fix's code was found exactly once in it (see launcher.log), so 16:9 resolutions get the fix. If the 16:9 view looks wrong, choose a 4:3 resolution and tell us."
    } else {
        "The game still runs, with its own view: the widescreen fix's code wasn't found exactly once in this build's code, so the launcher left it alone."
    };
    format!(
        "This cmr4.exe is a version the launcher doesn't know yet. {view} Send us the code below and we'll add your build: {ISSUE_URL} (code: {sha256})."
    )
}

/// The fix applied to (or taken out of) a build the table doesn't know,
/// by its [`SIGNATURE`]: only when the signature and its patched form
/// together occur exactly once (`patch::signature_toggle`), and that one
/// match lies inside an executable section of a 32-bit PE image
/// ([`in_code`]). Anything else leaves the bytes alone.
fn by_signature(source: &[u8], widescreen: bool) -> (Vec<u8>, bool, Signature) {
    let unchanged = |signature| (source.to_vec(), false, signature);
    let mut bytes = source.to_vec();
    let toggle =
        match patch::signature_toggle(&mut bytes, &SIGNATURE, &SIGNATURE_PATCHED, widescreen) {
            Ok(toggle) => toggle,
            Err(PatchError::Signature {
                original, patched, ..
            }) => return unchanged(Signature::NotUnique { original, patched }),
            Err(_) => {
                return unchanged(Signature::NotUnique {
                    original: 0,
                    patched: 0,
                });
            }
        };
    // The one occurrence before the toggle (the same place after it).
    let probe = match toggle {
        Toggle::Patched | Toggle::AlreadyOriginal => &SIGNATURE,
        Toggle::Restored | Toggle::AlreadyPatched => &SIGNATURE_PATCHED,
    };
    let start = source
        .windows(probe.len())
        .position(|window| window == probe)
        .expect("signature_toggle found exactly one occurrence");
    let site = start + SIGNATURE_SITE;
    if !in_code(source, start, SIGNATURE.len()) {
        return unchanged(Signature::NotCode(site));
    }
    (bytes, widescreen, Signature::Unique(site))
}

/// Whether `len` bytes from file offset `start` lie inside one executable
/// section of a 32-bit PE image (`cmr4.exe` is one; a match in data, in
/// the headers or in an image that isn't PE32 is not the camera code).
fn in_code(bytes: &[u8], start: usize, len: usize) -> bool {
    Pe::parse(bytes).is_ok_and(|pe| {
        pe.format == Format::Pe32
            && pe.section_at_offset(start).is_some_and(|section| {
                section.is_executable() && section.raw_range().contains(&(start + len - 1))
            })
    })
}

/// The runtime's `cmr4.exe` from the game's `source` bytes: a known build
/// (the fast path, by SHA-256 and the table's offset) with the widescreen
/// fix when `widescreen` is wanted, or without it; an unknown build by
/// [`SIGNATURE`] when it occurs exactly once, else exactly as it is.
pub fn prepare(source: &[u8], widescreen: bool) -> Prepared {
    let sha256 = hex(&identify::sha256(source));
    let edition = identify::identify(source, &EDITIONS).ok().copied();
    let fixed = if widescreen {
        patch::apply_sets(source, &[&WIDESCREEN])
    } else {
        patch::unpatch(source, &[&WIDESCREEN])
    };
    match fixed {
        Ok(bytes) => Prepared {
            sha256,
            edition: edition.or(Some("a known cmr4.exe")),
            bytes,
            widescreen,
            signature: Signature::NotSearched,
        },
        Err(_) => {
            let (bytes, widescreen, signature) = by_signature(source, widescreen);
            Prepared {
                sha256,
                edition: None,
                bytes,
                widescreen,
                signature,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_issue_link_names_the_unknown_edition_form() {
        // Read at compile time: the build fails if the form is renamed.
        let form = include_str!("../.github/ISSUE_TEMPLATE/unknown-edition.yml");
        assert!(ISSUE_URL.ends_with("?template=unknown-edition.yml"));
        assert!(form.starts_with("name: Unknown edition\n"));
    }

    /// A tiny stand-in with the site's original bytes at its offset (no
    /// game bytes): its hash is not a known build.
    fn synthetic() -> Vec<u8> {
        let mut bytes = vec![0x90; 0x07_7900];
        bytes[0x07_7826..0x07_782c].copy_from_slice(&ORIGINAL);
        bytes
    }

    #[test]
    fn the_site_has_golden_bytes_and_is_all_or_nothing() {
        patch::testing::assert_golden(&WIDESCREEN, &synthetic());
    }

    #[test]
    #[ignore = "needs CMR4_GAME_DIR"]
    fn the_real_build_patches_to_the_recorded_hash() {
        // CMR4_GAME_DIR=<game folder> cargo test -- --ignored
        patch::testing::assert_real_game("CMR4_GAME_DIR", &[&WIDESCREEN]);
    }

    /// Where [`moved`] puts its signatures: inside `.text`, at file
    /// offset 0x08_1230 (not the known builds' 0x07_7820).
    const MOVED: usize = 0x08_1230;
    /// `.text` starts at file offset 0x200 in the synthetic image.
    const TEXT: usize = 0x200;

    /// A stand-in for an unknown build (no game bytes): a 32-bit PE image
    /// whose `.text` holds each `(file offset, bytes)` and whose `.rdata`
    /// follows it, so only the search can find the site.
    fn image_with(format: Format, at: &[(usize, &[u8])]) -> Vec<u8> {
        use rea_launcher::pe::synthetic::{self, CODE, DATA};
        let text = vec![0x90; 0x08_2000];
        let rdata = vec![0u8; 0x1000];
        let mut bytes = synthetic::image(
            format,
            0x40_0000,
            &[
                (".text", 0x1000, &text, CODE),
                (".rdata", 0x8_4000, &rdata, DATA),
            ],
        );
        for &(offset, signature) in at {
            bytes[offset..offset + signature.len()].copy_from_slice(signature);
        }
        bytes
    }

    fn moved(signature: &[u8]) -> Vec<u8> {
        image_with(Format::Pe32, &[(MOVED, signature)])
    }

    #[test]
    fn an_unknown_build_without_the_signature_runs_unchanged_with_its_digest() {
        // Zero matches. The 6 site bytes alone at the known builds' offset
        // aren't enough, in a raw buffer or in a PE image.
        let pe = image_with(Format::Pe32, &[(0x07_7826, &ORIGINAL)]);
        for source in [synthetic(), pe] {
            for want in [true, false] {
                let prepared = prepare(&source, want);
                assert_eq!(prepared.edition, None);
                assert!(!prepared.widescreen);
                assert!(!prepared.fixable());
                assert_eq!(
                    prepared.signature,
                    Signature::NotUnique {
                        original: 0,
                        patched: 0
                    }
                );
                assert_eq!(prepared.bytes, source, "never patched by guesswork");
                assert_eq!(prepared.sha256, hex(&identify::sha256(&source)));
                let line = prepared.describe();
                assert!(line.contains(&prepared.sha256), "{line}");
                assert!(line.contains("unknown build"), "{line}");
                assert!(line.contains("0 time(s) unpatched"), "{line}");
                assert!(line.contains("widescreen fix not applied"), "{line}");
            }
        }
        let message = unknown_message("abc", false);
        assert!(message.contains(ISSUE_URL) && message.contains("abc"));
        assert!(message.contains("left it alone"));
        assert!(message.contains("we'll add your build"));
    }

    #[test]
    fn an_unknown_build_gets_the_fix_where_its_signature_occurs_once() {
        let source = moved(&SIGNATURE);
        let site = MOVED + SIGNATURE_SITE;
        let prepared = prepare(&source, true);
        assert_eq!(prepared.edition, None);
        assert!(prepared.widescreen && prepared.fixable());
        assert_eq!(prepared.signature, Signature::Unique(site));
        let mut want = source.clone();
        want[site..site + PATCHED.len()].copy_from_slice(&PATCHED);
        assert_eq!(prepared.bytes, want, "only the site's one byte changes");
        let line = prepared.describe();
        assert!(
            line.contains(&prepared.sha256),
            "the digest is logged: {line}"
        );
        assert!(line.contains("widescreen fix applied"), "{line}");
        assert!(
            line.contains("one match, site at file offset 0x081236"),
            "{line}"
        );

        // A 4:3 resolution leaves it (and a build patched before) plain.
        for input in [&source, &prepared.bytes] {
            let plain = prepare(input, false);
            assert_eq!(plain.bytes, source);
            assert!(!plain.widescreen && plain.fixable());
            assert_eq!(plain.signature, Signature::Unique(site));
            assert!(plain.describe().contains("widescreen fix not applied"));
        }
        // Already patched: kept as it is.
        assert_eq!(prepare(&prepared.bytes, true).bytes, prepared.bytes);

        // Still an unknown build: the player is still asked to report it.
        let message = unknown_message("abc", true);
        assert!(message.contains("found exactly once") && message.contains("abc"));
        assert!(message.contains(ISSUE_URL));
        assert!(unknown_short(true).contains("widescreen fix was found"));
    }

    #[test]
    fn an_ambiguous_signature_leaves_an_unknown_build_alone() {
        // Two matches: two originals, or an original and a patched one.
        let twice = image_with(
            Format::Pe32,
            &[(TEXT + 0x10, &SIGNATURE), (MOVED, &SIGNATURE)],
        );
        let mixed = image_with(
            Format::Pe32,
            &[(TEXT + 0x10, &SIGNATURE_PATCHED), (MOVED, &SIGNATURE)],
        );
        let both_patched = image_with(
            Format::Pe32,
            &[
                (TEXT + 0x10, &SIGNATURE_PATCHED),
                (MOVED, &SIGNATURE_PATCHED),
            ],
        );
        for (input, original, patched) in [(&twice, 2, 0), (&mixed, 1, 1), (&both_patched, 0, 2)] {
            for want in [true, false] {
                let prepared = prepare(input, want);
                assert_eq!(&prepared.bytes, input, "nothing changes");
                assert!(!prepared.widescreen && !prepared.fixable());
                assert_eq!(
                    prepared.signature,
                    Signature::NotUnique { original, patched }
                );
                let line = prepared.describe();
                assert!(line.contains("not exactly once"), "{line}");
                assert!(line.contains(&prepared.sha256), "{line}");
            }
        }
    }

    #[test]
    fn a_single_match_outside_the_code_leaves_an_unknown_build_alone() {
        let rdata = TEXT + 0x08_2000; // `.rdata`'s file bytes
        // Not a PE image at all.
        let mut raw = vec![0x90; 0x09_0000];
        raw[MOVED..MOVED + SIGNATURE.len()].copy_from_slice(&SIGNATURE);
        let cases = [
            // In data, not code.
            image_with(Format::Pe32, &[(rdata + 0x40, &SIGNATURE)]),
            // Straddling the end of `.text` into `.rdata`.
            image_with(Format::Pe32, &[(rdata - 4, &SIGNATURE)]),
            // In the headers (past the section table, before `.text`).
            image_with(Format::Pe32, &[(0x1d0, &SIGNATURE)]),
            // Not a 32-bit image.
            image_with(Format::Pe32Plus, &[(MOVED, &SIGNATURE)]),
            raw,
        ];
        for input in &cases {
            for want in [true, false] {
                let prepared = prepare(input, want);
                assert_eq!(&prepared.bytes, input, "nothing changes");
                assert!(!prepared.widescreen && !prepared.fixable());
                assert!(matches!(prepared.signature, Signature::NotCode(_)));
                let line = prepared.describe();
                assert!(line.contains("not in the code"), "{line}");
            }
        }
    }

    #[test]
    fn the_signature_holds_the_site_and_differs_only_by_the_fix() {
        let site = SIGNATURE_SITE..SIGNATURE_SITE + ORIGINAL.len();
        assert_eq!(&SIGNATURE[site.clone()], &ORIGINAL);
        assert_eq!(&SIGNATURE_PATCHED[site], &PATCHED);
        let differ = (0..SIGNATURE.len())
            .filter(|&i| SIGNATURE[i] != SIGNATURE_PATCHED[i])
            .count();
        assert_eq!(differ, 1);
        // The signature starts where the table's site sits, minus the
        // prologue, in the known builds.
        assert_eq!(
            WIDESCREEN.sites[0].at,
            At::Offset(0x07_7820 + SIGNATURE_SITE)
        );
    }

    /// The game's own `cmr4.exe` from `CMR4_GAME_DIR`, read only.
    fn real_build() -> Vec<u8> {
        let dir = std::env::var_os("CMR4_GAME_DIR").expect("CMR4_GAME_DIR");
        std::fs::read(std::path::Path::new(&dir).join("cmr4.exe")).unwrap()
    }

    #[test]
    #[ignore = "needs CMR4_GAME_DIR"]
    fn the_signature_is_unique_in_the_real_build() {
        // CMR4_GAME_DIR=<game folder> cargo test -- --ignored: the
        // signature occurs once, in `.text`, at the table's site, in
        // 1.0.0.0 and its widescreen build, and the search alone produces
        // exactly the known widescreen build. Nothing is written.
        let bytes = real_build();
        let pristine = patch::unpatch(&bytes, &[&WIDESCREEN]).unwrap();
        assert_eq!(identify::sha256(&pristine), V1_0);
        let (fixed, on, signature) = by_signature(&pristine, true);
        assert!(on);
        assert_eq!(signature, Signature::Unique(0x07_7826));
        assert_eq!(identify::sha256(&fixed), V1_0_WIDESCREEN);
        let (plain, _, again) = by_signature(&fixed, false);
        assert_eq!(again, Signature::Unique(0x07_7826));
        assert_eq!(identify::sha256(&plain), V1_0);
        let pe = Pe::parse(&pristine).unwrap();
        assert_eq!(pe.section_at_offset(0x07_7820).unwrap().name, ".text");
    }

    #[test]
    #[ignore = "needs CMR4_GAME_DIR"]
    fn an_altered_real_build_takes_the_signature_path_to_the_same_bytes() {
        // The real build with one byte past the site changed (its last
        // byte, PE padding), so its SHA-256 is unknown: `prepare` falls to
        // the signature path, which must patch exactly what the hash path
        // patches on the unaltered build, both ways.
        let pristine = patch::unpatch(&real_build(), &[&WIDESCREEN]).unwrap();
        let last = pristine.len() - 1;
        let mut altered = pristine.clone();
        altered[last] ^= 0xff;
        for want in [true, false] {
            let known = prepare(&pristine, want);
            let unknown = prepare(&altered, want);
            assert_eq!(known.signature, Signature::NotSearched);
            assert_eq!(unknown.edition, None);
            assert_eq!(unknown.signature, Signature::Unique(0x07_7826));
            assert_eq!(unknown.widescreen, want);
            let mut expected = known.bytes.clone();
            expected[last] ^= 0xff;
            assert!(
                unknown.bytes == expected,
                "byte-identical but for the altered byte"
            );
        }
    }

    #[test]
    fn the_report_link_fills_in_the_forms_sha256_field() {
        let form = include_str!("../.github/ISSUE_TEMPLATE/unknown-edition.yml");
        assert!(form.contains("    id: sha256\n"));
        assert_eq!(report_url("abc"), format!("{ISSUE_URL}&sha256=abc"));
        assert!(unknown_short(false).contains("without the widescreen fix"));
    }

    #[test]
    fn the_table_names_all_known_digests() {
        assert_eq!(EDITIONS[0].sha256, V1_0);
        assert_eq!(EDITIONS[1].sha256, V1_0_WIDESCREEN);
        assert_eq!(EDITIONS[2].sha256, CZECH_DVD);
        assert_eq!(WIDESCREEN.editions, &[V1_0, CZECH_DVD]);
        assert_eq!(WIDESCREEN.results, &[(V1_0, V1_0_WIDESCREEN)]);
        let rows = patch::describe(&WIDESCREEN, None).unwrap();
        assert_eq!(rows[0].offset, 0x07_7826);
        assert!(patch::to_markdown(&rows).contains("077826"));
    }
}
