use std::collections::BTreeSet;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Sessions {
    pub a: Vec<String>,
    pub b: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Difference {
    pub common: Vec<String>,
    pub only_a: Vec<String>,
    pub only_b: Vec<String>,
    pub candidates: Vec<String>,
}

fn normalize(values: Vec<String>) -> BTreeSet<String> {
    values.into_iter().map(|s| s.trim().trim_end_matches('.').to_ascii_lowercase())
        .filter(|s| !s.is_empty()).collect()
}

pub fn compare(input: Sessions) -> Difference {
    let a = normalize(input.a);
    let b = normalize(input.b);
    Difference {
        common: a.intersection(&b).cloned().collect(),
        only_a: a.difference(&b).cloned().collect(),
        only_b: b.difference(&a).cloned().collect(),
        candidates: a.union(&b).filter(|s| ["entitlement", "satellite", "ntn", "satmode"]
            .iter().any(|keyword| s.contains(*keyword))).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_and_normalizes() {
        let d = compare(Sessions {
            a: vec!["Example.COM.".into(), "old.test".into()],
            b: vec!["example.com".into(), "entitlement.test".into()],
        });
        assert_eq!(d.common, vec!["example.com"]);
        assert_eq!(d.only_a, vec!["old.test"]);
        assert_eq!(d.only_b, vec!["entitlement.test"]);
        assert_eq!(d.candidates, vec!["entitlement.test"]);
    }
}
