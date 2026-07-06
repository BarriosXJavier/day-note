use std::{fs, path::Path};

pub struct Task {
    pub line_number: usize,
    pub indent: usize,
    pub complete: bool,
    pub text: String,
}

pub fn parse(path: &Path) -> anyhow::Result<Vec<Task>> {
    let content = fs::read_to_string(path)?;
    Ok(content
        .lines()
        .enumerate()
        .filter_map(|(i, line)| parse_line(i, line))
        .collect())
}

pub fn toggle(path: &Path, task: &Task) -> anyhow::Result<()> {
    let content = fs::read_to_string(path)?;
    let trailing_newline = content.ends_with("\n");

    let new_content = content
        .lines()
        .enumerate()
        .map(|(i, line)| {
            if i == task.line_number {
                if task.complete {
                    line.replacen("- [x]", "- [ ]", 1)
                        .replacen("- [X]", "- [ ]", 1)
                } else {
                    line.replacen("- [ ]", "- [x]", 1)
                }
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let final_content = if trailing_newline {
        format!("{}\n", new_content)
    } else {
        new_content
    };

    fs::write(path, final_content)?;
    Ok(())
}

fn parse_line(line_number: usize, line: &str) -> Option<Task> {
    let indent = line.len() - line.trim_start().len();
    let trimmed = line.trim_start();

    let (complete, text) = if trimmed.starts_with("- [ ]") {
        (false, &trimmed[6..])
    } else if trimmed.starts_with("- [x]") || trimmed.starts_with("- [X]") {
        (true, &trimmed[6..])
    } else {
        return None;
    };

    Some(Task {
        line_number,
        indent,
        complete,
        text: text.to_string(),
    })
}
