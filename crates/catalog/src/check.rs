//! Checks the schema cannot express: references between entities, duplicate
//! ids, URL shape, train patterns and family ids shared with vagflash-core.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use vagflash_core::{Family as CoreFamily, Prefix, pattern};

use crate::bundle::Content;
use crate::types::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Entity the problem is in, such as `package example_maps`.
    pub location: String,
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.location, self.message)
    }
}

pub fn is_valid_url(url: &str) -> bool {
    let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once(':').map_or(host, |(h, _)| h);
    !url.chars().any(|c| c.is_whitespace() || c.is_control())
        && !host.is_empty()
        && !host.contains('@')
        && (host.contains('.') || host == "localhost")
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

struct Checker<'a> {
    content: &'a Content,
    problems: Vec<Problem>,
    sources: BTreeSet<&'a str>,
    families: BTreeSet<&'a str>,
    packages: BTreeSet<&'a str>,
    procedures: BTreeSet<&'a str>,
    issues: BTreeSet<&'a str>,
}

impl<'a> Checker<'a> {
    fn report(&mut self, location: &str, message: impl Into<String>) {
        self.problems.push(Problem {
            location: location.to_owned(),
            message: message.into(),
        });
    }

    fn unique<I: IntoIterator<Item = String>>(&mut self, what: &str, ids: I) {
        let mut seen = BTreeMap::<String, usize>::new();
        for id in ids {
            *seen.entry(id).or_default() += 1;
        }
        for (id, count) in seen {
            if count > 1 {
                self.report(&format!("{what} {id}"), format!("defined {count} times"));
            }
        }
    }

    fn url(&mut self, at: &str, url: &str) {
        if !is_valid_url(url) {
            self.report(at, format!("`{url}` is not a valid http(s) URL"));
        }
    }

    fn citations(&mut self, at: &str, citations: &[Citation]) {
        if citations.is_empty() {
            self.report(at, "has no sources");
        }
        for citation in citations {
            self.url(at, &citation.url);
            if let Some(source) = &citation.source {
                self.reference(at, "source", source, self.sources.contains(source.as_str()));
            }
        }
    }

    fn reference(&mut self, at: &str, kind: &str, id: &str, exists: bool) {
        if !exists {
            self.report(at, format!("refers to unknown {kind} `{id}`"));
        }
    }

    fn family_ref(&mut self, at: &str, id: &str) {
        self.reference(at, "family", id, self.families.contains(id));
    }

    fn train_pattern(&mut self, at: &str, value: &str) {
        if !pattern::is_valid(value) {
            self.report(at, format!("`{value}` is not a valid train pattern"));
        }
    }

    fn text(&mut self, at: &str, field: &str, text: &Text) {
        for (lang, value) in [("en", &text.en), ("uk", &text.uk)] {
            if value.trim().is_empty() {
                self.report(at, format!("{field}.{lang} is empty"));
            }
        }
    }

    fn applies_to(&mut self, at: &str, applies: &AppliesTo) {
        for family in &applies.families {
            self.family_ref(at, family);
        }
        for train in &applies.trains {
            self.train_pattern(at, train);
        }
    }

    fn run(mut self) -> Vec<Problem> {
        let c = self.content;
        self.unique("source", c.sources.iter().map(|s| s.id.clone()));
        self.unique("family", c.families.iter().map(|f| f.id.clone()));
        self.unique(
            "train",
            c.trains.iter().map(|t| t.pattern.to_ascii_uppercase()),
        );
        self.unique(
            "build",
            c.builds
                .iter()
                .map(|b| format!("{}_{}", b.train.to_ascii_uppercase(), b.code())),
        );
        self.unique("package", c.packages.iter().map(|p| p.id.clone()));
        self.unique("toolbox", c.toolboxes.iter().map(|t| t.id.clone()));
        self.unique("procedure", c.procedures.iter().map(|p| p.id.clone()));
        self.unique("note", c.notes.iter().map(|n| n.id.clone()));
        self.unique("known issue", c.known_issues.iter().map(|i| i.id.clone()));

        for source in &c.sources {
            self.url(&format!("source {}", source.id), &source.url);
        }

        let core_ids: BTreeSet<&str> = CoreFamily::ALL.iter().map(|f| f.id()).collect();
        for family in &c.families {
            let at = format!("family {}", family.id);
            if !core_ids.contains(family.id.as_str()) {
                self.report(&at, "is not a family id known to vagflash-core");
            }
            self.text(&at, "name", &family.name);
            for prefix in &family.prefixes {
                match Prefix::known(prefix) {
                    None => self.report(&at, format!("`{prefix}` is not a known train prefix")),
                    Some(p) if p.family().id() != family.id => self.report(
                        &at,
                        format!("prefix `{prefix}` belongs to family {}", p.family().id()),
                    ),
                    Some(_) => {}
                }
            }
            if family.sources.is_empty() && family.todo.is_some() {
                // Allowed: the todo names the missing source for the owner.
            } else {
                self.citations(&at, &family.sources);
            }
        }

        let builds: BTreeSet<String> = c
            .builds
            .iter()
            .map(|b| format!("{}_{}", b.train.to_ascii_uppercase(), b.code()))
            .collect();
        for train in &c.trains {
            let at = format!("train {}", train.pattern);
            self.train_pattern(&at, &train.pattern);
            self.family_ref(&at, &train.family);
            for build in &train.builds {
                let key = format!("{}_{build}", train.pattern.to_ascii_uppercase());
                if !builds.contains(&key) {
                    self.report(
                        &at,
                        format!("lists build {build}, which has no build entry"),
                    );
                }
            }
            self.citations(&at, &train.sources);
        }
        for build in &c.builds {
            let at = format!("build {}_{}", build.train, build.code());
            self.train_pattern(&at, &build.train);
            self.citations(&at, &build.sources);
        }

        for package in &c.packages {
            let at = format!("package {}", package.id);
            self.text(&at, "name", &package.name);
            for source in &package.sources {
                self.reference(
                    &at,
                    "source",
                    &source.source,
                    self.sources.contains(source.source.as_str()),
                );
                self.url(&at, &source.url);
            }
            self.citations(&at, &package.citations);
            for train in &package.compatible.trains {
                self.train_pattern(&at, train);
            }
            for requirement in &package.requires {
                if let Requirement::Package(id) = requirement {
                    self.reference(&at, "package", id, self.packages.contains(id.as_str()));
                }
            }
            if let Some(procedure) = &package.procedure {
                self.reference(
                    &at,
                    "procedure",
                    procedure,
                    self.procedures.contains(procedure.as_str()),
                );
            }
            for warning in &package.warnings {
                self.reference(
                    &at,
                    "known issue",
                    warning,
                    self.issues.contains(warning.as_str()),
                );
            }
        }

        for toolbox in &c.toolboxes {
            let at = format!("toolbox {}", toolbox.id);
            self.url(&at, &toolbox.repo);
            for family in &toolbox.families {
                self.family_ref(&at, family);
            }
            for pinned in &toolbox.pinned {
                for train in &pinned.trains {
                    self.train_pattern(&at, train);
                }
            }
            if let Some(note) = toolbox
                .install_medium
                .as_ref()
                .and_then(|m| m.note.as_ref())
            {
                self.text(&at, "install_medium.note", note);
            }
            for doc in &toolbox.docs {
                self.url(&at, doc);
            }
            self.citations(&at, &toolbox.sources);
        }

        for procedure in &c.procedures {
            let at = format!("procedure {}", procedure.id);
            self.text(&at, "title", &procedure.title);
            self.applies_to(&at, &procedure.applies_to);
            self.citations(&at, &procedure.sources);
            let mut step_ids = BTreeSet::new();
            for step in &procedure.steps {
                let at = format!("procedure {} step {}", procedure.id, step.id);
                if !step_ids.insert(step.id.as_str()) {
                    self.report(&at, "step id is used twice");
                }
                self.text(&at, "text", &step.text);
                if let Some(detail) = &step.detail {
                    self.text(&at, "detail", detail);
                }
                if step.sources.is_empty() {
                    self.report(&at, "has no sources");
                }
                for url in &step.sources {
                    self.url(&at, url);
                }
                if let Some(when) = &step.when {
                    for family in &when.families {
                        self.family_ref(&at, family);
                    }
                    for package in &when.packages {
                        self.reference(
                            &at,
                            "package",
                            package,
                            self.packages.contains(package.as_str()),
                        );
                    }
                    for train in &when.trains {
                        self.train_pattern(&at, train);
                    }
                }
            }
        }

        for note in &c.notes {
            let at = format!("note {}", note.id);
            self.applies_to(&at, &note.applies_to);
            for point in &note.points {
                self.text(&at, "point", &point.text);
                self.url(&at, &point.source);
            }
        }

        for issue in &c.known_issues {
            let at = format!("known issue {}", issue.id);
            self.applies_to(&at, &issue.applies_to);
            self.text(&at, "symptom", &issue.symptom);
            self.text(&at, "cause", &issue.cause);
            self.text(&at, "fix", &issue.fix);
            self.citations(&at, &issue.sources);
        }

        self.problems
    }
}

pub fn check(content: &Content) -> Vec<Problem> {
    Checker {
        content,
        problems: Vec::new(),
        sources: content.sources.iter().map(|s| s.id.as_str()).collect(),
        families: content.families.iter().map(|f| f.id.as_str()).collect(),
        packages: content.packages.iter().map(|p| p.id.as_str()).collect(),
        procedures: content.procedures.iter().map(|p| p.id.as_str()).collect(),
        issues: content.known_issues.iter().map(|i| i.id.as_str()).collect(),
    }
    .run()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date() -> Date {
        Date::parse("2026-11-30").unwrap()
    }

    fn cite(source: Option<&str>) -> Vec<Citation> {
        vec![Citation {
            source: source.map(str::to_owned),
            url: "https://example.org/page".into(),
        }]
    }

    fn text(en: &str, uk: &str) -> Text {
        Text {
            en: en.into(),
            uk: uk.into(),
        }
    }

    fn base() -> Content {
        Content {
            sources: vec![Source {
                id: "example".into(),
                name: "Example".into(),
                url: "https://example.org".into(),
                kind: SourceKind::Community,
                access: SourceAccess::LinkOnly,
                status: SourceStatus::Up,
                checked: date(),
                robots_allowed: true,
                notes: None,
            }],
            families: vec![Family {
                id: "mib2_high".into(),
                name: text("MIB2 High", "MIB2 High"),
                prefixes: vec!["MHI2".into(), "MHI2Q".into()],
                suppliers: vec![Supplier::HarmanAisin],
                supported: false,
                media: None,
                sources: cite(Some("example")),
                checked: date(),
                todo: None,
            }],
            trains: vec![TrainInfo {
                pattern: "MHI2_ER_XXX00".into(),
                family: "mib2_high".into(),
                region: None,
                brand: None,
                builds: vec!["P0001".into()],
                sources: cite(None),
                checked: date(),
                todo: None,
            }],
            builds: vec![Build {
                train: "MHI2_ER_XXX00".into(),
                kind: BuildKind::P,
                number: "0001".into(),
                mu_version: None,
                software_part_number: None,
                released: None,
                sources: cite(None),
                checked: date(),
                verified: false,
                todo: None,
            }],
            ..Content::default()
        }
    }

    fn messages(content: &Content) -> Vec<String> {
        check(content).iter().map(ToString::to_string).collect()
    }

    #[test]
    fn base_is_clean() {
        assert_eq!(messages(&base()), Vec::<String>::new());
    }

    #[test]
    fn duplicate_ids() {
        let mut c = base();
        c.sources.push(c.sources[0].clone());
        assert_eq!(messages(&c), ["source example: defined 2 times"]);
    }

    #[test]
    fn missing_references() {
        let mut c = base();
        c.trains[0].family = "mib9".into();
        c.families[0].sources = cite(Some("nowhere"));
        c.trains[0].builds.push("P0002".into());
        let m = messages(&c);
        assert!(
            m.contains(&"train MHI2_ER_XXX00: refers to unknown family `mib9`".to_owned()),
            "{m:?}"
        );
        assert!(m.contains(&"family mib2_high: refers to unknown source `nowhere`".to_owned()));
        assert!(m.contains(
            &"train MHI2_ER_XXX00: lists build P0002, which has no build entry".to_owned()
        ));
    }

    #[test]
    fn family_ids_and_prefixes_follow_core() {
        let mut c = base();
        c.families[0].prefixes.push("MST2".into());
        c.families[0].prefixes.push("ZZZ9".into());
        let m = messages(&c);
        assert!(
            m.iter()
                .any(|m| m.contains("prefix `MST2` belongs to family mib2_standard"))
        );
        assert!(
            m.iter()
                .any(|m| m.contains("`ZZZ9` is not a known train prefix"))
        );
        c.families[0].id = "mib9_high".into();
        assert!(
            messages(&c)
                .iter()
                .any(|m| m.contains("not a family id known to vagflash-core"))
        );
    }

    #[test]
    fn urls() {
        for good in [
            "https://example.org",
            "http://localhost:8080/x",
            "https://a.b/c?d=e#f",
        ] {
            assert!(is_valid_url(good), "{good}");
        }
        for bad in [
            "ftp://example.org",
            "https://",
            "https://exa mple.org",
            "example.org",
            "https://user@example.org",
            "https://nodot/x",
        ] {
            assert!(!is_valid_url(bad), "{bad}");
        }
        let mut c = base();
        c.sources[0].url = "example.org".into();
        assert_eq!(
            messages(&c),
            ["source example: `example.org` is not a valid http(s) URL"]
        );
    }

    #[test]
    fn empty_translation() {
        let mut c = base();
        c.families[0].name.uk = "  ".into();
        assert_eq!(messages(&c), ["family mib2_high: name.uk is empty"]);
    }

    #[test]
    fn bad_train_pattern() {
        let mut c = base();
        c.builds[0].train = "MHI2 ER".into();
        assert!(
            messages(&c)
                .iter()
                .any(|m| m.contains("is not a valid train pattern"))
        );
    }

    #[test]
    fn duplicate_step_ids_and_unknown_package() {
        let step = Step {
            id: "one".into(),
            kind: StepType::Check,
            text: text("Check.", "Перевірте."),
            detail: None,
            menu: vec![],
            duration: None,
            image: None,
            when: Some(StepCondition {
                packages: vec!["missing".into()],
                ..StepCondition::default()
            }),
            sources: vec!["https://example.org/a".into()],
        };
        let mut c = base();
        c.procedures.push(Procedure {
            id: "find-train/generic".into(),
            title: text("Title", "Назва"),
            applies_to: AppliesTo::default(),
            steps: vec![step.clone(), step],
            sources: cite(None),
            checked: date(),
            verified: false,
            todo: None,
        });
        let m = messages(&c);
        assert!(
            m.iter().any(|m| m.ends_with("step id is used twice")),
            "{m:?}"
        );
        assert!(
            m.iter()
                .any(|m| m.ends_with("refers to unknown package `missing`"))
        );
    }
}
