//! # Parser of textual telemac dico files
use num_traits::int::PrimInt;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;

use super::super::configvalue::{parse_single_value, parse_value, ConfigValue, DicoType};
use super::super::parse_helpers::unquote_single;
use super::super::parse_helpers::{
    DamoclesCommandStatus, DamoclesError, DamoclesParser, KeywordParseInfo, TokenInfo,
};
use crate::aui::diagnostic::collector::Diagnostics;
use crate::aui::diagnostic::textlocalisation::{CursorPos, TextLoc, TextLocalisation, TextSpan};

use super::dicokeyword::{ChoiceOptionHelp, DicoKeyword, GuiControl, KeywordTextDescription};
use super::{normalize_keyword_name, Dico, DicoInner, LOCALES};

#[derive(Debug, fluent_message::FluentMessage)]
pub enum DicoParseError {
    ReadFileFailure {
        #[fluent(display)]
        error: std::io::Error,
    },
    MissingField {
        field: &'static str,
    },
    UnknownField {
        field: String,
    },
    InvalidValue {
        field: String,
        reason: String,
    },
    TooManyValues {
        field: String,
        got_count: usize,
        expected_count: usize,
    },
    NotEnoughValues {
        field: String,
        got_count: usize,
        expected_count: usize,
    },
    InvalidDefaultValue {
        field: String,
        value: String,
        reason: String,
    },
    // DuplicatedKey {
    //     field: String,
    //     block_span: TextSpan,
    // },

    // InconsistentDefaultValues {
    //     field: String,
    //     reason: String,
    // },
    InvalidChoice {
        field: String,
        option: String,
        reason: String,
    },
    // InconsistentChoiceOption {
    //     lang1: String,
    //     lang2: String,
    //     choices1: Vec<ConfigValue>,
    //     choices2: Vec<ConfigValue>,
    // },
    InconsistentChoiceOption {
        cnt1: usize,
        cnt2: usize,
    },
}

/// Parse a Telemac dico file
pub fn parse_file<P: AsRef<Path>>(filename: P) -> Result<Dico, Diagnostics> {
    let file_pos = TextLoc::from(filename.as_ref());

    let content = std::fs::read_to_string(&filename).map_err(|error| {
        Diagnostics::from_single_error(DicoParseError::ReadFileFailure { error }, file_pos.clone())
    })?;

    parse_dico_with_textloc(&content, Arc::new(filename.as_ref().to_path_buf()))
}

/// Parse a Telemac dico from a buffer
pub fn parse(input: &str) -> Result<Dico, Diagnostics> {
    let filename: Arc<PathBuf> = Arc::default();
    parse_dico_with_textloc(input, filename)
}

fn parse_dico_with_textloc(input: &str, filename: Arc<PathBuf>) -> Result<Dico, Diagnostics> {
    let block_span = TextSpan::new(filename.clone(), CursorPos::default(), CursorPos::default());
    let mut parser = DicoFieldParser {
        fields: HashMap::new(),
        block_span,
        filename,
        diag: Diagnostics::default(),
        keywords: Vec::new(),
    };

    parser.parse_fields(input);
    parser.finalize_parsing();

    parser.diag.add_source(parser.filename.as_ref(), input);

    if parser.diag.has_errors(false) {
        Err(parser.diag)
    } else {
        Ok(parser.to_dico())
    }
}

/// Parse a single keyword block into key->raw_value pairs, then build a DicoKeyword.
fn parse_block(
    fields: &HashMap<String, KeywordParseInfo>,
    block_span: &TextSpan,
    diag: &mut Diagnostics,
) -> Option<DicoKeyword> {
    let mut text_desc: HashMap<String, KeywordTextDescription> = HashMap::new();
    let mut choices_per_local: HashMap<String, Vec<ConfigValue>> = HashMap::new();

    // Helper closures

    // Get a vector of TokenInfo of exactly `expected_count`
    let get_n = |key: &'static str,
                 expected_count: usize,
                 diag: &mut Diagnostics|
     -> Option<&Vec<TokenInfo>> {
        let kpi = fields.get(key)?;
        let parse_infos = &kpi.values;
        if parse_infos.len() != expected_count {
            let pos = if parse_infos.len() >= 2 {
                parse_infos[1].pos.clone()
            } else {
                block_span.clone()
            };
            diag.error(DicoParseError::TooManyValues {
                field: key.to_string(),
                expected_count,
                got_count: parse_infos.len(),
            })
            .with_textspan(pos);

            None
        } else {
            Some(parse_infos)
        }
    };

    let get_last = |key: &'static str, diag: &mut Diagnostics| -> Option<&TokenInfo> {
        let kpi = fields.get(key)?;
        let parse_infos = &kpi.values;
        if parse_infos.is_empty() {
            let pos = if parse_infos.len() >= 2 {
                parse_infos[1].pos.clone()
            } else {
                block_span.clone()
            };

            diag.error(DicoParseError::NotEnoughValues {
                field: key.to_string(),
                expected_count: 1,
                got_count: parse_infos.len(),
            })
            .with_textloc(pos.to_textloc());

            None
        } else {
            Some(&parse_infos[parse_infos.len() - 1])
        }
    };

    let get_one = |key: &'static str, diag: &mut Diagnostics| -> Option<&TokenInfo> {
        get_n(key, 1, diag).map(|v| &v[0])
    };

    let get_val_one = |key: &'static str, diag: &mut Diagnostics| -> Option<String> {
        get_one(key, diag).map(|token_info| token_info.token.clone())
    };

    let require_one = |key: &'static str, diag: &mut Diagnostics| -> String {
        match get_one(key, diag) {
            Some(token_info) => token_info.token.clone(),
            None => {
                diag.error(DicoParseError::MissingField { field: key })
                    .with_textspan(block_span.clone());
                String::new()
            }
        }
    };

    let type_ = get_one("TYPE", diag)
        .and_then(|desc| match unquote_single(desc.token.as_str()).as_str() {
            "STRING" | "CARACTERE" => Some(DicoType::String),
            "INTEGER" | "ENTIER" => Some(DicoType::Integer),
            "REAL" | "REEL" => Some(DicoType::Real),
            "LOGICAL" | "LOGIQUE" => Some(DicoType::Logical),
            other => {
                diag.error(DicoParseError::InvalidValue {
                    field: "TYPE".into(),
                    reason: format!("unknown type '{}'", other),
                })
                .with_textspan(desc.pos.clone());
                None
            }
        })
        .unwrap_or(DicoType::String);

    let default_taille = TokenInfo {
        token: String::from("1"),
        pos: block_span.clone(),
    };

    let taille: u32 = parse_integer_field(
        "TAILLE",
        get_one("TAILLE", diag).or(Some(&default_taille)),
        diag,
        block_span,
    );

    let french_names = ("NOM", "AIDE", "DEFAUT", "CHOIX", "RUBRIQUE");
    let english_names = ("NOM1", "AIDE1", "DEFAUT1", "CHOIX1", "RUBRIQUE1");

    for (locale, names) in [(LOCALES[1], french_names), (LOCALES[0], english_names)] {
        let name = require_one(names.0, diag);
        let help = get_val_one(names.1, diag).unwrap_or_default();
        let kpi_defaults = fields.get(names.2);
        let nargs = taille.try_into().unwrap();

        let default_val: Option<ConfigValue> = kpi_defaults.and_then(|kpi| {
            let values = kpi.fixed_list_values(&type_, nargs);
            match parse_value(&values, &type_, nargs) {
                Ok(res) => Some(res),
                Err(errors) => {
                    for (entry, reason) in errors {
                        diag.error(DicoParseError::InvalidDefaultValue {
                            field: String::from(names.2),
                            value: entry.token.clone(),
                            reason,
                        })
                        .with_textspan(entry.pos.clone());
                    }
                    None
                }
            }
        });

        let classification: Vec<String> = fields
            .get(names.4)
            .map(|kpi| kpi.values.iter().map(|v| v.token.clone()).collect())
            .unwrap_or_default();

        let choices_text_with_loc = fields
            .get(names.3)
            .map(|kpi| kpi.fixed_list_values(&type_, nargs))
            .unwrap_or_default();

        let mut choices_help: Vec<ChoiceOptionHelp> =
            Vec::with_capacity(choices_text_with_loc.len());
        let mut choices_values: Vec<ConfigValue> = Vec::with_capacity(choices_text_with_loc.len());

        for entry in choices_text_with_loc {
            let (option_token, help_text) = parse_choice_help(entry);

            match parse_single_value(&option_token, &type_) {
                Ok(option) => {
                    choices_values.push(option.clone());
                    choices_help.push(ChoiceOptionHelp {
                        option,
                        help: help_text,
                    });
                }
                Err((entry, reason)) => {
                    diag.error(DicoParseError::InvalidChoice {
                        field: String::from(names.3),
                        option: entry.token.clone(),
                        reason,
                    })
                    .with_textspan(entry.pos.clone());
                }
            };
        }

        text_desc.insert(
            String::from(locale),
            KeywordTextDescription {
                name,
                help,
                default_val,
                choices_help,
                classification,
            },
        );
        choices_per_local.insert(String::from(locale), choices_values);
    }

    // let mnemo = require_one("MNEMO", diag);

    let apparence =
        get_last("APPARENCE", diag).and_then(|token_info| match token_info.token.as_str() {
            "LIST" | "LISTE IS EDITABLE" | "TOMLIST" => Some(GuiControl::List),
            "DYNLIST" => Some(GuiControl::DynList),
            "DYNLIST2" | "LISTE IS SELECT" => Some(GuiControl::MultipleDynList),
            "TUPLE" => Some(GuiControl::Tuple),
            "FILE_OR_FOLDER" | "LISTE IS FICHIER" => Some(GuiControl::Path),
            other => {
                diag.error(DicoParseError::InvalidValue {
                    field: "APPARENCE".into(),
                    reason: format!("unknown apparence '{}'", other),
                })
                .with_textspan(token_info.pos.clone());
                None
            }
        });

    // let index: u32 = parse_integer_field(
    //     "INDEX",
    //     get_one("INDEX", diag),
    //     diag,
    //     block_span,
    // );

    let submit = get_val_one("SUBMIT", diag)
        .map(|s| parse_semicolon_list(&s, false))
        .unwrap_or_default();

    let niveau: i32 = get_one("NIVEAU", diag)
        .map(|token_info| parse_integer_field("NIVEAU", Some(token_info), diag, block_span))
        .unwrap_or(1);

    let controle =
        get_n("CONTROLE", 2, diag).and_then(|infos| parse_controle(&infos[0], &infos[1], diag));

    let choices_cnt = LOCALES.iter().map(|locale| {
        text_desc
            .get(locale.to_owned())
            .map_or(0, |desc| desc.choices_help.len())
    });

    match all_equals(choices_cnt) {
        Ok(_) => {}
        Err((cnt1, cnt2)) => {
            diag.error(DicoParseError::InconsistentChoiceOption { cnt1, cnt2 })
                // TODO: don't put the full block here as guilty. Instead add 2
                // 'hint' pointing to the declaration of both CHOIX & CHOIX1
                .with_textspan(block_span.clone());
        }
    }

    let compose = get_val_one("COMPOSE", diag);
    let comport = fields.get("COMPORT").map(|kpi| {
        kpi.values
            .iter()
            .map(|token_info| token_info.token.clone())
            .collect()
    });

    if !diag.has_errors(false) {
        Some(DicoKeyword {
            text_desc,
            type_,
            // index,
            nargs: taille,
            submit,
            // mnemo,
            boundaries: controle,
            selection_control: apparence,
            compose,
            comport,
            level: niveau,
        })
    } else {
        None // Errors already reported `diag`
    }
}

struct DicoFieldParser {
    /// Filename of the dico (if any)
    /// Kept as a Arc<PathBuf> thus it is the same references for all
    /// the diagnostics
    filename: Arc<PathBuf>,

    /// Fields of the current block
    fields: HashMap<String, KeywordParseInfo>,
    /// Start postion of the current block
    block_span: TextSpan,

    /// All errors encountered during processing
    pub diag: Diagnostics,

    /// All keywords already parsed
    keywords: Vec<Rc<DicoKeyword>>,
}

const VALID_DICO_KEYS: [&str; 20] = [
    "NOM1",
    "NOM",
    "TYPE",
    "INDEX",
    "TAILLE",
    "SUBMIT",
    "DEFAUT1",
    "DEFAUT",
    "MNEMO",
    "CONTROLE",
    "CHOIX1",
    "CHOIX",
    "APPARENCE",
    "RUBRIQUE1",
    "RUBRIQUE",
    "COMPOSE",
    "COMPORT",
    "NIVEAU",
    "AIDE1",
    "AIDE",
];

/// Keys that starts a new block
const NEW_BLOCK_KEY: [&str; 2] = ["NOM", "NOM1"];

impl DamoclesParser for DicoFieldParser {
    fn diag(&mut self) -> &mut Diagnostics {
        &mut self.diag
    }

    fn cmd(&mut self, cmd: TokenInfo) -> Option<DamoclesCommandStatus> {
        let mut exit_code = DamoclesCommandStatus::Success;
        // TODO: better processing of "LIS", "ETA" & "IND" command.
        // For now, they are handled the same way

        match cmd.token[1..].to_ascii_uppercase().as_str() {
            "DYN" => {
                // Consider all dico as "dynamic",  thus ignore this command
            }
            "LIS" | "ETA" | "IND" => {
                dbg!(&self.fields);
            }
            "STO" => {
                self.diag
                    .error(DamoclesError::StopCommand { cmd: cmd.token })
                    .with_textspan(cmd.pos);
                exit_code = DamoclesCommandStatus::Exit
            }
            "FIN" => {
                exit_code = DamoclesCommandStatus::Exit;
            }
            "DOC" => {
                eprintln!("cmd DOC is deprecated");
            }
            _ => {
                self.diag
                    .error(DamoclesError::UnknownCommand { cmd: cmd.token })
                    .with_textspan(cmd.pos);
                return None;
            }
        };

        Some(exit_code)
    }

    fn loc(&self, pos: CursorPos) -> TextLoc {
        TextLoc::new(&self.filename, pos)
    }

    fn span(&self, start: CursorPos, end: CursorPos) -> TextSpan {
        TextSpan::new(&self.filename, start, end)
    }

    fn new_field(&mut self, kpi: KeywordParseInfo) {
        let key_upper = normalize_keyword_name(kpi.keyname());
        if VALID_DICO_KEYS.contains(&key_upper.as_str()) {
            if self.fields.is_empty() {
                self.block_span = kpi.key.pos.clone();
            }

            let kpi_end_pos = kpi.values.last().unwrap().pos.end();

            let new_block = match self.fields.entry(key_upper.clone()) {
                std::collections::hash_map::Entry::Occupied(mut entry) => {
                    // Duplicated key, this may means a new block

                    if NEW_BLOCK_KEY.contains(&entry.key().as_str()) {
                        let mut new_fields = HashMap::new();
                        let block_span = kpi.key.pos.clone();
                        new_fields.insert(entry.key().clone(), kpi);
                        Some((new_fields, block_span))
                    } else {
                        // FIXME: It looks like a good idea to warm the user if a dico contains a duplicated key.
                        // However, it appears that telemac dico (such as telemac3d.dico or khione.dico) contain
                        // duplicated key. Thus we must ignore such errors if we want to be 100% compatible with
                        // telemac
                        // diag.warn(&DicoParseError::DuplicatedKey {
                        //     field: kpi.key.token.clone(),
                        //     block_span: self.block_span.clone(),
                        // }, kpi.key.start_pos.clone());
                        entry.insert(kpi);
                        None
                    }
                }
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(kpi);
                    None
                }
            };

            if let Some((new_fields, block_span)) = new_block {
                self.process_block();

                // Start the new block
                self.fields = new_fields;
                self.block_span = block_span;
            } else {
                // If it's not a new block, extend the TextSpan of the block up to the last value
                // of the new entry
                let start_pos = self.block_span.start_pos();
                self.block_span =
                    TextSpan::new(self.block_span.filename_arc(), start_pos, kpi_end_pos);
            }
        } else {
            self.diag
                .error(DicoParseError::UnknownField {
                    field: kpi.key.token.to_string(),
                })
                .with_textspan(kpi.key.pos.clone());
        }
    }
}

impl DicoFieldParser {
    fn process_block(&mut self) {
        if let Some(keyword) = parse_block(&self.fields, &self.block_span, &mut self.diag) {
            self.keywords.push(Rc::new(keyword));
        }
    }

    /// Finalize the parser.
    /// Handle the last block
    pub fn finalize_parsing(&mut self) {
        if !self.fields.is_empty() {
            self.process_block();
        }
    }

    pub fn to_dico(&self) -> Dico {
        let mut per_locale: HashMap<String, DicoInner> = HashMap::with_capacity(LOCALES.len());

        for locale in LOCALES {
            let locale = locale.to_owned();
            let mut inner: DicoInner = HashMap::with_capacity(self.keywords.len());
            for kw in &self.keywords {
                if let Some(desc) = kw.text_desc.get(&locale) {
                    inner.insert(desc.name.clone(), kw.clone());
                }
            }

            per_locale.insert(locale.to_owned(), inner);
        }

        Dico { per_locale }
    }
}

fn parse_integer_field<T: PrimInt + Default + FromStr>(
    name: &'static str,
    description: Option<&TokenInfo>,
    diag: &mut Diagnostics,
    block_span: &TextSpan,
) -> T
where
    <T as FromStr>::Err: std::fmt::Display,
{
    match description {
        Some(desc) => desc.token.trim().parse::<T>().unwrap_or_else(|e| {
            diag.error(DicoParseError::InvalidValue {
                field: name.into(),
                reason: format!("'{}' is not a valid integer: {:#}", desc.token, e),
            })
            .with_textspan(desc.pos.clone());
            T::default()
        }),
        None => {
            diag.error(DicoParseError::MissingField { field: name })
                .with_textspan(block_span.clone());
            T::default()
        }
    }
}

fn parse_controle(min: &TokenInfo, max: &TokenInfo, diag: &mut Diagnostics) -> Option<(f64, f64)> {
    match (
        min.token.trim().parse::<f64>(),
        max.token.trim().parse::<f64>(),
    ) {
        (Ok(min_float), Ok(max_float)) => Some((min_float, max_float)),
        (Err(min_err), _) => {
            diag.error(DicoParseError::InvalidValue {
                field: "CONTROLE".to_owned(),
                reason: format!("Invalid min value '{}': {}", min.token, min_err),
            })
            .with_textspan(min.pos.clone());
            None
        }
        (_, Err(max_err)) => {
            diag.error(DicoParseError::InvalidValue {
                field: "CONTROLE".to_owned(),
                reason: format!("Invalid max value '{}': {}", max.token, max_err),
            })
            .with_textspan(max.pos.clone());
            None
        }
    }
}

/// Parse a semicolon-separated list of possibly single-quoted strings.
/// Handles multiline values like:
///   'CHOICE A';
///   'CHOICE B';
///   'CHOICE C'
fn parse_semicolon_list(raw: &String, unquote_entries: bool) -> Vec<String> {
    let to_split = if !unquote_entries {
        &unquote_single(raw.as_str())
    } else {
        raw
    };

    let single_entry_unquote_fct = if unquote_entries {
        |s: &str| unquote_single(s.trim())
    } else {
        |s: &str| String::from(s)
    };

    to_split
        .split(';')
        .map(single_entry_unquote_fct)
        .filter(|s| !s.is_empty())
        .collect()
}

/// Parse one entry in the "CHOIX" (or "CHOIX1") field.
/// It can be in the form "option" or "option=help_text"
fn parse_choice_help(option_and_help: TokenInfo) -> (TokenInfo, String) {
    let text = &option_and_help.token;
    if let Some(eq_pos) = text.find([':', '=']) {
        let non_whitespace = |c: char| !c.is_whitespace();
        let untrimmed_value = &text[..eq_pos];
        let first_non_whitespace = untrimmed_value
            .find(non_whitespace)
            .map(|byte_idx| untrimmed_value[..byte_idx].chars().count())
            .unwrap_or(0);

        // Compute new token for the name
        // Assume it starts and end at the same line.
        let new_value = untrimmed_value.trim().to_owned();
        let new_pos = option_and_help.pos.clone_with_range(
            option_and_help.pos.column() + first_non_whitespace,
            option_and_help.pos.column() + first_non_whitespace + new_value.chars().count() - 1,
        );

        let option_token = TokenInfo {
            token: new_value,
            pos: new_pos,
        };
        //TODO: often this text is double-quoted. Need to unquote it.
        let help_text = text[eq_pos + 1..].trim().to_owned();

        (option_token, help_text)
    } else {
        // No "equal" sign, it means it's only the name, without an help text
        (option_and_help, String::new())
    }
}

fn all_equals<T: Iterator>(mut iter: T) -> Result<T::Item, (T::Item, T::Item)>
where
    T::Item: Eq + Default,
{
    let first = iter.next();
    if let Some(first_value) = first {
        iter.try_fold(first_value, |prev, new| {
            if prev == new {
                Ok(prev)
            } else {
                Err((prev, new))
            }
        })
    } else {
        Ok(T::Item::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filename_arc() -> Arc<PathBuf> {
        Arc::new(PathBuf::from("h2g2.txt"))
    }

    #[test]
    fn parse_choice_help_single_option() {
        let option_and_help = TokenInfo {
            token: "42".to_owned(),
            pos: TextSpan::new(filename_arc(), CursorPos::new(1, 1), CursorPos::new(1, 2)),
        };

        let (ti, help) = parse_choice_help(option_and_help);

        assert_eq!(ti.token.as_str(), "42");
        assert_eq!(
            ti.pos,
            TextSpan::new(filename_arc(), CursorPos::new(1, 1), CursorPos::new(1, 2))
        );
        assert!(help.is_empty());
    }

    #[test]
    fn parse_choice_help_equal_sign() {
        let option_and_help = TokenInfo {
            token: "  42 = \"answer to universe, life and everything\"".to_owned(),
            pos: TextSpan::new(filename_arc(), CursorPos::new(1, 1), CursorPos::new(1, 57)),
        };

        let (ti, help) = parse_choice_help(option_and_help);

        assert_eq!(ti.token.as_str(), "42");
        assert_eq!(
            ti.pos,
            TextSpan::new(filename_arc(), CursorPos::new(1, 3), CursorPos::new(1, 4))
        );
        assert_eq!(help, "\"answer to universe, life and everything\"");
    }

    #[test]
    fn parse_choice_help_semicolumn_sign_and_nbsp() {
        let option_and_help = TokenInfo {
            token: "  \u{00A0}42 : \"answer to universe, life and everything\"".to_owned(),
            pos: TextSpan::new(filename_arc(), CursorPos::new(1, 1), CursorPos::new(1, 57)),
        };

        let (ti, help) = parse_choice_help(option_and_help);

        assert_eq!(ti.token.as_str(), "42");
        assert_eq!(
            ti.pos,
            TextSpan::new(filename_arc(), CursorPos::new(1, 4), CursorPos::new(1, 5))
        );
        assert_eq!(help, "\"answer to universe, life and everything\"");
    }
}

// cSpell:ignore apparence choix liste fichier entier logique defaut rubrique niveau dynlist
