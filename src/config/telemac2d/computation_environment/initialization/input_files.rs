//! # Config entries for section Telemac2d / computation_environment / initialization / input_files
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct InputFiles {
    pub bottom_smoothings: i64,
    pub bottom_smoothings_after_user_modifications: bool,
    pub bottom_topography_file: String,
    pub boundary_conditions_file: String,
    pub fortran_file: String,
    pub geometry_file: String,
    pub geometry_file_format: GeometryFileFormat,
    pub reference_file: String,
    pub reference_file_format: ReferenceFileFormat,
    pub validation: bool,
}

impl InputFiles {
    /// Create a InputFiles from a [casfile]
    ///
    /// # Example
    ///
    /// ```no_run
    /// use free_surface::config::dicofile;
    /// use free_surface::config::casfile;
    ///
    /// let dico = dicofile::parse_file("telemac2d.dico").unwrap();
    /// let cas_parser = casfile::Parser::new(&dico);
    /// let casfile = cas_parser.parse_file("my_study.cas").unwrap();
    ///
    /// let cfg = InputFiles::try_from_config(casfile).unwrap();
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
    ) -> Result<Self, ConfigImportErrors> {
        let bottom_smoothings_key = String::from("BOTTOM SMOOTHINGS");
        let bottom_smoothings =
            if let Some(bottom_smoothings_config) = config.get(&bottom_smoothings_key) {
                i64::try_from(bottom_smoothings_config)?
            } else {
                0_i64
            };
        let bottom_smoothings_after_user_modifications_key =
            String::from("BOTTOM SMOOTHINGS AFTER USER MODIFICATIONS");
        let bottom_smoothings_after_user_modifications =
            if let Some(bottom_smoothings_after_user_modifications_config) =
                config.get(&bottom_smoothings_after_user_modifications_key)
            {
                bool::try_from(bottom_smoothings_after_user_modifications_config)?
            } else {
                true
            };
        let bottom_topography_file_key = String::from("BOTTOM TOPOGRAPHY FILE");
        let bottom_topography_file =
            if let Some(bottom_topography_file_config) = config.get(&bottom_topography_file_key) {
                String::try_from(bottom_topography_file_config)?
            } else {
                String::from("")
            };
        let boundary_conditions_file_key = String::from("BOUNDARY CONDITIONS FILE");
        let boundary_conditions_file = if let Some(boundary_conditions_file_config) =
            config.get(&boundary_conditions_file_key)
        {
            String::try_from(boundary_conditions_file_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: boundary_conditions_file_key,
            });
        };
        let fortran_file_key = String::from("FORTRAN FILE");
        let fortran_file = if let Some(fortran_file_config) = config.get(&fortran_file_key) {
            String::try_from(fortran_file_config)?
        } else {
            String::from("")
        };
        let geometry_file_key = String::from("GEOMETRY FILE");
        let geometry_file = if let Some(geometry_file_config) = config.get(&geometry_file_key) {
            String::try_from(geometry_file_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: geometry_file_key,
            });
        };
        let geometry_file_format_key = String::from("GEOMETRY FILE FORMAT");
        let geometry_file_format =
            if let Some(geometry_file_format_config) = config.get(&geometry_file_format_key) {
                GeometryFileFormat::try_from(geometry_file_format_config)?
            } else {
                GeometryFileFormat::try_from("SERAFIN")?
            };
        let reference_file_key = String::from("REFERENCE FILE");
        let reference_file = if let Some(reference_file_config) = config.get(&reference_file_key) {
            String::try_from(reference_file_config)?
        } else {
            String::from("")
        };
        let reference_file_format_key = String::from("REFERENCE FILE FORMAT");
        let reference_file_format =
            if let Some(reference_file_format_config) = config.get(&reference_file_format_key) {
                ReferenceFileFormat::try_from(reference_file_format_config)?
            } else {
                ReferenceFileFormat::try_from("SERAFIN")?
            };
        let validation_key = String::from("VALIDATION");
        let validation = if let Some(validation_config) = config.get(&validation_key) {
            bool::try_from(validation_config)?
        } else {
            false
        };

        Ok(Self {
            bottom_smoothings,
            bottom_smoothings_after_user_modifications,
            bottom_topography_file,
            boundary_conditions_file,
            fortran_file,
            geometry_file,
            geometry_file_format,
            reference_file,
            reference_file_format,
            validation,
        })
    }
}
#[derive(Debug)]
pub enum GeometryFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for GeometryFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "SERAFIN" => Ok(GeometryFileFormat::Serafin),
            "SERAFIND" => Ok(GeometryFileFormat::Serafind),
            "MED" => Ok(GeometryFileFormat::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for GeometryFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        GeometryFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for GeometryFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => GeometryFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<GeometryFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| GeometryFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum ReferenceFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl<'a> TryFrom<&'a str> for ReferenceFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value {
            "SERAFIN" => Ok(ReferenceFileFormat::Serafin),
            "SERAFIND" => Ok(ReferenceFileFormat::Serafind),
            "MED" => Ok(ReferenceFileFormat::Med),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value.to_string()),
            }),
        }
    }
}
impl TryFrom<String> for ReferenceFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        ReferenceFileFormat::try_from(value.as_str())
    }
}
impl TryFrom<&ConfigValue> for ReferenceFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => ReferenceFileFormat::try_from(value.as_str()),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<ReferenceFileFormat> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::StringCollection(values) => values
                .iter()
                .map(|value| ReferenceFileFormat::try_from(value.as_str()))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "StringCollection".into(),
            }),
        }
    }
}
