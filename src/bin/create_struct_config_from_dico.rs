use free_surface::config::configvalue::{ConfigValue, DicoType};
use free_surface::config::dicofile::{parse_file, Dico, DicoKeyword};
use heck::{AsSnakeCase, AsUpperCamelCase};
use indoc::writedoc;
use std::collections::{BTreeMap, HashSet};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::{collections::HashMap, process::ExitCode};

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
enum SectionEntry {
    SubSection {
        name: String,
        content: BTreeMap<String, SectionEntry>,
    },
    ConfigValue {
        name: String,
        type_: String,
        scalar_type: String,
        keyword: Option<DicoKeyword>,
        is_enum: bool,
        is_optional: bool,
        default_val: Option<ConfigValue>,
        //        keyword: &'a DicoKeyword,
    },
}

impl SectionEntry {
    fn content_mut(&mut self) -> &mut BTreeMap<String, SectionEntry> {
        match self {
            SectionEntry::SubSection { content, .. } => content,
            SectionEntry::ConfigValue { name, .. } => {
                panic!("expected SubSection, got ConfigValue leaf '{name}'")
            }
        }
    }

    fn name(&self) -> &String {
        match self {
            SectionEntry::SubSection { name, content: _ } => name,
            SectionEntry::ConfigValue { name, .. } => name,
        }
    }
}
struct EnumMemberDef {
    name: String,
    value: String,
    help: String,
}

struct EnumDef {
    name: String,
    config_type: DicoType,
    classification: Classification,
    members: Vec<EnumMemberDef>,
}
fn get_rust_type(type_: &DicoType) -> &'static str {
    match type_ {
        DicoType::String => "String",
        DicoType::Integer => "i64",
        DicoType::Real => "f64",
        DicoType::Logical => "bool",
    }
}

type Classification = Vec<String>;

fn get_section_entry<'b>(
    sections: &'b mut HashMap<Classification, SectionEntry>,
    classification: &Classification,
) -> &'b mut SectionEntry {
    let default = String::from("telemac2d");
    let section_name = classification.last().unwrap_or(&default);

    sections
        .entry(classification.clone())
        .or_insert(SectionEntry::SubSection {
            name: format!("{}", AsUpperCamelCase(section_name)),
            content: BTreeMap::new(),
        })
}

/// Organize keyword by sections
/// & define enum for keyword with choices
fn get_sections(
    dico: &Dico,
) -> (
    HashMap<Classification, SectionEntry>,
    HashMap<String, EnumDef>,
) {
    let mut sections: HashMap<Classification, SectionEntry> = HashMap::new();
    let mut enums_def: HashMap<String, EnumDef> = HashMap::new();

    for (kw_name, keyword) in dico.iter() {
        let help = keyword.text_desc.get(&String::from("en")).unwrap();

        let classification: Classification = help
            .classification
            .iter()
            .filter_map(|s| if s.is_empty() { None } else { Some(s.clone()) })
            .collect();

        // For keyword with choice, create an enum for it
        let choices = &help.choices_help;
        let (scalar_type, is_enum): (String, bool) = if !choices.is_empty() {
            let mut members: Vec<EnumMemberDef> = choices
                .iter()
                .map(|choice| match &choice.option {
                    ConfigValue::String(value) => {
                        let name: String = if value.is_empty() {
                            "None".to_owned()
                        } else {
                            let normalized_value =
                                value.replace("1/", "InverseOf").replace("+", "Plus");
                            format!("{}", AsUpperCamelCase(normalized_value))
                        };
                        EnumMemberDef {
                            name,
                            value: value.clone(),
                            help: choice.help.clone(),
                        }
                    }
                    _ => EnumMemberDef {
                        name: {
                            let normalized_name =
                                choice.help.replace("1/", "InverseOf").replace("+", "Plus");

                            format!("{}", AsUpperCamelCase(normalized_name))
                        },
                        value: choice.option.to_string(),
                        help: choice.help.clone(),
                    },
                })
                .collect();

            dedupe_with_suffix::<EnumMemberDef, _, _>(
                members.as_mut_slice(),
                |emd| emd.name.as_str(),
                |emd, new_name| emd.name = new_name,
            );
            let enum_def = EnumDef {
                name: format!("{}", AsUpperCamelCase(kw_name)),
                config_type: keyword.type_.clone(),
                classification: classification.clone(),
                members,
            };
            enums_def.insert(kw_name.clone(), enum_def);

            (format!("{}", AsUpperCamelCase(kw_name)), true)
        } else {
            (get_rust_type(&keyword.type_).into(), false)
        };

        let is_collection = help.default_val.as_ref().is_some_and(|d| d.is_collection());

        let type_ = if is_collection {
            format!("Vec::<{scalar_type}>")
        } else {
            scalar_type.clone()
        };

        let section_entry = get_section_entry(&mut sections, &classification);
        section_entry.content_mut().insert(
            kw_name.clone(),
            SectionEntry::ConfigValue {
                name: kw_name.clone(),
                type_,
                scalar_type,
                is_enum,
                keyword: Some(keyword.clone()),
                is_optional: false, /*keyword.level > 0, */
                default_val: help.default_val.clone(),
            },
        );
    }

    let mut all_classifications: Vec<Classification> = sections.keys().cloned().collect();
    for classification in all_classifications.iter_mut() {
        while let Some(section_name) = classification.pop() {
            let type_ = format!("{}", AsUpperCamelCase(&section_name));
            let basic_type = type_.clone();
            let upper_section_entry = get_section_entry(&mut sections, classification);
            upper_section_entry
                .content_mut()
                .entry(section_name.clone())
                .or_insert(SectionEntry::ConfigValue {
                    name: section_name,
                    type_,
                    scalar_type: basic_type,
                    keyword: None,
                    is_optional: false,
                    is_enum: false,
                    default_val: None,
                });
        }
    }

    (sections, enums_def)
}

fn dedupe_with_suffix<T, G, S>(items: &mut [T], get: G, set: S)
where
    G: Fn(&T) -> &str,
    S: Fn(&mut T, String),
{
    // Snapshot the current names so we can compute new ones without holding borrows on `items`
    let names: Vec<String> = items.iter().map(|t| get(t).to_string()).collect();

    // Reserve every original name so generated suffixes never collide with them
    let mut used: HashSet<String> = names.iter().cloned().collect();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut counters: HashMap<&str, usize> = HashMap::new();
    let mut new_names: Vec<String> = Vec::with_capacity(names.len());

    for name in &names {
        if seen.insert(name.as_str()) {
            // First occurrence keeps its name
            new_names.push(name.clone());
        } else {
            // Duplicate: find the next free suffix
            let n = counters.entry(name.as_str()).or_insert(1);
            loop {
                *n += 1;
                let candidate = format!("{name}{n}");
                if used.insert(candidate.clone()) {
                    new_names.push(candidate);
                    break;
                }
            }
        }
    }

    // Write the names back, only touching items that actually changed
    for ((item, old), new) in items.iter_mut().zip(&names).zip(new_names) {
        if *old != new {
            set(item, new);
        }
    }
}

fn dico_type_to_str(type_: &DicoType) -> &'static str {
    match type_ {
        DicoType::String => "String",
        DicoType::Integer => "Integer",
        DicoType::Real => "Real",
        DicoType::Logical => "Logical",
    }
}

fn configvalue_type_to_str(config: &ConfigValue) -> &'static str {
    match config {
        ConfigValue::String(..) => "String",
        ConfigValue::Path(..) => "Path",
        ConfigValue::Boolean(..) => "Boolean",
        ConfigValue::Integer(..) => "Integer",
        ConfigValue::Float(..) => "Float",
        ConfigValue::StringCollection(..) => "StringCollection",
        ConfigValue::PathCollection(..) => "PathCollection",
        ConfigValue::BooleanCollection(..) => "BooleanCollection",
        ConfigValue::IntegerCollection(..) => "IntegerCollection",
        ConfigValue::FloatCollection(..) => "FloatCollection",
    }
}

fn main() -> ExitCode {
    let dico = parse_file(".cache/test-data/extracted/cfa2c05e41b28ba8aaea19b4b483e6d848bb08f823c8526c0824953a1cb4d564/telemac-mascaret-v8p4r0/sources/telemac2d/telemac2d.dico").expect("bad dico");

    let (mut sections, enums_def) = get_sections(&dico);

    let mut classifications: Vec<_> = sections.keys().collect();
    classifications.sort();

    for classification in &classifications {
        let mut submodule_path = PathBuf::from("src/config/telemac2d/");
        let mut module_path = PathBuf::from("src/config/telemac2d.rs");
        std::fs::create_dir_all(&submodule_path).unwrap();

        let mut config_sections = String::from("Telemac2d");

        for component_name in classification.iter().take(classification.len()) {
            let intermediate_name = format!("{}", AsSnakeCase(component_name));
            config_sections = format!("{} / {}", config_sections, intermediate_name);
            let mut new_module_path = submodule_path.clone();
            let mut new_submodule_path = submodule_path.clone();
            new_module_path.push(&intermediate_name);
            new_submodule_path.push(&intermediate_name);

            new_module_path.add_extension("rs");

            if !new_module_path.exists() {
                std::fs::create_dir_all(submodule_path).unwrap();

                let mut module_file = OpenOptions::new()
                    .create(true)
                    .truncate(false)
                    .append(true)
                    .open(&module_path)
                    .unwrap();
                writeln!(module_file, "pub mod {intermediate_name};").unwrap();

                let mut new_module_file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(&new_module_path)
                    .unwrap_or_else(|e| panic!("Can't open {}: {e}", new_module_path.display()));
                writedoc!(
                    new_module_file,
                    "
                    //! # Config entries for section {config_sections}
                    use crate::config::configvalue::{{ConfigImportErrors, ConfigValue}};
                    use std::collections::HashMap;

                    ",
                )
                .unwrap();
            }
            submodule_path = new_submodule_path;
            module_path = new_module_path;
        }
    }

    let mut imported_struct: HashSet<PathBuf> = HashSet::with_capacity(sections.len());
    for classification in &classifications {
        let mut submodule_path = PathBuf::from("src/config/telemac2d/");
        let mut module_path = PathBuf::from("src/config/telemac2d.rs");

        for component_name in classification.iter().take(classification.len()) {
            let intermediate_name = format!("{}", AsSnakeCase(component_name));
            let mut new_module_path = submodule_path.clone();
            let mut new_submodule_path = submodule_path.clone();
            new_module_path.push(&intermediate_name);
            new_submodule_path.push(&intermediate_name);

            new_module_path.add_extension("rs");

            if !imported_struct.contains(&new_module_path) {
                let mut module_file = OpenOptions::new().append(true).open(&module_path).unwrap();
                writeln!(
                    module_file,
                    "use {intermediate_name}::{};",
                    AsUpperCamelCase(component_name)
                )
                .unwrap();
                imported_struct.insert(new_module_path.clone());
            }
            submodule_path = new_submodule_path;
            module_path = new_module_path;
        }
    }

    // Struct definition & impl
    for (classification, section) in sections.iter_mut() {
        let mut module_file = module_file_from_classification(classification).unwrap();

        // Struct defintion
        writeln!(module_file, "\n#[derive(Debug)]").unwrap();
        writeln!(module_file, "pub struct {} {{", section.name()).unwrap();
        for (_section_name, section) in section.content_mut().iter() {
            if let SectionEntry::ConfigValue {
                name,
                type_,
                is_optional,
                ..
            } = section
            {
                let t: &String = if *is_optional {
                    &format!("Option<{type_}>")
                } else {
                    type_
                };

                writeln!(module_file, "    pub {}: {},", AsSnakeCase(name), t).unwrap();
            }
        }
        writeln!(module_file, "}}\n").unwrap();

        // Implem of Self::try_from_config()
        writedoc!(
            module_file,
            "
            impl {struct_name} {{
                /// Create a {struct_name} from a [casfile]
                ///
                /// # Example
                ///
                /// ```no_run
                /// use free_surface::config::dicofile;
                /// use free_surface::config::casfile;
                ///
                /// let dico = dicofile::parse_file(\"telemac2d.dico\").unwrap();
                /// let cas_parser = casfile::Parser::new(&dico);
                /// let casfile = cas_parser.parse_file(\"my_study.cas\").unwrap();
                ///
                /// let cfg = {struct_name}::try_from_config(casfile).unwrap();
                ///
                /// ```
                ///
                /// # Errors
                ///
                /// If the config struct (or a sub structure) cannot be filled, an error is returned.
                ///
                /// Returns:
                ///  - [ConfigImportErrors::MissingValue] when a mandatory value is missing in `config`
                ///  - [ConfigImportErrors::UnsupportedTypeConversion] when the [ConfigValue] associated
                ///    with a key cannot be converted to the targeted type
                ///  - [ConfigImportErrors::UnsupportedValue] for values out of range in case of enum
                ///
                pub fn try_from_config(
                    config: &HashMap<String, ConfigValue>,
                ) -> Result<Self, ConfigImportErrors> {{
            ",
            struct_name = section.name()
        )
        .unwrap();

        for (_section_name, section) in section.content_mut().iter() {
            if let SectionEntry::ConfigValue {
                name,
                type_,
                scalar_type,
                keyword,
                is_optional,
                is_enum,
                default_val,
            } = section
            {
                if let Some(kw) = keyword {
                    let native_type = get_rust_type(&kw.type_);

                    let field_name = AsSnakeCase(name);

                    let present_config_block = if *is_optional {
                        format!("Some({type_}::try_from({field_name}_config)?)")
                    } else {
                        format!("{type_}::try_from({field_name}_config)?")
                    };

                    let missing_config_block = if *is_optional {
                        "None".into()
                    } else {
                        if let Some(default) = default_val {
                            let default_as_str = if default.is_collection() {
                                let s = format!("{:?}", default);
                                //let s = format!("{:?}", default).replace("[", "vec![");
                                s[configvalue_type_to_str(default).len() + 1..s.len() - 1]
                                    .to_owned()
                            } else {
                                default.to_string()
                            };

                            if default.is_collection() {
                                if *is_enum {
                                    let collection_size = default.len();
                                    indoc::formatdoc! {"
                                    let ret: Vec<{scalar_type}> = ({default_as_str} as [{native_type}; {collection_size}])
                                        .iter()
                                        .map(|value| {scalar_type}::try_from(*value))
                                        .collect::<Result<Vec<{scalar_type}>, ConfigImportErrors>>()?;
                                    ret
                                "}
                                } else {
                                    format!("vec!{default_as_str}")
                                }
                            } else {
                                if *is_enum {
                                    if kw.type_ == DicoType::String {
                                        format! {"{type_}::try_from(\"{default_as_str}\")?"}
                                    } else {
                                        format! {"{type_}::try_from({default_as_str})?"}
                                    }
                                } else {
                                    if kw.type_ == DicoType::String {
                                        format! {"String::from(\"{default_as_str}\")"}
                                    } else if kw.type_ == DicoType::Logical {
                                        default_as_str
                                    } else {
                                        format! {"{default_as_str}_{type_}"}
                                    }
                                }
                            }

                            // if *is_enum {
                            //     format!("{type_}::try_from({})?", default_as_str)
                            // } else {
                            //     default_as_str
                            // }
                        } else {
                            format!(
                                "return Err(ConfigImportErrors::MissingValue {{
                                key: {field_name}_key
                            }});"
                            )
                        }
                    };

                    writeln!(
                        module_file,
                        "        let {field_name}_key = String::from(\"{name}\");"
                    )
                    .unwrap();

                    writedoc!(module_file, "
                    let {field_name} = if let Some({field_name}_config) = config.get(&{field_name}_key) {{
                        {present_config_block}
                    }}
                    else {{
                        {missing_config_block}
                    }};
                    ").unwrap();
                } else {
                    writeln!(
                        module_file,
                        "        let {field_name} = {type_}::try_from_config(config)?;",
                        field_name = AsSnakeCase(name)
                    )
                    .unwrap();
                }
            }
        }

        writeln!(module_file, "\n        Ok(Self {{").unwrap();

        for (_section_name, section) in section.content_mut().iter() {
            if let SectionEntry::ConfigValue { name, .. } = section {
                writeln!(
                    module_file,
                    "            {field_name},",
                    field_name = AsSnakeCase(name)
                )
                .unwrap();
            }
        }

        writedoc!(
            module_file,
            "
                    }})
                }}
            }}"
        )
        .unwrap();

        module_file.flush().unwrap();
    }

    let mut enums: Vec<_> = enums_def.values().collect();
    enums.sort_by(|a, b| a.name.cmp(&b.name));

    // Now defining & implementing enum
    for enum_def in enums {
        let mut module_file = module_file_from_classification(&enum_def.classification).unwrap();

        // Enum definition
        writeln!(module_file, "\n#[derive(Debug)]").unwrap();
        writeln!(module_file, "pub enum {} {{", enum_def.name).unwrap();
        for emd in enum_def.members.iter() {
            if !emd.help.is_empty() {
                writeln!(module_file, "    /// {}", emd.help).unwrap();
            }
            if enum_def.config_type != DicoType::String {
                writeln!(module_file, "    {} = {},", emd.name, emd.value).unwrap();
            } else {
                writeln!(module_file, "    {},", emd.name).unwrap();
            }
        }
        writeln!(module_file, "}}\n").unwrap();

        // Enum try_from() implementation

        let impl_lifespan = if enum_def.config_type == DicoType::String {
            "<'a>"
        } else {
            ""
        };

        let from_type_base = if enum_def.config_type == DicoType::String {
            "&'a str"
        } else {
            get_rust_type(&enum_def.config_type)
        };

        let config_value_accessor = if enum_def.config_type == DicoType::String {
            "value.as_str()"
        } else {
            "*value"
        };

        let raw_value_to_config_value = if enum_def.config_type == DicoType::String {
            "value.to_string()"
        } else {
            "value"
        };

        indoc::writedoc!(
            module_file,
            "
            impl{impl_lifespan} TryFrom<{from_type_base}> for {enum_name} {{
                type Error = ConfigImportErrors;
                fn try_from(value: {from_type_base}) -> Result<Self, Self::Error> {{
                    match value {{
            ",
            enum_name = enum_def.name,
        )
        .unwrap();
        for emd in enum_def.members.iter() {
            let raw_value = if enum_def.config_type != DicoType::String {
                &emd.value
            } else {
                &format!("\"{}\"", emd.value)
            };
            writeln!(
                module_file,
                "            {raw_value} => Ok({enum_name}::{field_name}),",
                enum_name = enum_def.name,
                field_name = emd.name
            )
            .unwrap();
        }

        indoc::writedoc!(
            module_file,
            "
                        _ => Err(ConfigImportErrors::UnsupportedValue {{
                            value: ConfigValue::from({raw_value_to_config_value}),
                        }}),
                    }}
                }}
            }}
            ",
            //enum_name = enum_def.name,
            //type_ = dico_type_to_str(&enum_def.config_type)
        )
        .unwrap();

        // For string, we implement TryFrom<&str>
        // and TryFrom<String> as a wrapper around the former
        if enum_def.config_type == DicoType::String {
            indoc::writedoc!(
                module_file,
                "
                impl TryFrom<String> for {enum_name} {{
                    type Error = ConfigImportErrors;
                    fn try_from(value: String) -> Result<Self, Self::Error> {{
                        {enum_name}::try_from(value.as_str())
                    }}
                }}
                ",
                enum_name = enum_def.name,
            )
            .unwrap();
        }

        indoc::writedoc!(
            module_file,
            "
            impl TryFrom<&ConfigValue> for {enum_name} {{
                type Error = ConfigImportErrors;
                fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {{
                    match config {{
                        ConfigValue::{type_}(value) => {enum_name}::try_from({config_value_accessor}),
                        _ => Err(ConfigImportErrors::UnsupportedTypeConversion {{
                            expected: \"{type_}\".into(),
                        }}),
                    }}
                }}
            }}

            impl TryFrom<&ConfigValue> for Vec<{enum_name}> {{
                type Error = ConfigImportErrors;
                fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {{
                    match config {{
                        ConfigValue::{type_}Collection(values) => values
                            .iter()
                            .map(|value| {enum_name}::try_from({config_value_accessor}))
                            .collect(),
                        _ => Err(ConfigImportErrors::UnsupportedTypeConversion {{
                            expected: \"{type_}Collection\".into(),
                        }}),
                    }}
                }}
            }}

            ",
            enum_name = enum_def.name,
            type_ = dico_type_to_str(&enum_def.config_type),
        )
        .unwrap();
    }

    ExitCode::SUCCESS
}

fn module_file_from_classification(classification: &Vec<String>) -> std::io::Result<std::fs::File> {
    let mut module_path = PathBuf::from("src/config/telemac2d/");
    for component_name in classification {
        let intermediate_name = format!("{}", AsSnakeCase(component_name));
        module_path.push(intermediate_name);
    }
    module_path.add_extension("rs");
    OpenOptions::new().append(true).open(module_path)
}
