use {
    crate::*,
    std::{
        ffi::OsString,
        io::Write,
        process::{
            Command,
            Stdio,
        },
    },
};

/// What can be proposed for a word of a command line
#[derive(Debug, PartialEq)]
enum Candidates {
    /// nothing: the shell completes with files
    Files,
    /// the names of the known repositories
    Repos,
    /// the names of the commands
    Commands,
    /// the short names of the git references matching the patterns
    Refs(Vec<&'static str>),
}

/// Write, one per line, the candidates for the last of the words
/// of a command line starting with `gg`, the jump function or an alias.
///
/// Nothing is written when the shell must complete with files.
pub fn complete<W: Write>(
    w: &mut W,
    words: &[OsString],
    config: &Config,
) -> GagaResult<()> {
    let words: Vec<String> = words
        .iter()
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    match candidates(&words, config) {
        Candidates::Files => {}
        Candidates::Repos => write_repo_names(w)?,
        Candidates::Commands => {
            writeln!(w, "status")?;
            for name in config.commands.keys() {
                writeln!(w, "{name}")?;
            }
        }
        Candidates::Refs(patterns) => {
            let output = Command::new("git")
                .args(["for-each-ref", "--format=%(refname:short)"])
                .args(patterns)
                .stderr(Stdio::null())
                .output()
                .map_err(|source| GagaError::Spawn {
                    exe: "git".to_string(),
                    source,
                })?;
            w.write_all(&output.stdout)?;
        }
    }
    Ok(())
}

fn candidates(
    words: &[String],
    config: &Config,
) -> Candidates {
    let Some((first, args)) = words.split_first() else {
        return Candidates::Files;
    };
    let jump_function = config.jump_function.as_ref().map(ShellName::as_str);
    let command_name = if jump_function == Some(first) {
        return match args.len() {
            1 => Candidates::Repos,
            _ => Candidates::Files,
        };
    } else if first == "gg" {
        match args {
            [] => return Candidates::Files,
            [_] => return Candidates::Commands,
            [name, ..] => Some(name.as_str()),
        }
    } else {
        let target = config.aliases.get(first.as_str());
        target.and_then(|target| target.words().next())
    };
    let Some(command) = command_name.and_then(|name| config.commands.get(name)) else {
        return Candidates::Files;
    };
    let mut patterns = Vec::new();
    for completion in &command.completion {
        match completion {
            Completion::Branches => patterns.extend(["refs/heads", "refs/remotes"]),
            Completion::Tags => patterns.push("refs/tags"),
        }
    }
    if patterns.is_empty() {
        Candidates::Files
    } else {
        Candidates::Refs(patterns)
    }
}

#[test]
fn test_candidates() {
    let config = Config::parse(DEFAULT_CONFIG, "default".into()).unwrap();
    let check = |words: &[&str], expected| {
        let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        assert_eq!(candidates(&words, &config), expected, "{words:?}");
    };
    let branches_and_tags = || Candidates::Refs(vec!["refs/heads", "refs/remotes", "refs/tags"]);
    check(&["gm", ""], branches_and_tags());
    check(&["gm", "--no-ff", "ma"], branches_and_tags());
    check(&["gg", "merge", ""], branches_and_tags());
    check(&["gg", "untag", "v"], Candidates::Refs(vec!["refs/tags"]));
    check(&["gg", ""], Candidates::Commands);
    check(&["gg", "me"], Candidates::Commands);
    check(&["c", "ga"], Candidates::Repos);
    check(&["c", "gaga", ""], Candidates::Files);
    check(&["ga", ""], Candidates::Files);
    check(&["gg", "add", ""], Candidates::Files);
    check(&["gg", "unknown", ""], Candidates::Files);
    check(&["unknown", ""], Candidates::Files);
    check(&[], Candidates::Files);
}
