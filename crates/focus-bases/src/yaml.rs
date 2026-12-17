use std::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_saphyr::{DuplicateKeyPolicy, MergeKeyPolicy, NonFiniteFloatPolicy, Options};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Yaml {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Sequence(Vec<Yaml>),
    Mapping(Mapping),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Number {
    Natural(u64),
    Negative(i64),
    Float(f64),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Mapping(Vec<(Yaml, Yaml)>);

pub(crate) fn parse(source: &str) -> Result<Yaml, String> {
    let mut options = Options::default();
    options.duplicate_keys = DuplicateKeyPolicy::Error;
    options.merge_keys = MergeKeyPolicy::Merge;
    options.strict_booleans = true;
    options.leading_zero_numbers_as_strings = true;
    options.lowercase_radix_prefixes_only = true;
    options.allow_numeric_underscores = false;
    options.non_finite_float_policy = NonFiniteFloatPolicy::PassThrough;
    options.with_snippet = false;
    serde_saphyr::from_str_with_options::<Option<Yaml>>(source, options)
        .map(|root| root.unwrap_or(Yaml::Null))
        .map_err(|e| e.to_string())
}

impl Yaml {
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Yaml::String(text) => Some(text),
            _ => None,
        }
    }

    pub(crate) fn is_null(&self) -> bool {
        matches!(self, Yaml::Null)
    }
}

impl Number {
    pub(crate) fn as_f64(self) -> Option<f64> {
        Some(match self {
            Number::Natural(n) => n as f64,
            Number::Negative(n) => n as f64,
            Number::Float(f) => f,
        })
    }

    pub(crate) fn as_u64(self) -> Option<u64> {
        match self {
            Number::Natural(n) => Some(n),
            _ => None,
        }
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Number::Natural(n) => write!(f, "{n}"),
            Number::Negative(n) => write!(f, "{n}"),
            Number::Float(x) if x.is_nan() => f.write_str(".nan"),
            Number::Float(x) if x.is_infinite() => {
                f.write_str(if *x > 0.0 { ".inf" } else { "-.inf" })
            }
            Number::Float(x) => write!(f, "{x:?}"),
        }
    }
}

impl Mapping {
    pub(crate) fn get(&self, name: &str) -> Option<&Yaml> {
        self.0
            .iter()
            .find(|(key, _)| key.as_str() == Some(name))
            .map(|(_, value)| value)
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, (Yaml, Yaml)> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a Mapping {
    type Item = &'a (Yaml, Yaml);
    type IntoIter = std::slice::Iter<'a, (Yaml, Yaml)>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'de> Deserialize<'de> for Yaml {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Yaml, D::Error> {
        deserializer.deserialize_any(YamlVisitor)
    }
}

struct YamlVisitor;

impl<'de> Visitor<'de> for YamlVisitor {
    type Value = Yaml;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a YAML value")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Yaml, E> {
        Ok(Yaml::Bool(value))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Yaml, E> {
        Ok(Yaml::Number(match u64::try_from(value) {
            Ok(natural) => Number::Natural(natural),
            Err(_) => Number::Negative(value),
        }))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Yaml, E> {
        Ok(Yaml::Number(Number::Natural(value)))
    }

    fn visit_i128<E: de::Error>(self, value: i128) -> Result<Yaml, E> {
        if let Ok(value) = i64::try_from(value) {
            return self.visit_i64(value);
        }
        Ok(Yaml::Number(match u64::try_from(value) {
            Ok(natural) => Number::Natural(natural),
            Err(_) => Number::Float(value as f64),
        }))
    }

    fn visit_u128<E: de::Error>(self, value: u128) -> Result<Yaml, E> {
        Ok(Yaml::Number(match u64::try_from(value) {
            Ok(natural) => Number::Natural(natural),
            Err(_) => Number::Float(value as f64),
        }))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Yaml, E> {
        Ok(Yaml::Number(Number::Float(value)))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Yaml, E> {
        Ok(Yaml::String(value.to_owned()))
    }

    fn visit_string<E: de::Error>(self, value: String) -> Result<Yaml, E> {
        Ok(Yaml::String(value))
    }

    fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Yaml, E> {
        Ok(Yaml::String(String::from_utf8_lossy(value).into_owned()))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Yaml, E> {
        Ok(Yaml::Null)
    }

    fn visit_none<E: de::Error>(self) -> Result<Yaml, E> {
        Ok(Yaml::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Yaml, D::Error> {
        Yaml::deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Yaml, A::Error> {
        let mut items = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(1024));
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Yaml::Sequence(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Yaml, A::Error> {
        let mut entries = Vec::with_capacity(map.size_hint().unwrap_or(0).min(1024));
        while let Some(entry) = map.next_entry::<Yaml, Yaml>()? {
            entries.push(entry);
        }
        Ok(Yaml::Mapping(Mapping(entries)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(text: &str) -> Yaml {
        match parse(&format!("v: {text}\n")).unwrap() {
            Yaml::Mapping(map) => map.get("v").cloned().unwrap(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn scalars_follow_the_yaml_core_schema() {
        for text in [
            "yes",
            "no",
            "on",
            "off",
            "010",
            "0X1F",
            "1_000",
            "12:30",
            "2026-12-17",
        ] {
            assert_eq!(value(text), Yaml::String(text.into()), "{text}");
        }
        assert_eq!(value("true"), Yaml::Bool(true));
        assert_eq!(value("~"), Yaml::Null);
        assert_eq!(value("0x1F"), Yaml::Number(Number::Natural(31)));
        assert_eq!(value("-3"), Yaml::Number(Number::Negative(-3)));
        assert_eq!(value("1.5"), Yaml::Number(Number::Float(1.5)));
        assert_eq!(value(".inf").to_string_for_test(), ".inf");
        assert_eq!(parse("").unwrap(), Yaml::Null);
    }

    #[test]
    fn duplicate_keys_and_alias_bombs_are_refused() {
        assert!(parse("a: 1\na: 2\n").is_err());
        let mut bomb = String::from("a: &a [x, x, x, x, x, x, x, x, x, x]\n");
        let names: Vec<char> = "abcdefghij".chars().collect();
        for pair in names.windows(2) {
            let (prev, next) = (pair[0], pair[1]);
            let refs = vec![format!("*{prev}"); 10].join(", ");
            bomb.push_str(&format!("{next}: &{next} [{refs}]\n"));
        }
        assert!(parse(&bomb).is_err());
    }

    #[test]
    fn merge_keys_bring_the_entries_of_an_anchor() {
        let Yaml::Mapping(root) = parse("base: &b\n  x: 1\nother:\n  <<: *b\n  y: 2\n").unwrap()
        else {
            panic!("not a mapping");
        };
        let Some(Yaml::Mapping(other)) = root.get("other") else {
            panic!("no other");
        };
        assert_eq!(other.get("x"), Some(&Yaml::Number(Number::Natural(1))));
        assert_eq!(other.get("y"), Some(&Yaml::Number(Number::Natural(2))));
    }

    impl Yaml {
        fn to_string_for_test(&self) -> String {
            match self {
                Yaml::Number(n) => n.to_string(),
                other => format!("{other:?}"),
            }
        }
    }
}
