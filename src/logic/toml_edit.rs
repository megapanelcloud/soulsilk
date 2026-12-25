//! Changes switches in the text of `config.toml` and leaves comments and order as they are.

use toml::{Table, Value};

/// The text with the switches of one section set; `None` when the file is written in a way this
/// cannot change safely.
pub fn set_flags(text: &str, section: &str, flags: &[(&str, bool)]) -> Option<String> {
    let header = format!("[{section}]");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let start = lines.iter().position(|line| line.trim() == header);
    let start = start.unwrap_or_else(|| {
        lines.push(header.clone());
        lines.len() - 1
    });
    for &(key, value) in flags {
        let line = format!("{key} = {value}");
        let found = lines[start + 1..]
            .iter()
            .take_while(|l| !l.trim_start().starts_with('['))
            .position(|l| assigns(l, key));
        match found {
            Some(at) => lines[start + 1 + at] = line,
            None => lines.insert(start + 1, line),
        }
    }
    let mut changed = lines.join("\n");
    changed.push('\n');
    holds(&changed, section, flags).then_some(changed)
}

/// Whether a line sets this key.
fn assigns(line: &str, key: &str) -> bool {
    line.trim_start()
        .strip_prefix(key)
        .is_some_and(|rest| rest.trim_start().starts_with('='))
}

/// Whether the text is TOML that has these values.
fn holds(text: &str, section: &str, flags: &[(&str, bool)]) -> bool {
    let Ok(table) = text.parse::<Table>() else {
        return false;
    };
    flags.iter().all(|&(key, value)| {
        table.get(section).and_then(|s| s.get(key)) == Some(&Value::Boolean(value))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAGS: [(&str, bool); 2] = [("one", true), ("two", true)];

    #[test]
    fn comments_and_other_sections_stay() {
        let text = "# top\n[a]\none = false\n\n[b]\n# careful\none = false\ntwo=false\n";
        assert_eq!(
            set_flags(text, "b", &FLAGS).unwrap(),
            "# top\n[a]\none = false\n\n[b]\n# careful\none = true\ntwo = true\n"
        );
    }

    #[test]
    fn missing_keys_and_sections_are_added() {
        let changed = set_flags("[b]\ntwo = false\n", "b", &FLAGS).unwrap();
        assert_eq!(changed, "[b]\none = true\ntwo = true\n");
        let added = set_flags("x = 1\n", "b", &FLAGS).unwrap();
        assert_eq!(added, "x = 1\n[b]\ntwo = true\none = true\n");
    }

    #[test]
    fn other_ways_of_writing_are_left_alone() {
        assert_eq!(set_flags("b = { one = false }\n", "b", &FLAGS), None);
        assert_eq!(set_flags("[b\n", "b", &FLAGS), None);
    }
}
