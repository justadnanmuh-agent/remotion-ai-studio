//! Dynamic skill auto-discovery from `skills/` directory.
//! Created by justadnan.

use crate::json::escape;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub entry_path: PathBuf,
}

impl SkillInfo {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":"{}","name":"{}","description":"{}","entry_path":"{}"}}"#,
            escape(&self.id),
            escape(&self.name),
            escape(&self.description),
            escape(&self.entry_path.display().to_string())
        )
    }
}

/// Discover skills inside immediate subdirectories of `skills_dir`.
pub fn list_skills(skills_dir: &Path) -> Vec<SkillInfo> {
    let Ok(entries) = fs::read_dir(skills_dir) else {
        return vec![];
    };

    let mut skills = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let Some(id) = dir.file_name().and_then(|s| s.to_str()).map(str::to_string) else {
            continue;
        };
        if id.starts_with('.') {
            continue;
        }
        if let Some(entry_path) = find_entry_doc(&dir) {
            let (name, description) = parse_skill_metadata(&entry_path, &id);
            skills.push(SkillInfo {
                id,
                name,
                description,
                entry_path,
            });
        }
    }

    skills.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    skills
}

/// Find a specific skill by directory `id` (rejecting path traversal).
pub fn find_skill(skills_dir: &Path, id: &str) -> Option<SkillInfo> {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return None;
    }
    list_skills(skills_dir).into_iter().find(|s| s.id == id)
}

fn find_entry_doc(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("SKILL.md");
    if direct.is_file() {
        return Some(direct);
    }

    if let Some(nested) = find_skill_md_shallow(dir, 0, 3) {
        return Some(nested);
    }

    let readme = dir.join("README.md");
    if readme.is_file() {
        return Some(readme);
    }
    None
}

fn find_skill_md_shallow(dir: &Path, depth: usize, max_depth: usize) -> Option<PathBuf> {
    if depth >= max_depth {
        return None;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && p.file_name().and_then(|s| s.to_str()) == Some("SKILL.md") {
            return Some(p);
        }
        if p.is_dir() {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if name != ".git" && name != "node_modules" {
                subdirs.push(p);
            }
        }
    }
    subdirs.sort();
    for sub in subdirs {
        if let Some(found) = find_skill_md_shallow(&sub, depth + 1, max_depth) {
            return Some(found);
        }
    }
    None
}

fn parse_skill_metadata(path: &Path, fallback_id: &str) -> (String, String) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (fallback_id.to_string(), "Custom skill".to_string());
    };

    let mut name: Option<String> = None;
    let mut desc: Option<String> = None;

    let normalized = raw.replace("\r\n", "\n");
    if let Some(after_open) = normalized.strip_prefix("---\n") {
        if let Some(end_idx) = after_open.find("\n---") {
            let fm = &after_open[..end_idx];
            for line in fm.lines() {
                if let Some(v) = line.strip_prefix("name:") {
                    let clean = v.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        name = Some(clean.to_string());
                    }
                } else if let Some(v) = line.strip_prefix("description:") {
                    let clean = v.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        desc = Some(truncate(clean, 140));
                    }
                }
            }
        }
    }

    if desc.is_none() {
        for line in normalized.lines() {
            let t = line.trim();
            if t.is_empty() || t == "---" || t.starts_with('#') || t.starts_with("```") {
                continue;
            }
            if t.starts_with("name:") || t.starts_with("description:") {
                continue;
            }
            desc = Some(truncate(t, 140));
            break;
        }
    }

    (
        name.unwrap_or_else(|| fallback_id.to_string()),
        desc.unwrap_or_else(|| "Custom video skill".to_string()),
    )
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max).collect();
        format!("{cut}...")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_frontmatter_nested_and_readme_skills() {
        let tmp = std::env::temp_dir().join(format!("remot2_skills_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);

        // 1. Direct SKILL.md with YAML frontmatter
        fs::create_dir_all(tmp.join("onetake")).unwrap();
        fs::write(
            tmp.join("onetake").join("SKILL.md"),
            "---\nname: OneTake\ndescription: \"Continuous product film\"\n---\n# OneTake\n",
        )
        .unwrap();

        // 2. Nested SKILL.md
        fs::create_dir_all(tmp.join("nested-pack").join("skills").join("sub")).unwrap();
        fs::write(
            tmp.join("nested-pack").join("skills").join("sub").join("SKILL.md"),
            "---\nname: NestedSkill\n---\nSome description here.\n",
        )
        .unwrap();

        // 3. README.md fallback
        fs::create_dir_all(tmp.join("readme-only")).unwrap();
        fs::write(
            tmp.join("readme-only").join("README.md"),
            "# Title\nFallback readme description.\n",
        )
        .unwrap();

        let list = list_skills(&tmp);
        assert_eq!(list.len(), 3);
        assert!(list.iter().any(|s| s.id == "onetake" && s.name == "OneTake" && s.description == "Continuous product film"));
        assert!(list.iter().any(|s| s.id == "nested-pack" && s.name == "NestedSkill"));
        assert!(list.iter().any(|s| s.id == "readme-only" && s.description == "Fallback readme description."));

        assert!(find_skill(&tmp, "../etc").is_none());
        assert!(find_skill(&tmp, "onetake").is_some());

        let _ = fs::remove_dir_all(&tmp);
    }
}
