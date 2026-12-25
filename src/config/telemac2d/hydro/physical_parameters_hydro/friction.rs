//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / friction
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Friction {
    pub definition_of_zones: bool,
    pub depth_in_friction_terms: DepthInFrictionTerms,
    pub friction_coefficient: f64,
    pub friction_data: bool,
    pub friction_data_file: String,
    pub law_of_bottom_friction: LawOfBottomFriction,
    pub law_of_friction_on_lateral_boundaries: LawOfFrictionOnLateralBoundaries,
    pub manning_default_value_for_colebrook_white_law: f64,
    pub maximum_number_of_friction_domains: i64,
    pub roughness_coefficient_of_boundaries: f64,
    pub vegetation_friction: bool,
    pub zones_file: String,
}

impl Friction {
    /// Create a Friction from a [casfile]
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
    /// let cfg = Friction::try_from_config(casfile).unwrap();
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
        let definition_of_zones_key = String::from("DEFINITION OF ZONES");
        let definition_of_zones_config =
            config
                .get(&definition_of_zones_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: definition_of_zones_key,
                })?;
        let definition_of_zones = bool::try_from(definition_of_zones_config)?;
        let depth_in_friction_terms_key = String::from("DEPTH IN FRICTION TERMS");
        let depth_in_friction_terms_config =
            config
                .get(&depth_in_friction_terms_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: depth_in_friction_terms_key,
                })?;
        let depth_in_friction_terms =
            DepthInFrictionTerms::try_from(depth_in_friction_terms_config)?;
        let friction_coefficient_key = String::from("FRICTION COEFFICIENT");
        let friction_coefficient_config =
            config
                .get(&friction_coefficient_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: friction_coefficient_key,
                })?;
        let friction_coefficient = f64::try_from(friction_coefficient_config)?;
        let friction_data_key = String::from("FRICTION DATA");
        let friction_data_config =
            config
                .get(&friction_data_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: friction_data_key,
                })?;
        let friction_data = bool::try_from(friction_data_config)?;
        let friction_data_file_key = String::from("FRICTION DATA FILE");
        let friction_data_file_config =
            config
                .get(&friction_data_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: friction_data_file_key,
                })?;
        let friction_data_file = String::try_from(friction_data_file_config)?;
        let law_of_bottom_friction_key = String::from("LAW OF BOTTOM FRICTION");
        let law_of_bottom_friction_config =
            config
                .get(&law_of_bottom_friction_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: law_of_bottom_friction_key,
                })?;
        let law_of_bottom_friction = LawOfBottomFriction::try_from(law_of_bottom_friction_config)?;
        let law_of_friction_on_lateral_boundaries_key =
            String::from("LAW OF FRICTION ON LATERAL BOUNDARIES");
        let law_of_friction_on_lateral_boundaries_config = config
            .get(&law_of_friction_on_lateral_boundaries_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: law_of_friction_on_lateral_boundaries_key,
            })?;
        let law_of_friction_on_lateral_boundaries = LawOfFrictionOnLateralBoundaries::try_from(
            law_of_friction_on_lateral_boundaries_config,
        )?;
        let manning_default_value_for_colebrook_white_law_key =
            String::from("MANNING DEFAULT VALUE FOR COLEBROOK-WHITE LAW");
        let manning_default_value_for_colebrook_white_law_config = config
            .get(&manning_default_value_for_colebrook_white_law_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: manning_default_value_for_colebrook_white_law_key,
            })?;
        let manning_default_value_for_colebrook_white_law =
            f64::try_from(manning_default_value_for_colebrook_white_law_config)?;
        let maximum_number_of_friction_domains_key =
            String::from("MAXIMUM NUMBER OF FRICTION DOMAINS");
        let maximum_number_of_friction_domains_config = config
            .get(&maximum_number_of_friction_domains_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: maximum_number_of_friction_domains_key,
            })?;
        let maximum_number_of_friction_domains =
            i64::try_from(maximum_number_of_friction_domains_config)?;
        let roughness_coefficient_of_boundaries_key =
            String::from("ROUGHNESS COEFFICIENT OF BOUNDARIES");
        let roughness_coefficient_of_boundaries_config = config
            .get(&roughness_coefficient_of_boundaries_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: roughness_coefficient_of_boundaries_key,
            })?;
        let roughness_coefficient_of_boundaries =
            f64::try_from(roughness_coefficient_of_boundaries_config)?;
        let vegetation_friction_key = String::from("VEGETATION FRICTION");
        let vegetation_friction_config =
            config
                .get(&vegetation_friction_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: vegetation_friction_key,
                })?;
        let vegetation_friction = bool::try_from(vegetation_friction_config)?;
        let zones_file_key = String::from("ZONES FILE");
        let zones_file_config =
            config
                .get(&zones_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: zones_file_key,
                })?;
        let zones_file = String::try_from(zones_file_config)?;

        Ok(Self {
            definition_of_zones,
            depth_in_friction_terms,
            friction_coefficient,
            friction_data,
            friction_data_file,
            law_of_bottom_friction,
            law_of_friction_on_lateral_boundaries,
            manning_default_value_for_colebrook_white_law,
            maximum_number_of_friction_domains,
            roughness_coefficient_of_boundaries,
            vegetation_friction,
            zones_file,
        })
    }
}
pub enum DepthInFrictionTerms {
    /// "nodal"
    Nodal = 1,
    /// "average"
    Average = 2,
}

impl TryFrom<&ConfigValue> for DepthInFrictionTerms {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(DepthInFrictionTerms::Nodal),
                2 => Ok(DepthInFrictionTerms::Average),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

pub enum LawOfBottomFriction {
    /// "NO FRICTION"
    NoFriction = 0,
    /// "HAALAND"
    Haaland = 1,
    /// "CHEZY"
    Chezy = 2,
    /// "STRICKLER"
    Strickler = 3,
    /// "MANNING"
    Manning = 4,
    /// "NIKURADSE"
    Nikuradse = 5,
}

impl TryFrom<&ConfigValue> for LawOfBottomFriction {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(LawOfBottomFriction::NoFriction),
                1 => Ok(LawOfBottomFriction::Haaland),
                2 => Ok(LawOfBottomFriction::Chezy),
                3 => Ok(LawOfBottomFriction::Strickler),
                4 => Ok(LawOfBottomFriction::Manning),
                5 => Ok(LawOfBottomFriction::Nikuradse),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

pub enum LawOfFrictionOnLateralBoundaries {
    /// "NO FRICTION"
    NoFriction = 0,
    /// "HAALAND"
    Haaland = 1,
    /// "CHEZY"
    Chezy = 2,
    /// "STRICKLER"
    Strickler = 3,
    /// "MANNING"
    Manning = 4,
    /// "NIKURADSE"
    Nikuradse = 5,
    /// "LOG LAW"
    LogLaw = 6,
    /// "COLEBROOK-WHITE"
    ColebrookWhite = 7,
}

impl TryFrom<&ConfigValue> for LawOfFrictionOnLateralBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(LawOfFrictionOnLateralBoundaries::NoFriction),
                1 => Ok(LawOfFrictionOnLateralBoundaries::Haaland),
                2 => Ok(LawOfFrictionOnLateralBoundaries::Chezy),
                3 => Ok(LawOfFrictionOnLateralBoundaries::Strickler),
                4 => Ok(LawOfFrictionOnLateralBoundaries::Manning),
                5 => Ok(LawOfFrictionOnLateralBoundaries::Nikuradse),
                6 => Ok(LawOfFrictionOnLateralBoundaries::LogLaw),
                7 => Ok(LawOfFrictionOnLateralBoundaries::ColebrookWhite),
                _ => Err(ConfigImportErrors::UnsupportedValue {
                    value: config.clone(),
                }),
            },
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}
