//! The Cargo features of a native release runner that an app needs,
//! worked out from what its bundle imports ([`linked_gates`]): `nsh
//! package` builds an app's own runner with them (#1878).

use serde::Deserialize;

use crate::web::linked_gates;

/// Native runner features configured in `nsh.json` `"features"`.
///
/// Accepts either the additive keep-list (`["plot"]`) or the object form
/// (`{ "include": ["plot"], "exclude": ["webview"] }`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FeaturesConfig {
    /// Features the app always keeps, even when nothing in the bundle shows
    /// it uses them.
    pub include: Vec<String>,
    /// Optional features the app explicitly leaves out, even when the bundle
    /// or Rust source scanner would otherwise turn them on.
    pub exclude: Vec<String>,
}

/// Every optional runner feature name that [`FeaturesConfig::exclude`] may
/// name (all features of [`choose`] except [`ALWAYS`]).
const OPTIONAL_FEATURES: &[&str] = &[
    "shader",
    "editor",
    "rich-editor",
    "plot",
    "term",
    "emoji-picker",
    "highlight",
    "math",
    "zlib",
    "crypto",
    "websocket",
    "updater",
    "webview",
    "sound",
    "media",
];

impl FeaturesConfig {
    /// Additive keep-list only (equivalent to `"features": [...]`).
    #[cfg(test)]
    pub(crate) fn keep(features: &[&str]) -> Self {
        Self {
            include: features.iter().map(|s| (*s).to_owned()).collect(),
            exclude: Vec::new(),
        }
    }

    /// Whether `nsh.json` explicitly keeps `feature`.
    pub(crate) fn is_included(&self, feature: &str) -> bool {
        self.include.iter().any(|k| k == feature)
    }

    /// Whether `nsh.json` explicitly excludes `feature`.
    pub(crate) fn is_excluded(&self, feature: &str) -> bool {
        self.exclude.iter().any(|e| e == feature)
    }

    /// Reads and validates `"features"` from a parsed `nsh.json` object.
    pub(crate) fn from_manifest(config: &serde_json::Value) -> anyhow::Result<Self> {
        let Some(value) = config.get("features") else {
            return Ok(Self::default());
        };
        let features: Self = serde_json::from_value(value.clone())
            .map_err(|e| anyhow::anyhow!("nsh.json `features`: {e}"))?;
        features.check()?;
        Ok(features)
    }

    /// Validates `exclude` entries: unknown feature names, required features
    /// (`js`, `net`, `svg`), and features listed in both `include` and
    /// `exclude` are errors.
    pub(crate) fn check(&self) -> anyhow::Result<()> {
        for feature in &self.exclude {
            if ALWAYS.iter().any(|(f, _)| *f == feature) {
                anyhow::bail!(
                    "nsh.json `features.exclude`: `{feature}` is required and cannot be excluded"
                );
            }
            if !OPTIONAL_FEATURES.contains(&feature.as_str()) {
                anyhow::bail!(
                    "nsh.json `features.exclude`: unknown feature `{feature}` (known optional features: {})",
                    OPTIONAL_FEATURES.join(", ")
                );
            }
            if self.is_included(feature) {
                anyhow::bail!(
                    "nsh.json `features`: `{feature}` cannot be in both `include` and `exclude`"
                );
            }
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for FeaturesConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = FeaturesConfig;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a list of feature names or an object with `include`/`exclude`")
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                let mut include = Vec::new();
                while let Some(item) = seq.next_element()? {
                    include.push(item);
                }
                Ok(FeaturesConfig {
                    include,
                    exclude: Vec::new(),
                })
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Self::Value, A::Error> {
                let mut include = None;
                let mut exclude = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "include" => {
                            if include.is_some() {
                                return Err(serde::de::Error::duplicate_field("include"));
                            }
                            include = Some(map.next_value()?);
                        }
                        "exclude" => {
                            if exclude.is_some() {
                                return Err(serde::de::Error::duplicate_field("exclude"));
                            }
                            exclude = Some(map.next_value()?);
                        }
                        _ => {
                            let _ = map.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(FeaturesConfig {
                    include: include.unwrap_or_default(),
                    exclude: exclude.unwrap_or_default(),
                })
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

/// A runner feature and why it is kept or left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Choice {
    pub feature: &'static str,
    pub keep: bool,
    pub why: String,
}

/// The optional runner features and the gates ([`linked_gates`]) that
/// need each. An empty list: no import tells, so the feature is kept.
const BY_GATE: &[(&str, &[&str])] = &[
    ("shader", &["nsh_feature_shader"]),
    ("editor", &["nsh_part_editor", "nsh_part_diff"]),
    ("rich-editor", &["nsh_part_rich_editor"]),
    ("plot", &["nsh_part_plot"]),
    ("term", &["nsh_part_term"]),
    ("emoji-picker", &["nsh_part_emoji_picker"]),
    // Code blocks and formulas come with text the app shows, so any view
    // that renders Markdown or code keeps them.
    (
        "highlight",
        &[
            "nsh_part_text_view",
            "nsh_part_editor",
            "nsh_part_diff",
            "nsh_part_rich_editor",
        ],
    ),
    ("math", &["nsh_part_text_view", "nsh_part_rich_editor"]),
    ("zlib", &["nsh_std_zlib"]),
    ("crypto", &["nsh_std_crypto"]),
];

/// Features kept by the native modules an app imports by specifier.
const BY_MODULE: &[(&str, &str)] = &[("websocket", "websocket"), ("updater", "nsh/updater")];

/// Features no import tells about: an image URL or `fetch` call comes
/// from data, so nothing proves them unused.
const ALWAYS: &[(&str, &str)] = &[
    ("js", "the app has a JS bundle"),
    (
        "net",
        "`fetch` and remote images depend on data, not imports",
    ),
    ("svg", "an image's format depends on data, not imports"),
];

/// `nsh`'s exports that play sound: Linux's `sound` (GStreamer) decodes
/// and plays a `Sound`; `AudioPlayer` and `Video` play through GTK there.
const SOUND_EXPORTS: &[&str] = &["Sound"];

/// `nsh`'s exports that need Windows' `media` (Media Foundation and
/// XAudio2): sounds, players and videos all play through it.
const MEDIA_EXPORTS: &[&str] = &["Sound", "AudioPlayer", "Video"];

/// What the app's own Rust code may use that no bundle import tells
/// about ([`crate::rust_app::rust_code_use`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct RustCodeUse {
    /// It may make a web view (#2377).
    pub web_view: bool,
    /// It may load a sound.
    pub sound: bool,
    /// It may load a sound, or make an audio player or a video.
    pub media: bool,
}

/// The runner features for an app whose bundle uses `uses` (`None`: not
/// analyzed, keep everything), configured with `features` (additive `include`
/// list and explicit `exclude` opt-out from `nsh.json`), and those `rust`,
/// the app's own Rust code, may need.
pub(crate) fn choose(
    uses: Option<&nsh_bundler::NativeUse>,
    features: &FeaturesConfig,
    rust: RustCodeUse,
) -> Vec<Choice> {
    let gates = linked_gates(uses);
    let named = |f: &str| features.is_included(f);
    let excluded = |f: &str| features.is_excluded(f);
    let mut out = Vec::new();
    for (feature, why) in ALWAYS {
        out.push(Choice {
            feature,
            keep: true,
            why: (*why).into(),
        });
    }
    for (feature, need) in BY_GATE {
        if excluded(feature) {
            out.push(Choice {
                feature,
                keep: false,
                why: "excluded by nsh.json".into(),
            });
            continue;
        }
        let hit = need.iter().find(|g| gates.iter().any(|x| x == *g));
        out.push(match (hit, named(feature), uses.is_none()) {
            (_, _, true) => Choice {
                feature,
                keep: true,
                why: "the bundle was not analyzed".into(),
            },
            (Some(g), _, _) => Choice {
                feature,
                keep: true,
                why: format!("the app links `{g}`"),
            },
            (None, true, _) => Choice {
                feature,
                keep: true,
                why: "the app keeps it".into(),
            },
            (None, false, _) => Choice {
                feature,
                keep: false,
                why: "nothing reachable uses it".into(),
            },
        });
    }
    for (feature, module) in BY_MODULE {
        if excluded(feature) {
            out.push(Choice {
                feature,
                keep: false,
                why: "excluded by nsh.json".into(),
            });
            continue;
        }
        let imported = uses.is_none_or(|u| u.computed_import || u.imports.contains_key(*module));
        // The global `WebSocket` is the `websocket` module's native side.
        let global = *feature == "websocket" && uses.is_some_and(|u| u.global_websocket);
        out.push(if global {
            Choice {
                feature,
                keep: true,
                why: "the app may use the global `WebSocket`".into(),
            }
        } else if imported {
            Choice {
                feature,
                keep: true,
                why: format!("the app may import `{module}`"),
            }
        } else if named(feature) {
            Choice {
                feature,
                keep: true,
                why: "the app keeps it".into(),
            }
        } else {
            Choice {
                feature,
                keep: false,
                why: format!("nothing imports `{module}`"),
            }
        });
    }
    // The system libraries below: kept by what the bundle cannot tell
    // apart, else by what the bundle (`found`) or the app's Rust code
    // (`by_rust`) may use, or by `nsh.json`.
    let unknown = match uses {
        None => Some("the bundle was not analyzed"),
        Some(u) if u.computed_import => Some("the app loads modules by computed names"),
        Some(_) => None,
    };
    let why = |feature: &str, found: Option<String>, by_rust: Option<&str>| {
        unknown
            .map(str::to_owned)
            .or(found)
            .or(by_rust.map(str::to_owned))
            .or_else(|| named(feature).then(|| "the app keeps it".to_owned()))
    };
    let imports = |names: &[&str]| {
        let imported = uses.and_then(|u| u.imports.get("nsh"))?;
        let name = names.iter().find(|n| imported.has(n))?;
        Some(format!("the app imports `{name}`"))
    };
    let made = |made: bool, what: &str| made.then(|| format!("the app makes a `{what}`"));
    // A web view (Linux: WebKitGTK, a large system library) only when the
    // app may make one (#2377).
    let web_view = why(
        "webview",
        made(uses.is_some_and(|u| u.web_view), "WebView"),
        rust.web_view
            .then_some("the app's Rust code may make a web view"),
    );
    // Linux's GStreamer only when the app may load a `Sound`; GTK plays
    // `AudioPlayer` and `Video` without it.
    let sound = why(
        "sound",
        imports(SOUND_EXPORTS),
        rust.sound.then_some("the app's Rust code may load a sound"),
    );
    // Windows' Media Foundation and XAudio2 only when the app may play a
    // sound, an audio player or a video.
    let media = why(
        "media",
        imports(MEDIA_EXPORTS).or_else(|| made(uses.is_some_and(|u| u.video), "Video")),
        rust.media
            .then_some("the app's Rust code may play a sound or a video"),
    );
    for (feature, why, unused) in [
        ("webview", web_view, "nothing makes a `WebView`"),
        ("sound", sound, "nothing imports `Sound`"),
        (
            "media",
            media,
            "nothing imports `Sound` or `AudioPlayer`, or makes a `Video`",
        ),
    ] {
        out.push(if excluded(feature) {
            Choice {
                feature,
                keep: false,
                why: "excluded by nsh.json".into(),
            }
        } else {
            Choice {
                feature,
                keep: why.is_some(),
                why: why.unwrap_or_else(|| unused.into()),
            }
        });
    }
    out
}

/// The features that are parts of `nsh/base` of their own: a Windows
/// or macOS runner linked for an app ([`crate::runner_link`]) has a part when
/// [`choose`] keeps its feature.
const PART_FEATURES: &[&str] = &["editor", "rich-editor", "plot", "term", "emoji-picker"];

/// The gates of the parts of `nsh/base` a runner linked for the app keeps:
/// those its bundle links ([`linked_gates`]), and those of the part
/// features [`choose`] keeps.
pub(crate) fn part_gates(
    uses: Option<&nsh_bundler::NativeUse>,
    features: &FeaturesConfig,
    rust: RustCodeUse,
) -> Vec<String> {
    let mut gates = linked_gates(uses);
    for choice in choose(uses, features, rust) {
        if !PART_FEATURES.contains(&choice.feature) {
            continue;
        }
        let need = BY_GATE
            .iter()
            .find(|(feature, _)| *feature == choice.feature)
            .map_or(&[][..], |(_, need)| *need);
        if !choice.keep {
            if features.is_excluded(choice.feature) {
                gates.retain(|g| !need.contains(&g.as_str()));
            }
            continue;
        }
        for gate in need {
            if !gates.iter().any(|g| g == gate) {
                gates.push((*gate).to_owned());
            }
        }
    }
    gates
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle(code: &str) -> nsh_bundler::NativeUse {
        let mut uses = nsh_bundler::NativeUse::default();
        uses.add(code, |s| {
            s == "nsh" || s.starts_with("nsh/") || s == "websocket"
        });
        uses
    }

    fn web_view() -> RustCodeUse {
        RustCodeUse {
            web_view: true,
            ..Default::default()
        }
    }

    fn kept(choices: &[Choice]) -> Vec<&'static str> {
        choices
            .iter()
            .filter(|c| c.keep)
            .map(|c| c.feature)
            .collect()
    }

    #[test]
    fn a_button_app_leaves_the_large_parts_out() {
        let uses = bundle("import { Button } from 'nsh/base'; Button;");
        assert_eq!(
            kept(&choose(
                Some(&uses),
                &FeaturesConfig::default(),
                RustCodeUse::default()
            )),
            ["js", "net", "svg"]
        );
    }

    #[test]
    fn an_import_keeps_its_feature_and_dropping_it_leaves_it_out() {
        let with = bundle("import { Editor } from 'nsh/base'; Editor;");
        let k = kept(&choose(
            Some(&with),
            &FeaturesConfig::default(),
            RustCodeUse::default(),
        ));
        assert!(k.contains(&"editor") && k.contains(&"highlight"), "{k:?}");
        let k = kept(&choose(
            Some(&bundle("import { Button } from 'nsh/base'; Button;")),
            &FeaturesConfig::default(),
            RustCodeUse::default(),
        ));
        assert!(!k.contains(&"editor"), "{k:?}");
    }

    #[test]
    fn a_linked_runner_keeps_the_parts_imported_or_named() {
        let button = bundle("import { Button } from 'nsh/base'; Button;");
        let gates = part_gates(
            Some(&button),
            &FeaturesConfig::default(),
            RustCodeUse::default(),
        );
        assert!(!gates.iter().any(|g| g == "nsh_part_editor"), "{gates:?}");
        let gates = part_gates(
            Some(&button),
            &FeaturesConfig::keep(&["plot"]),
            RustCodeUse::default(),
        );
        assert!(gates.iter().any(|g| g == "nsh_part_plot"), "{gates:?}");
        let editor = bundle("import { Editor } from 'nsh/base'; Editor;");
        let gates = part_gates(
            Some(&editor),
            &FeaturesConfig::default(),
            RustCodeUse::default(),
        );
        assert!(gates.iter().any(|g| g == "nsh_part_editor"), "{gates:?}");
        // Highlighting is kept with a `TextView`, but is not a part.
        let text = bundle("import { TextView } from 'nsh/base'; TextView;");
        let gates = part_gates(
            Some(&text),
            &FeaturesConfig::default(),
            RustCodeUse::default(),
        );
        assert!(!gates.iter().any(|g| g == "nsh_part_editor"), "{gates:?}");
    }

    #[test]
    fn text_view_keeps_highlight_and_math() {
        let k = kept(&choose(
            Some(&bundle("import { TextView } from 'nsh/base'; TextView;")),
            &FeaturesConfig::default(),
            RustCodeUse::default(),
        ));
        assert!(k.contains(&"highlight") && k.contains(&"math"), "{k:?}");
    }

    #[test]
    fn what_cannot_be_told_keeps_everything() {
        assert!(
            choose(None, &FeaturesConfig::default(), RustCodeUse::default())
                .iter()
                .all(|c| c.keep)
        );
        let k = choose(
            Some(&bundle("const m = 'nsh/' + x; import(m);")),
            &FeaturesConfig::default(),
            RustCodeUse::default(),
        );
        assert!(k.iter().all(|c| c.keep), "{k:?}");
    }

    #[test]
    fn the_global_websocket_keeps_websocket() {
        let uses = bundle("const ws = new WebSocket('wss://example.com'); ws;");
        assert!(uses.global_websocket);
        assert!(
            kept(&choose(
                Some(&uses),
                &FeaturesConfig::default(),
                RustCodeUse::default()
            ))
            .contains(&"websocket")
        );
        let uses = bundle("import { Button } from 'nsh/base'; Button;");
        assert!(
            !kept(&choose(
                Some(&uses),
                &FeaturesConfig::default(),
                RustCodeUse::default()
            ))
            .contains(&"websocket")
        );
    }

    #[test]
    fn modules_and_named_features_are_kept() {
        let uses = bundle("import { connect } from 'websocket'; connect;");
        let k = kept(&choose(
            Some(&uses),
            &FeaturesConfig::keep(&["plot"]),
            RustCodeUse::default(),
        ));
        assert!(
            k.contains(&"websocket") && k.contains(&"plot") && !k.contains(&"updater"),
            "{k:?}"
        );
    }

    #[test]
    fn web_view_only_when_something_makes_one() {
        let has = |c: &[Choice]| c.iter().any(|c| c.feature == "webview" && c.keep);
        let plain = bundle("import { Text } from 'nsh'; element('text');");
        assert!(!has(&choose(
            Some(&plain),
            &FeaturesConfig::default(),
            RustCodeUse::default()
        )));
        assert!(has(&choose(
            Some(&plain),
            &FeaturesConfig::default(),
            web_view()
        )));
        assert!(has(&choose(
            Some(&plain),
            &FeaturesConfig::keep(&["webview"]),
            RustCodeUse::default()
        )));
        assert!(has(&choose(
            Some(&bundle("element('webview', {});")),
            &FeaturesConfig::default(),
            RustCodeUse::default()
        )));
        assert!(has(&choose(
            None,
            &FeaturesConfig::default(),
            RustCodeUse::default()
        )));
    }

    #[test]
    fn sound_and_media_only_when_the_app_plays_them() {
        let has = |c: &[Choice], f: &str| c.iter().any(|c| c.feature == f && c.keep);
        let none = RustCodeUse::default();
        let empty = FeaturesConfig::default();
        // A button app, as sysmon's: neither GStreamer nor Media Foundation.
        let plain =
            bundle("import { Button } from 'nsh/base'; import { View } from 'nsh'; Button; View;");
        let c = choose(Some(&plain), &empty, none);
        assert!(!has(&c, "sound") && !has(&c, "media"), "{c:?}");
        // `Sound` needs both.
        let c = choose(
            Some(&bundle("import { Sound } from 'nsh'; Sound.load('a.wav');")),
            &empty,
            none,
        );
        assert!(has(&c, "sound") && has(&c, "media"), "{c:?}");
        // GTK plays `AudioPlayer` and `Video` on Linux: only Windows' `media`.
        for code in [
            "import { AudioPlayer } from 'nsh'; new AudioPlayer('a.mp3');",
            "import { Video } from 'nsh'; f(Video);",
            "_$element('video', { src: 'a.mp4' });",
        ] {
            let c = choose(Some(&bundle(code)), &empty, none);
            assert!(!has(&c, "sound") && has(&c, "media"), "{code}: {c:?}");
        }
        // A namespace used whole may load a sound.
        let c = choose(
            Some(&bundle("import * as n from 'nsh'; use(n);")),
            &empty,
            none,
        );
        assert!(has(&c, "sound") && has(&c, "media"), "{c:?}");
        // What cannot be told, the app's Rust code and `nsh.json` keep them.
        for c in [
            choose(None, &empty, none),
            choose(Some(&bundle("import(name);")), &empty, none),
            choose(
                Some(&plain),
                &empty,
                RustCodeUse {
                    sound: true,
                    media: true,
                    ..Default::default()
                },
            ),
            choose(
                Some(&plain),
                &FeaturesConfig::keep(&["sound", "media"]),
                none,
            ),
        ] {
            assert!(has(&c, "sound") && has(&c, "media"), "{c:?}");
        }
        let c = choose(
            Some(&plain),
            &empty,
            RustCodeUse {
                media: true,
                ..Default::default()
            },
        );
        assert!(!has(&c, "sound") && has(&c, "media"), "{c:?}");
    }

    #[test]
    fn excluded_feature_wins_over_scanner_and_bundle_hits() {
        let plain = bundle("import { Text } from 'nsh'; element('text');");
        let cfg = FeaturesConfig {
            include: Vec::new(),
            exclude: vec!["webview".into()],
        };
        // Wins over Rust source scanner hit.
        let choices = choose(Some(&plain), &cfg, web_view());
        let wv = choices.iter().find(|c| c.feature == "webview").unwrap();
        assert!(!wv.keep);
        assert_eq!(wv.why, "excluded by nsh.json");

        // Wins over bundle hit and unanalyzed bundle.
        for uses in [Some(bundle("element('webview', {});")), None] {
            let choices = choose(uses.as_ref(), &cfg, web_view());
            let wv = choices.iter().find(|c| c.feature == "webview").unwrap();
            assert!(!wv.keep);
            assert_eq!(wv.why, "excluded by nsh.json");
        }

        // Also works for BY_GATE and BY_MODULE features.
        let editor = bundle(
            "import { Editor } from 'nsh/base'; import { connect } from 'websocket'; Editor; connect;",
        );
        let cfg = FeaturesConfig {
            include: Vec::new(),
            exclude: vec!["editor".into(), "websocket".into()],
        };
        let choices = choose(Some(&editor), &cfg, RustCodeUse::default());
        for f in ["editor", "websocket"] {
            let c = choices.iter().find(|c| c.feature == f).unwrap();
            assert!(!c.keep, "{f} should be excluded");
            assert_eq!(c.why, "excluded by nsh.json");
        }
        let gates = part_gates(Some(&editor), &cfg, RustCodeUse::default());
        assert!(!gates.iter().any(|g| g == "nsh_part_editor"), "{gates:?}");
    }

    #[test]
    fn features_config_deserializes_array_and_object_forms() {
        let list: FeaturesConfig = serde_json::from_str(r#"["plot", "webview"]"#).unwrap();
        assert_eq!(list.include, vec!["plot", "webview"]);
        assert!(list.exclude.is_empty());
        list.check().unwrap();

        let obj: FeaturesConfig =
            serde_json::from_str(r#"{"include": ["plot"], "exclude": ["webview"]}"#).unwrap();
        assert_eq!(obj.include, vec!["plot"]);
        assert_eq!(obj.exclude, vec!["webview"]);
        obj.check().unwrap();

        let exclude_only: FeaturesConfig =
            serde_json::from_str(r#"{"exclude": ["webview"]}"#).unwrap();
        assert!(exclude_only.include.is_empty());
        assert_eq!(exclude_only.exclude, vec!["webview"]);
        exclude_only.check().unwrap();
    }

    #[test]
    fn features_config_check_rejects_unknown_required_and_conflicting_excludes() {
        let unknown = FeaturesConfig {
            include: Vec::new(),
            exclude: vec!["webviews".into()],
        };
        let err = unknown.check().unwrap_err().to_string();
        assert!(err.contains("unknown feature `webviews`"), "{err}");

        let required = FeaturesConfig {
            include: Vec::new(),
            exclude: vec!["js".into()],
        };
        let err = required.check().unwrap_err().to_string();
        assert!(err.contains("`js` is required"), "{err}");

        let conflict = FeaturesConfig {
            include: vec!["webview".into()],
            exclude: vec!["webview".into()],
        };
        let err = conflict.check().unwrap_err().to_string();
        assert!(
            err.contains("cannot be in both `include` and `exclude`"),
            "{err}"
        );
    }

    #[test]
    fn from_manifest_propagates_parse_and_check_errors() {
        // Missing "features" -> default.
        let empty = FeaturesConfig::from_manifest(&serde_json::json!({})).unwrap();
        assert_eq!(empty, FeaturesConfig::default());

        // Valid exclude object.
        let valid = FeaturesConfig::from_manifest(&serde_json::json!({
            "features": { "exclude": ["webview"] }
        }))
        .unwrap();
        assert!(valid.is_excluded("webview"));

        // Invalid shape -> clear parse error.
        let err = FeaturesConfig::from_manifest(&serde_json::json!({
            "features": 42
        }))
        .unwrap_err()
        .to_string();
        assert!(err.contains("nsh.json `features`"), "{err}");

        // Typo in exclude -> clear validation error.
        let err = FeaturesConfig::from_manifest(&serde_json::json!({
            "features": { "exclude": ["webviews"] }
        }))
        .unwrap_err()
        .to_string();
        assert!(err.contains("unknown feature `webviews`"), "{err}");
    }
}
