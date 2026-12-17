pub fn from_description(description: &str) -> Option<String> {
    let mut parts = description.rsplitn(3, '-');
    let hash = parts.next()?;
    let count: u32 = parts.next()?.parse().ok()?;
    let tag = parts.next()?.strip_prefix('v')?;
    let numbers: Vec<&str> = tag.split('.').collect();
    if numbers.len() != 3 || numbers.iter().any(|n| n.parse::<u64>().is_err()) {
        return None;
    }
    Some(if count == 0 {
        tag.to_string()
    } else {
        format!("{tag}+{count}.{hash}")
    })
}

#[cfg(test)]
mod tests {
    use super::from_description;

    #[test]
    fn a_tag_and_the_commits_after_it_name_the_build() {
        assert_eq!(
            from_description("v0.3.4-0-g709c1e1").as_deref(),
            Some("0.3.4")
        );
        assert_eq!(
            from_description("v0.3.4-5-g709c1e1").as_deref(),
            Some("0.3.4+5.g709c1e1")
        );
        assert_eq!(from_description("v0.3-5-g709c1e1"), None);
        assert_eq!(from_description("0.3.4-5-g709c1e1"), None);
        assert_eq!(from_description("v0.3.x-5-g709c1e1"), None);
        assert_eq!(from_description("g709c1e1"), None);
    }
}
