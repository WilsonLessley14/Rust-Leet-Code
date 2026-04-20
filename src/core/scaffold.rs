use std::path::PathBuf;

use crate::core::types::{FileEntry, FileLayout, Problem};

/// Render the full set of files for a freshly-fetched problem.
///
/// Pure: date and markdown-rendered README are supplied by the caller.
pub fn render_problem_files(problem: &Problem, date: &str, readme_md: &str) -> FileLayout {
    let dir_name = format!("{date}-{}", problem.title_slug);

    let cargo_toml = render_cargo_toml(&problem.title_slug);
    let lib_rs = render_lib_rs(problem.rust_snippet.as_deref());
    let cases_rs = render_cases_rs(&problem.example_testcases);
    let readme = render_readme(problem, date, readme_md);
    let metadata = render_metadata_json(problem, date);
    let flake_nix = render_flake_nix(&problem.title_slug);
    let envrc = render_envrc();

    let files = vec![
        FileEntry {
            path: PathBuf::from("Cargo.toml"),
            content: cargo_toml,
        },
        FileEntry {
            path: PathBuf::from("src/lib.rs"),
            content: lib_rs,
        },
        FileEntry {
            path: PathBuf::from("tests/cases.rs"),
            content: cases_rs,
        },
        FileEntry {
            path: PathBuf::from("README.md"),
            content: readme,
        },
        FileEntry {
            path: PathBuf::from(".rlc.json"),
            content: metadata,
        },
        FileEntry {
            path: PathBuf::from("flake.nix"),
            content: flake_nix,
        },
        FileEntry {
            path: PathBuf::from(".envrc"),
            content: envrc,
        },
    ];

    FileLayout { dir_name, files }
}

fn render_cargo_toml(slug: &str) -> String {
    format!(
        "[package]\nname = \"{slug}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"\n"
    )
}

fn render_lib_rs(rust_snippet: Option<&str>) -> String {
    let body = match rust_snippet {
        Some(s) => inject_todo_into_empty_bodies(s),
        None => String::from("// LeetCode did not provide a Rust starter for this problem.\n// Write your function signature below.\nimpl Solution {}\n"),
    };
    format!("pub struct Solution;\n\n{body}")
}

fn render_cases_rs(example_testcases: &str) -> String {
    let mut out = String::new();
    out.push_str("// Example inputs pulled from the problem statement. Each line is one\n");
    out.push_str("// parameter; groups of N lines form one test case where N is the number\n");
    out.push_str("// of parameters the function takes.\n//\n");
    for line in example_testcases.lines() {
        out.push_str("// ");
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("\n");
    out.push_str("// Write your own tests here. Example skeleton:\n");
    out.push_str("//\n");
    out.push_str("// #[test]\n");
    out.push_str("// fn example_1() {\n");
    out.push_str("//     let result = two_sum::Solution::two_sum(vec![2, 7, 11, 15], 9);\n");
    out.push_str("//     assert_eq!(result, vec![0, 1]);\n");
    out.push_str("// }\n");
    out
}

fn render_readme(problem: &Problem, date: &str, readme_md: &str) -> String {
    let tags = problem
        .topic_tags
        .iter()
        .map(|t| format!("`{}`", t.name))
        .collect::<Vec<_>>()
        .join(", ");

    format!(
        "# {title}\n\n\
         **Daily:** {date}  \n\
         **Difficulty:** {difficulty:?}  \n\
         **Tags:** {tags}  \n\
         **Link:** {link}\n\n\
         ---\n\n\
         {body}\n",
        title = problem.title,
        date = date,
        difficulty = problem.difficulty,
        tags = tags,
        link = problem.link,
        body = readme_md.trim(),
    )
}

fn render_flake_nix(slug: &str) -> String {
    format!(
        r#"{{
  description = "LeetCode practice: {slug}";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = {{ self, nixpkgs }}:
    let
      systems = [ "x86_64-linux" "aarch64-darwin" ];
      forEachSystem = f:
        nixpkgs.lib.genAttrs systems (s: f nixpkgs.legacyPackages.${{s}});
    in {{
      devShells = forEachSystem (pkgs: {{
        default = pkgs.mkShell {{
          packages = with pkgs; [
            cargo
            rustc
            rust-analyzer
            rustfmt
            clippy
          ];
        }};
      }});
    }};
}}
"#
    )
}

fn render_envrc() -> String {
    "use flake\n".to_string()
}

fn render_metadata_json(problem: &Problem, date: &str) -> String {
    let value = serde_json::json!({
        "frontend_id": problem.frontend_id,
        "slug": problem.title_slug,
        "title": problem.title,
        "difficulty": problem.difficulty.as_str(),
        "tags": problem.topic_tags.iter().map(|t| t.slug.clone()).collect::<Vec<_>>(),
        "date": date,
        "link": problem.link,
    });
    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
}

/// Walk the snippet and, for any `{...}` block whose interior is only
/// whitespace, insert `todo!()` so the scaffold compiles. Bodies with
/// existing content are left untouched.
fn inject_todo_into_empty_bodies(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 32);
    let mut i = 0;
    while i < chars.len() {
        out.push(chars[i]);
        if chars[i] == '{' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == '}' {
                out.push_str("\n        todo!()\n    ");
                i = j;
                out.push(chars[i]);
            }
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::types::{Difficulty, TopicTag};

    fn problem_with_snippet(snippet: Option<&str>) -> Problem {
        Problem {
            frontend_id: "1".into(),
            title: "Two Sum".into(),
            title_slug: "two-sum".into(),
            difficulty: Difficulty::Easy,
            content_html: String::new(),
            topic_tags: vec![TopicTag {
                name: "Array".into(),
                slug: "array".into(),
            }],
            example_testcases: "[2,7,11,15]\n9".into(),
            rust_snippet: snippet.map(str::to_string),
            link: "https://leetcode.com/problems/two-sum/".into(),
        }
    }

    #[test]
    fn layout_uses_dated_slug_directory() {
        let p = problem_with_snippet(None);
        let layout = render_problem_files(&p, "2026-04-17", "Body");
        assert_eq!(layout.dir_name, "2026-04-17-two-sum");
    }

    #[test]
    fn layout_contains_expected_files() {
        let p = problem_with_snippet(None);
        let layout = render_problem_files(&p, "2026-04-17", "Body");
        let paths: Vec<_> = layout
            .files
            .iter()
            .map(|f| f.path.to_string_lossy().to_string())
            .collect();
        assert!(paths.contains(&"Cargo.toml".to_string()));
        assert!(paths.contains(&"src/lib.rs".to_string()));
        assert!(paths.contains(&"tests/cases.rs".to_string()));
        assert!(paths.contains(&"README.md".to_string()));
        assert!(paths.contains(&".rlc.json".to_string()));
    }

    #[test]
    fn cargo_toml_contains_slug_as_package_name() {
        let toml = render_cargo_toml("merge-k-lists");
        assert!(toml.contains("name = \"merge-k-lists\""));
        assert!(toml.contains("edition = \"2021\""));
    }

    #[test]
    fn lib_rs_without_snippet_is_still_valid_stub() {
        let src = render_lib_rs(None);
        assert!(src.starts_with("pub struct Solution;"));
        assert!(src.contains("impl Solution"));
    }

    #[test]
    fn lib_rs_injects_todo_into_empty_method_body() {
        let snippet = "impl Solution {\n    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {\n        \n    }\n}\n";
        let src = render_lib_rs(Some(snippet));
        assert!(src.contains("todo!()"));
    }

    #[test]
    fn lib_rs_leaves_populated_body_alone() {
        let snippet = "impl Solution {\n    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {\n        vec![0, 1]\n    }\n}\n";
        let src = render_lib_rs(Some(snippet));
        assert!(!src.contains("todo!()"));
        assert!(src.contains("vec![0, 1]"));
    }

    #[test]
    fn empty_body_injection_handles_tight_braces() {
        let snippet = "fn f() {}";
        let out = inject_todo_into_empty_bodies(snippet);
        assert!(out.contains("todo!()"));
    }

    #[test]
    fn readme_includes_all_metadata() {
        let p = problem_with_snippet(None);
        let readme = render_readme(&p, "2026-04-17", "The body of the problem.");
        assert!(readme.contains("# Two Sum"));
        assert!(readme.contains("2026-04-17"));
        assert!(readme.contains("Easy"));
        assert!(readme.contains("`Array`"));
        assert!(readme.contains("https://leetcode.com/problems/two-sum/"));
        assert!(readme.contains("The body of the problem."));
    }

    #[test]
    fn metadata_json_is_well_formed() {
        let p = problem_with_snippet(None);
        let json = render_metadata_json(&p, "2026-04-17");
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["slug"], "two-sum");
        assert_eq!(parsed["difficulty"], "easy");
        assert_eq!(parsed["date"], "2026-04-17");
    }

    #[test]
    fn cases_rs_comments_out_example_testcases() {
        let p = problem_with_snippet(None);
        let layout = render_problem_files(&p, "2026-04-17", "body");
        let cases = layout
            .files
            .iter()
            .find(|f| f.path.to_string_lossy() == "tests/cases.rs")
            .unwrap();
        assert!(cases.content.contains("// [2,7,11,15]"));
        assert!(cases.content.contains("// 9"));
    }

    #[test]
    fn layout_includes_per_problem_flake_and_envrc() {
        let p = problem_with_snippet(None);
        let layout = render_problem_files(&p, "2026-04-17", "body");
        let paths: Vec<_> = layout
            .files
            .iter()
            .map(|f| f.path.to_string_lossy().to_string())
            .collect();
        assert!(paths.contains(&"flake.nix".to_string()));
        assert!(paths.contains(&".envrc".to_string()));
    }

    #[test]
    fn flake_nix_provides_rust_devshell() {
        let flake = render_flake_nix("two-sum");
        assert!(flake.contains("description = \"LeetCode practice: two-sum\""));
        assert!(flake.contains("devShells"));
        assert!(flake.contains("mkShell"));
        assert!(flake.contains("cargo"));
        assert!(flake.contains("rustc"));
        assert!(flake.contains("rust-analyzer"));
        assert!(flake.contains("rustfmt"));
        assert!(flake.contains("clippy"));
    }

    #[test]
    fn flake_nix_targets_both_systems() {
        let flake = render_flake_nix("anything");
        assert!(flake.contains("\"x86_64-linux\""));
        assert!(flake.contains("\"aarch64-darwin\""));
    }

    #[test]
    fn flake_nix_escapes_nix_interpolation_correctly() {
        // The generated Nix code uses `${s}` as a Nix-level interpolation.
        // Rust's `format!` must emit that verbatim (not swallow the braces).
        let flake = render_flake_nix("x");
        assert!(flake.contains("${s}"));
        assert!(!flake.contains("${{s}}"));
    }

    #[test]
    fn envrc_uses_flake() {
        assert_eq!(render_envrc(), "use flake\n");
    }
}
