//! Changes switches in the text of `config.toml` and leaves comments and order as they are.

use toml::{Table, Value};

/// The text with the switches of one section set; `None` when the file is written in a way this
/// cannot change safely.
pub fn set_flags(text: &str, section: &str, flags: &[(&str, bool)]) -> Option<String> {
    let header = format!("[{section}]");
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    if let Some(last) = lines.last_mut().filter(|line| !line.ends_with('\n')) {
        last.push_str(ending);
    }
    let start = lines
        .iter()
        .position(|line| line.split('#').next().is_some_and(|l| l.trim() == header));
    let start = start.unwrap_or_else(|| {
        lines.push(format!("{header}{ending}"));
        lines.len() - 1
    });
    for &(key, value) in flags {
        let found = lines[start + 1..]
            .iter()
            .take_while(|l| !l.trim_start().starts_with('['))
            .position(|l| assigns(l, key));
        match found {
            Some(at) => {
                let line = &mut lines[start + 1 + at];
                *line = with_value(line, value);
            }
            None => lines.insert(start + 1, format!("{key} = {value}{ending}")),
        }
    }
    let changed = lines.concat();
    holds(&changed, section, flags).then_some(changed)
}

/// A line that sets a switch with another value; spacing, comment and line ending stay.
fn with_value(line: &str, value: bool) -> String {
    let after = line.find('=').map_or(line.len(), |at| at + 1);
    let begin = line.len() - line[after..].trim_start_matches([' ', '\t']).len();
    let end = line[begin..]
        .find(|c: char| c.is_whitespace() || c == '#')
        .map_or(line.len(), |at| begin + at);
    format!("{}{value}{}", &line[..begin], &line[end..])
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
            "# top\n[a]\none = false\n\n[b]\n# careful\none = true\ntwo=true\n"
        );
    }

    #[test]
    fn comments_behind_values_and_windows_line_endings_stay() {
        let text = "[b] # switches\r\none = false # see ticket\r\ntwo\t=  false#x\r\n";
        assert_eq!(
            set_flags(text, "b", &FLAGS).unwrap(),
            "[b] # switches\r\none = true # see ticket\r\ntwo\t=  true#x\r\n"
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
