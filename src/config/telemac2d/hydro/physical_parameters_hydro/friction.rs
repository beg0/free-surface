//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / friction
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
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
        let definition_of_zones =
            if let Some(definition_of_zones_config) = config.get(&definition_of_zones_key) {
                bool::try_from(definition_of_zones_config)?
            } else {
                false
            };
        let depth_in_friction_terms_key = String::from("DEPTH IN FRICTION TERMS");
        let depth_in_friction_terms = if let Some(depth_in_friction_terms_config) =
            config.get(&depth_in_friction_terms_key)
        {
            DepthInFrictionTerms::try_from(depth_in_friction_terms_config)?
        } else {
            DepthInFrictionTerms::try_from(1)?
        };
        let friction_coefficient_key = String::from("FRICTION COEFFICIENT");
        let friction_coefficient =
            if let Some(friction_coefficient_config) = config.get(&friction_coefficient_key) {
                f64::try_from(friction_coefficient_config)?
            } else {
                50_f64
            };
        let friction_data_key = String::from("FRICTION DATA");
        let friction_data = if let Some(friction_data_config) = config.get(&friction_data_key) {
            bool::try_from(friction_data_config)?
        } else {
            false
        };
        let friction_data_file_key = String::from("FRICTION DATA FILE");
        let friction_data_file =
            if let Some(friction_data_file_config) = config.get(&friction_data_file_key) {
                String::try_from(friction_data_file_config)?
            } else {
                String::from("")
            };
        let law_of_bottom_friction_key = String::from("LAW OF BOTTOM FRICTION");
        let law_of_bottom_friction =
            if let Some(law_of_bottom_friction_config) = config.get(&law_of_bottom_friction_key) {
                LawOfBottomFriction::try_from(law_of_bottom_friction_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: law_of_bottom_friction_key,
                });
            };
        let law_of_friction_on_lateral_boundaries_key =
            String::from("LAW OF FRICTION ON LATERAL BOUNDARIES");
        let law_of_friction_on_lateral_boundaries =
            if let Some(law_of_friction_on_lateral_boundaries_config) =
                config.get(&law_of_friction_on_lateral_boundaries_key)
            {
                LawOfFrictionOnLateralBoundaries::try_from(
                    law_of_friction_on_lateral_boundaries_config,
                )?
            } else {
                LawOfFrictionOnLateralBoundaries::try_from(0)?
            };
        let manning_default_value_for_colebrook_white_law_key =
            String::from("MANNING DEFAULT VALUE FOR COLEBROOK-WHITE LAW");
        let manning_default_value_for_colebrook_white_law =
            if let Some(manning_default_value_for_colebrook_white_law_config) =
                config.get(&manning_default_value_for_colebrook_white_law_key)
            {
                f64::try_from(manning_default_value_for_colebrook_white_law_config)?
            } else {
                0.02_f64
            };
        let maximum_number_of_friction_domains_key =
            String::from("MAXIMUM NUMBER OF FRICTION DOMAINS");
        let maximum_number_of_friction_domains =
            if let Some(maximum_number_of_friction_domains_config) =
                config.get(&maximum_number_of_friction_domains_key)
            {
                i64::try_from(maximum_number_of_friction_domains_config)?
            } else {
                10_i64
            };
        let roughness_coefficient_of_boundaries_key =
            String::from("ROUGHNESS COEFFICIENT OF BOUNDARIES");
        let roughness_coefficient_of_boundaries =
            if let Some(roughness_coefficient_of_boundaries_config) =
                config.get(&roughness_coefficient_of_boundaries_key)
            {
                f64::try_from(roughness_coefficient_of_boundaries_config)?
            } else {
                100_f64
            };
        let vegetation_friction_key = String::from("VEGETATION FRICTION");
        let vegetation_friction =
            if let Some(vegetation_friction_config) = config.get(&vegetation_friction_key) {
                bool::try_from(vegetation_friction_config)?
            } else {
                false
            };
        let zones_file_key = String::from("ZONES FILE");
        let zones_file = if let Some(zones_file_config) = config.get(&zones_file_key) {
            String::try_from(zones_file_config)?
        } else {
            String::from("")
        };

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
#[derive(Debug)]
pub enum DepthInFrictionTerms {
    /// "nodal"
    Nodal = 1,
    /// "average"
    Average = 2,
}

impl TryFrom<i64> for DepthInFrictionTerms {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(DepthInFrictionTerms::Nodal),
            2 => Ok(DepthInFrictionTerms::Average),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for DepthInFrictionTerms {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => DepthInFrictionTerms::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<DepthInFrictionTerms> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| DepthInFrictionTerms::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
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

impl TryFrom<i64> for LawOfBottomFriction {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(LawOfBottomFriction::NoFriction),
            1 => Ok(LawOfBottomFriction::Haaland),
            2 => Ok(LawOfBottomFriction::Chezy),
            3 => Ok(LawOfBottomFriction::Strickler),
            4 => Ok(LawOfBottomFriction::Manning),
            5 => Ok(LawOfBottomFriction::Nikuradse),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for LawOfBottomFriction {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => LawOfBottomFriction::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<LawOfBottomFriction> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| LawOfBottomFriction::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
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

impl TryFrom<i64> for LawOfFrictionOnLateralBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(LawOfFrictionOnLateralBoundaries::NoFriction),
            1 => Ok(LawOfFrictionOnLateralBoundaries::Haaland),
            2 => Ok(LawOfFrictionOnLateralBoundaries::Chezy),
            3 => Ok(LawOfFrictionOnLateralBoundaries::Strickler),
            4 => Ok(LawOfFrictionOnLateralBoundaries::Manning),
            5 => Ok(LawOfFrictionOnLateralBoundaries::Nikuradse),
            6 => Ok(LawOfFrictionOnLateralBoundaries::LogLaw),
            7 => Ok(LawOfFrictionOnLateralBoundaries::ColebrookWhite),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for LawOfFrictionOnLateralBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => LawOfFrictionOnLateralBoundaries::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<LawOfFrictionOnLateralBoundaries> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| LawOfFrictionOnLateralBoundaries::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
