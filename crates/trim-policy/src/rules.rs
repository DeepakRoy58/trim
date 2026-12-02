//! small rules language. lexer, parser, unit-safe sizes.
//!
//! syntax:
//! ```text
//! when focus = "idea" {
//!   limit "browser" to 2GiB
//!   freeze "slack" after 2m idle
//! }
//! ```
//! the parser produces actions the daemon can apply. no io here.

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Limit {
        app: String,
        bytes: u64,
    },
    Freeze {
        app: String,
        after: Option<Duration>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duration {
    pub seconds: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub focus: String,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Word(String),
    Str(String),
    Num(u64, Option<String>),
    Eq,
    LBrace,
    RBrace,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub msg: String,
    pub pos: usize,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at byte {}", self.msg, self.pos)
    }
}

impl std::error::Error for ParseError {}

fn err<T>(msg: &str, pos: usize) -> Result<T, ParseError> {
    Err(ParseError {
        msg: msg.to_string(),
        pos,
    })
}

fn lex(src: &str) -> Result<Vec<(usize, Tok)>, ParseError> {
    let b = src.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i] as char;
        if c.is_whitespace() {
            i += 1;
        } else if c == '#' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == '{' {
            out.push((i, Tok::LBrace));
            i += 1;
        } else if c == '}' {
            out.push((i, Tok::RBrace));
            i += 1;
        } else if c == '=' {
            out.push((i, Tok::Eq));
            i += 1;
        } else if c == '"' {
            let start = i;
            i += 1;
            let s = i;
            while i < b.len() && b[i] != b'"' {
                i += 1;
            }
            if i >= b.len() {
                return err("unterminated string", start);
            }
            out.push((start, Tok::Str(src[s..i].to_string())));
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            let num: u64 = src[start..i].parse().map_err(|_| ParseError {
                msg: "number too large".into(),
                pos: start,
            })?;
            let unit_start = i;
            while i < b.len() && (b[i] as char).is_ascii_alphabetic() {
                i += 1;
            }
            let unit = if i > unit_start {
                Some(src[unit_start..i].to_string())
            } else {
                None
            };
            out.push((start, Tok::Num(num, unit)));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push((start, Tok::Word(src[start..i].to_string())));
        } else {
            return err(&format!("unexpected character {c:?}"), i);
        }
    }
    Ok(out)
}

fn parse_size(num: u64, unit: Option<&str>, pos: usize) -> Result<u64, ParseError> {
    let mult: u64 = match unit {
        Some("GiB") => 1024 * 1024 * 1024,
        Some("MiB") => 1024 * 1024,
        Some("KiB") => 1024,
        Some(other) => {
            return err(
                &format!("unknown size unit {other:?}, use KiB, MiB or GiB"),
                pos,
            )
        }
        None => return err("size needs a unit, use KiB, MiB or GiB", pos),
    };
    num.checked_mul(mult).ok_or(ParseError {
        msg: "size overflows u64".into(),
        pos,
    })
}

fn parse_duration(num: u64, unit: Option<&str>, pos: usize) -> Result<Duration, ParseError> {
    let secs = match unit {
        Some("s") => num,
        Some("m") => num.checked_mul(60).ok_or(ParseError {
            msg: "duration overflows".into(),
            pos,
        })?,
        Some("h") => num.checked_mul(3600).ok_or(ParseError {
            msg: "duration overflows".into(),
            pos,
        })?,
        Some(other) => {
            return err(
                &format!("unknown duration unit {other:?}, use s, m or h"),
                pos,
            )
        }
        None => return err("duration needs a unit, use s, m or h", pos),
    };
    Ok(Duration { seconds: secs })
}

struct Parser {
    toks: Vec<(usize, Tok)>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> Option<&(usize, Tok)> {
        self.toks.get(self.i)
    }

    fn next(&mut self) -> Option<(usize, Tok)> {
        let t = self.toks.get(self.i).cloned();
        if t.is_some() {
            self.i += 1;
        }
        t
    }

    fn expect_word(&mut self, want: &str) -> Result<usize, ParseError> {
        match self.next() {
            Some((pos, Tok::Word(w))) if w == want => Ok(pos),
            Some((pos, Tok::Word(w))) => err(&format!("expected {want:?}, found {w:?}"), pos),
            Some((pos, _)) => err(&format!("expected {want:?}"), pos),
            None => err(&format!("expected {want:?}, found end of input"), 0),
        }
    }

    fn expect_str(&mut self) -> Result<(String, usize), ParseError> {
        match self.next() {
            Some((pos, Tok::Str(s))) => Ok((s, pos)),
            Some((pos, _)) => err("expected a quoted app name", pos),
            None => err("expected a quoted app name, found end of input", 0),
        }
    }

    fn expect_token(&mut self, want: Tok) -> Result<usize, ParseError> {
        match self.next() {
            Some((pos, t)) if t == want => Ok(pos),
            Some((pos, _)) => err(&format!("expected {want:?}"), pos),
            None => err(&format!("expected {want:?}, found end of input"), 0),
        }
    }

    fn expect_num(&mut self) -> Result<(u64, Option<String>, usize), ParseError> {
        match self.next() {
            Some((pos, Tok::Num(n, u))) => Ok((n, u, pos)),
            Some((pos, _)) => err("expected a number", pos),
            None => err("expected a number, found end of input", 0),
        }
    }
}

/// parse one rule from source text. rejects trailing input.
pub fn parse(src: &str) -> Result<Rule, ParseError> {
    let mut p = Parser {
        toks: lex(src)?,
        i: 0,
    };
    if p.toks.is_empty() {
        return err("empty rule", 0);
    }
    let rule = parse_rule(&mut p)?;
    if let Some((pos, t)) = p.peek() {
        return err(
            &format!("unexpected trailing input after rule: {t:?}"),
            *pos,
        );
    }
    Ok(rule)
}

/// parse every rule in a file body. blank input yields no rules.
pub fn parse_many(src: &str) -> Result<Vec<Rule>, ParseError> {
    let mut p = Parser {
        toks: lex(src)?,
        i: 0,
    };
    let mut rules = Vec::new();
    while p.peek().is_some() {
        rules.push(parse_rule(&mut p)?);
    }
    Ok(rules)
}

/// default config path for rules: $XDG_CONFIG_HOME/trim/rules.conf.
pub fn config_path() -> Option<std::path::PathBuf> {
    let base = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| std::path::PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("trim").join("rules.conf"))
}

/// load rules from the default config path. missing file is not an error.
pub fn load() -> Result<Vec<Rule>, ParseError> {
    let Some(path) = config_path() else {
        return Ok(Vec::new());
    };
    match std::fs::read_to_string(&path) {
        Ok(src) => parse_many(&src),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => err(&format!("cannot read {}: {e}", path.display()), 0),
    }
}

fn parse_rule(p: &mut Parser) -> Result<Rule, ParseError> {
    p.expect_word("when")?;
    p.expect_word("focus")?;
    p.expect_token(Tok::Eq)?;
    let (focus, _) = p.expect_str()?;
    p.expect_token(Tok::LBrace)?;

    let mut actions = Vec::new();
    loop {
        match p.peek() {
            Some((_, Tok::RBrace)) => {
                p.next();
                break;
            }
            Some((_, Tok::Word(w))) if w == "limit" => {
                p.next();
                let (app, _) = p.expect_str()?;
                p.expect_word("to")?;
                let (n, u, pos) = p.expect_num()?;
                let bytes = parse_size(n, u.as_deref(), pos)?;
                actions.push(Action::Limit { app, bytes });
            }
            Some((_, Tok::Word(w))) if w == "freeze" => {
                p.next();
                let (app, _) = p.expect_str()?;
                let mut after = None;
                if let Some((_, Tok::Word(w))) = p.peek() {
                    if w == "after" {
                        p.next();
                        let (n, u, pos) = p.expect_num()?;
                        after = Some(parse_duration(n, u.as_deref(), pos)?);
                        p.expect_word("idle")?;
                    }
                }
                actions.push(Action::Freeze { app, after });
            }
            Some((pos, Tok::Word(w))) => {
                return err(
                    &format!("unknown statement {w:?}, expected limit or freeze"),
                    *pos,
                )
            }
            Some((pos, _)) => return err("expected a statement or closing brace", *pos),
            None => return err("missing closing brace", 0),
        }
    }

    if actions.is_empty() {
        return err("rule has no actions", 0);
    }
    Ok(Rule { focus, actions })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;
    const MIB: u64 = 1024 * 1024;

    #[test]
    fn parses_limit() {
        let r = parse(r#"when focus = "idea" { limit "browser" to 2GiB }"#).unwrap();
        assert_eq!(r.focus, "idea");
        assert_eq!(
            r.actions,
            vec![Action::Limit {
                app: "browser".into(),
                bytes: 2 * GIB
            }]
        );
    }

    #[test]
    fn parses_freeze_with_idle() {
        let r = parse(r#"when focus = "idea" { freeze "slack" after 2m idle }"#).unwrap();
        assert_eq!(
            r.actions,
            vec![Action::Freeze {
                app: "slack".into(),
                after: Some(Duration { seconds: 120 })
            }]
        );
    }

    #[test]
    fn parses_freeze_without_idle() {
        let r = parse(r#"when focus = "x" { freeze "y" }"#).unwrap();
        assert_eq!(
            r.actions,
            vec![Action::Freeze {
                app: "y".into(),
                after: None
            }]
        );
    }

    #[test]
    fn parses_multiple_actions_and_comments() {
        let src = r#"
            # keep the editor fast
            when focus = "idea" {
              limit "browser" to 1536MiB
              freeze "docker" after 5m idle
            }
        "#;
        let r = parse(src).unwrap();
        assert_eq!(r.actions.len(), 2);
        assert_eq!(
            r.actions[0],
            Action::Limit {
                app: "browser".into(),
                bytes: 1536 * MIB
            }
        );
    }

    #[test]
    fn rejects_missing_unit() {
        let e = parse(r#"when focus = "a" { limit "b" to 2 }"#).unwrap_err();
        assert!(e.msg.contains("unit"), "got: {}", e.msg);
    }

    #[test]
    fn rejects_unknown_unit() {
        let e = parse(r#"when focus = "a" { limit "b" to 2GB }"#).unwrap_err();
        assert!(e.msg.contains("unknown size unit"), "got: {}", e.msg);
    }

    #[test]
    fn rejects_unknown_statement() {
        let e = parse(r#"when focus = "a" { kill "b" }"#).unwrap_err();
        assert!(e.msg.contains("unknown statement"), "got: {}", e.msg);
    }

    #[test]
    fn rejects_missing_brace() {
        let e = parse(r#"when focus = "a" { limit "b" to 1GiB"#).unwrap_err();
        assert!(e.msg.contains("closing brace"), "got: {}", e.msg);
    }

    #[test]
    fn rejects_unterminated_string() {
        let e = parse(r#"when focus = "a { limit "b" to 1GiB }"#).unwrap_err();
        assert!(e.msg.contains("unterminated string"), "got: {}", e.msg);
    }

    #[test]
    fn rejects_empty_rule() {
        let e = parse(r#"when focus = "a" { }"#).unwrap_err();
        assert!(e.msg.contains("no actions"), "got: {}", e.msg);
    }

    #[test]
    fn parse_rejects_trailing_rule() {
        let e = parse(r#"when focus = "a" { freeze "b" } when focus = "c" { freeze "d" }"#)
            .unwrap_err();
        assert!(e.msg.contains("trailing"), "got: {}", e.msg);
    }

    #[test]
    fn parse_many_reads_every_rule() {
        let src = r#"
            when focus = "idea" { limit "browser" to 2GiB }
            when focus = "code" { freeze "docker" after 10m idle }
        "#;
        let rules = parse_many(src).unwrap();
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[1].focus, "code");
        assert_eq!(
            rules[1].actions,
            vec![Action::Freeze {
                app: "docker".into(),
                after: Some(Duration { seconds: 600 })
            }]
        );
    }

    #[test]
    fn parse_many_accepts_empty() {
        assert!(parse_many("  # just a comment\n").unwrap().is_empty());
    }
}
