//! # Config entries for section Telemac2d / computation_environment / initialization / input_files
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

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
        let bottom_smoothings_config =
            config
                .get(&bottom_smoothings_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: bottom_smoothings_key,
                })?;
        let bottom_smoothings = i64::try_from(bottom_smoothings_config)?;
        let bottom_smoothings_after_user_modifications_key =
            String::from("BOTTOM SMOOTHINGS AFTER USER MODIFICATIONS");
        let bottom_smoothings_after_user_modifications_config = config
            .get(&bottom_smoothings_after_user_modifications_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: bottom_smoothings_after_user_modifications_key,
            })?;
        let bottom_smoothings_after_user_modifications =
            bool::try_from(bottom_smoothings_after_user_modifications_config)?;
        let bottom_topography_file_key = String::from("BOTTOM TOPOGRAPHY FILE");
        let bottom_topography_file_config =
            config
                .get(&bottom_topography_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: bottom_topography_file_key,
                })?;
        let bottom_topography_file = String::try_from(bottom_topography_file_config)?;
        let boundary_conditions_file_key = String::from("BOUNDARY CONDITIONS FILE");
        let boundary_conditions_file_config =
            config
                .get(&boundary_conditions_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: boundary_conditions_file_key,
                })?;
        let boundary_conditions_file = String::try_from(boundary_conditions_file_config)?;
        let fortran_file_key = String::from("FORTRAN FILE");
        let fortran_file_config =
            config
                .get(&fortran_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: fortran_file_key,
                })?;
        let fortran_file = String::try_from(fortran_file_config)?;
        let geometry_file_key = String::from("GEOMETRY FILE");
        let geometry_file_config =
            config
                .get(&geometry_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: geometry_file_key,
                })?;
        let geometry_file = String::try_from(geometry_file_config)?;
        let geometry_file_format_key = String::from("GEOMETRY FILE FORMAT");
        let geometry_file_format_config =
            config
                .get(&geometry_file_format_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: geometry_file_format_key,
                })?;
        let geometry_file_format = GeometryFileFormat::try_from(geometry_file_format_config)?;
        let reference_file_key = String::from("REFERENCE FILE");
        let reference_file_config =
            config
                .get(&reference_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: reference_file_key,
                })?;
        let reference_file = String::try_from(reference_file_config)?;
        let reference_file_format_key = String::from("REFERENCE FILE FORMAT");
        let reference_file_format_config =
            config
                .get(&reference_file_format_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: reference_file_format_key,
                })?;
        let reference_file_format = ReferenceFileFormat::try_from(reference_file_format_config)?;
        let validation_key = String::from("VALIDATION");
        let validation_config =
            config
                .get(&validation_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: validation_key,
                })?;
        let validation = bool::try_from(validation_config)?;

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
pub enum GeometryFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl TryFrom<&ConfigValue> for GeometryFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SERAFIN" => Ok(GeometryFileFormat::Serafin),
                "SERAFIND" => Ok(GeometryFileFormat::Serafind),
                "MED" => Ok(GeometryFileFormat::Med),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}

pub enum ReferenceFileFormat {
    Serafin,
    Serafind,
    Med,
}

impl TryFrom<&ConfigValue> for ReferenceFileFormat {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::String(value) => match value.as_str() {
                "SERAFIN" => Ok(ReferenceFileFormat::Serafin),
                "SERAFIND" => Ok(ReferenceFileFormat::Serafind),
                "MED" => Ok(ReferenceFileFormat::Med),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "String".into(),
            }),
        }
    }
}
