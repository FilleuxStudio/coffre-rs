//! Generateur de mots de passe base sur l'aleatoire du systeme d'exploitation.

use rand::{rngs::OsRng, seq::SliceRandom, Rng};

#[derive(Clone, Debug)]
pub struct GenOptions {
    pub length: usize,
    pub lower: bool,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    pub avoid_ambiguous: bool,
}

impl Default for GenOptions {
    fn default() -> Self {
        GenOptions {
            length: 20,
            lower: true,
            upper: true,
            digits: true,
            symbols: true,
            avoid_ambiguous: true,
        }
    }
}

pub const MIN_LEN: usize = 8;
pub const MAX_LEN: usize = 64;

fn classes(o: &GenOptions) -> Vec<Vec<char>> {
    let filter = |s: &str| -> Vec<char> {
        s.chars()
            .filter(|c| !(o.avoid_ambiguous && "Il1O0o|`'\"".contains(*c)))
            .collect()
    };
    let mut v = Vec::new();
    if o.lower {
        v.push(filter("abcdefghijklmnopqrstuvwxyz"));
    }
    if o.upper {
        v.push(filter("ABCDEFGHIJKLMNOPQRSTUVWXYZ"));
    }
    if o.digits {
        v.push(filter("0123456789"));
    }
    if o.symbols {
        v.push(filter("!@#$%^&*()-_=+[]{};:,.<>?/~"));
    }
    if v.is_empty() {
        v.push(filter("abcdefghijklmnopqrstuvwxyz"));
    }
    v
}

/// Garantit au moins un caractere de chaque famille choisie.
pub fn generate(o: &GenOptions) -> String {
    let classes = classes(o);
    let len = o.length.clamp(MIN_LEN.max(classes.len()), MAX_LEN);
    let all: Vec<char> = classes.iter().flatten().copied().collect();
    let mut rng = OsRng;
    let mut out: Vec<char> = classes.iter().map(|c| c[rng.gen_range(0..c.len())]).collect();
    while out.len() < len {
        out.push(all[rng.gen_range(0..all.len())]);
    }
    out.shuffle(&mut rng);
    out.into_iter().collect()
}

/// Entropie theorique en bits (longueur x log2(taille de l'alphabet)).
pub fn entropy_bits(o: &GenOptions) -> f64 {
    let classes = classes(o);
    let alphabet = classes.iter().map(Vec::len).sum::<usize>() as f64;
    let len = o.length.clamp(MIN_LEN.max(classes.len()), MAX_LEN) as f64;
    len * alphabet.log2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_length_and_classes() {
        let o = GenOptions::default();
        for _ in 0..200 {
            let p = generate(&o);
            assert_eq!(p.chars().count(), 20);
            assert!(p.chars().any(|c| c.is_ascii_lowercase()));
            assert!(p.chars().any(|c| c.is_ascii_uppercase()));
            assert!(p.chars().any(|c| c.is_ascii_digit()));
            assert!(p.chars().any(|c| !c.is_ascii_alphanumeric()));
            assert!(!p.chars().any(|c| "Il1O0o|`'\"".contains(c)));
        }
    }

    #[test]
    fn digits_only_and_bounds() {
        let o = GenOptions {
            length: 3,
            lower: false,
            upper: false,
            digits: true,
            symbols: false,
            avoid_ambiguous: false,
        };
        let p = generate(&o);
        assert_eq!(p.len(), MIN_LEN);
        assert!(p.chars().all(|c| c.is_ascii_digit()));
        let big = GenOptions {
            length: 1000,
            ..GenOptions::default()
        };
        assert_eq!(generate(&big).chars().count(), MAX_LEN);
    }

    #[test]
    fn never_empty_even_without_class() {
        let o = GenOptions {
            lower: false,
            upper: false,
            digits: false,
            symbols: false,
            ..GenOptions::default()
        };
        assert!(!generate(&o).is_empty());
        assert!(entropy_bits(&GenOptions::default()) > 100.0);
    }

    #[test]
    fn outputs_differ() {
        let o = GenOptions::default();
        assert_ne!(generate(&o), generate(&o));
    }
}
