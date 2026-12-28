const README: &str = include_str!("../README.md");
const TABLE_START: &str = "| --- | --- |";
const GAP: usize = 3;

fn bindings() -> Vec<(String, String)> {
    README
        .lines()
        .skip_while(|line| *line != TABLE_START)
        .skip(1)
        .take_while(|line| line.starts_with('|'))
        .filter_map(|line| {
            let plain = line.replace('`', "");
            let (keys, action) = plain.trim_matches('|').split_once('|')?;
            Some((keys.trim().to_string(), action.trim().to_string()))
        })
        .collect()
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = &lines[lines.len() - 1];
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(String::new());
        }
        let last = lines.len() - 1;
        if !lines[last].is_empty() {
            lines[last].push(' ');
        }
        lines[last].push_str(word);
    }
    lines
}

fn clip(text: &str, width: usize) -> String {
    text.chars().take(width).collect()
}

fn lines(cols: usize) -> Vec<(String, String)> {
    let bindings = bindings();
    let longest = bindings.iter().map(|(keys, _)| keys.chars().count()).max().unwrap_or(0);
    let key_width = 1 + longest + GAP;
    let room = cols.saturating_sub(key_width);
    let mut lines = Vec::new();
    for (keys, action) in bindings {
        let mut label = format!(" {keys}");
        for text in wrap(&action, room) {
            lines.push((clip(&format!("{label:key_width$}"), cols), clip(&text, room)));
            label.clear();
        }
    }
    lines
}

pub fn rows(cols: usize) -> Vec<Vec<u8>> {
    lines(cols)
        .into_iter()
        .map(|(keys, action)| format!("\x1b[0m\x1b[K\x1b[1m{keys}\x1b[0m{action}").into_bytes())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_in_the_readme_is_listed() {
        let bindings = bindings();
        let has = |keys: &str, action: &str| bindings.contains(&(keys.to_string(), action.to_string()));
        assert!(has("j k h l", "scroll"));
        assert!(has(":help", "show these keys"));
        assert!(has("q :q", "quit"));
    }

    #[test]
    fn a_long_action_wraps_under_itself() {
        assert_eq!(wrap("one two three", 7), ["one two", "three"]);
        assert_eq!(wrap("one two three", 80), ["one two three"]);
    }

    #[test]
    fn no_line_is_wider_than_the_pane() {
        for cols in [1, 10, 24, 40, 80, 200] {
            for (keys, action) in lines(cols) {
                assert!(keys.chars().count() + action.chars().count() <= cols);
            }
        }
    }
}
