//! # Config entries for section Telemac2d / hydro / boundary_conditions_others
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct BoundaryConditionsOthers {
    pub elements_masked_by_user: bool,
    pub liquid_boundaries_file: String,
    pub option_for_liquid_boundaries: OptionForLiquidBoundaries,
    pub stage_discharge_curves: StageDischargeCurves,
    pub stage_discharge_curves_file: String,
    pub stage_discharge_curves_relaxation_coefficient: f64,
    pub velocity_profiles: VelocityProfiles,
}

impl BoundaryConditionsOthers {
    /// Create a BoundaryConditionsOthers from a [casfile]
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
    /// let cfg = BoundaryConditionsOthers::try_from_config(casfile).unwrap();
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
        let elements_masked_by_user_key = String::from("ELEMENTS MASKED BY USER");
        let elements_masked_by_user = if let Some(elements_masked_by_user_config) =
            config.get(&elements_masked_by_user_key)
        {
            bool::try_from(elements_masked_by_user_config)?
        } else {
            false
        };
        let liquid_boundaries_file_key = String::from("LIQUID BOUNDARIES FILE");
        let liquid_boundaries_file =
            if let Some(liquid_boundaries_file_config) = config.get(&liquid_boundaries_file_key) {
                String::try_from(liquid_boundaries_file_config)?
            } else {
                String::from("")
            };
        let option_for_liquid_boundaries_key = String::from("OPTION FOR LIQUID BOUNDARIES");
        let option_for_liquid_boundaries = if let Some(option_for_liquid_boundaries_config) =
            config.get(&option_for_liquid_boundaries_key)
        {
            OptionForLiquidBoundaries::try_from(option_for_liquid_boundaries_config)?
        } else {
            return Err(ConfigImportErrors::MissingValue {
                key: option_for_liquid_boundaries_key,
            });
        };
        let stage_discharge_curves_key = String::from("STAGE-DISCHARGE CURVES");
        let stage_discharge_curves =
            if let Some(stage_discharge_curves_config) = config.get(&stage_discharge_curves_key) {
                StageDischargeCurves::try_from(stage_discharge_curves_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: stage_discharge_curves_key,
                });
            };
        let stage_discharge_curves_file_key = String::from("STAGE-DISCHARGE CURVES FILE");
        let stage_discharge_curves_file = if let Some(stage_discharge_curves_file_config) =
            config.get(&stage_discharge_curves_file_key)
        {
            String::try_from(stage_discharge_curves_file_config)?
        } else {
            String::from("")
        };
        let stage_discharge_curves_relaxation_coefficient_key =
            String::from("STAGE-DISCHARGE CURVES RELAXATION COEFFICIENT");
        let stage_discharge_curves_relaxation_coefficient =
            if let Some(stage_discharge_curves_relaxation_coefficient_config) =
                config.get(&stage_discharge_curves_relaxation_coefficient_key)
            {
                f64::try_from(stage_discharge_curves_relaxation_coefficient_config)?
            } else {
                0.02_f64
            };
        let velocity_profiles_key = String::from("VELOCITY PROFILES");
        let velocity_profiles =
            if let Some(velocity_profiles_config) = config.get(&velocity_profiles_key) {
                VelocityProfiles::try_from(velocity_profiles_config)?
            } else {
                return Err(ConfigImportErrors::MissingValue {
                    key: velocity_profiles_key,
                });
            };

        Ok(Self {
            elements_masked_by_user,
            liquid_boundaries_file,
            option_for_liquid_boundaries,
            stage_discharge_curves,
            stage_discharge_curves_file,
            stage_discharge_curves_relaxation_coefficient,
            velocity_profiles,
        })
    }
}
#[derive(Debug)]
pub enum OptionForLiquidBoundaries {
    /// "classical"
    Classical = 1,
    /// "Thompson method based on characteristics"
    ThompsonMethodBasedOnCharacteristics = 2,
}

impl TryFrom<i64> for OptionForLiquidBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(OptionForLiquidBoundaries::Classical),
            2 => Ok(OptionForLiquidBoundaries::ThompsonMethodBasedOnCharacteristics),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for OptionForLiquidBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => OptionForLiquidBoundaries::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<OptionForLiquidBoundaries> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| OptionForLiquidBoundaries::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum StageDischargeCurves {
    /// "no"
    No = 0,
    /// "Z(Q)"
    ZQ = 1,
    /// "Q(Z)"
    QZ = 2,
}

impl TryFrom<i64> for StageDischargeCurves {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(StageDischargeCurves::No),
            1 => Ok(StageDischargeCurves::ZQ),
            2 => Ok(StageDischargeCurves::QZ),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for StageDischargeCurves {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => StageDischargeCurves::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<StageDischargeCurves> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| StageDischargeCurves::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}

#[derive(Debug)]
pub enum VelocityProfiles {
    /// "constant normal profile"
    ConstantNormalProfile = 1,
    /// "u and v given in the conlim file"
    UAndVGivenInTheConlimFile = 2,
    /// "normal velocity given in ubor in the conlim file"
    NormalVelocityGivenInUborInTheConlimFile = 3,
    /// "velocity proportional to square root of depth"
    VelocityProportionalToSquareRootOfDepth = 4,
    /// "velocity proportional to square root of depth, variant"
    VelocityProportionalToSquareRootOfDepthVariant = 5,
}

impl TryFrom<i64> for VelocityProfiles {
    type Error = ConfigImportErrors;
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(VelocityProfiles::ConstantNormalProfile),
            2 => Ok(VelocityProfiles::UAndVGivenInTheConlimFile),
            3 => Ok(VelocityProfiles::NormalVelocityGivenInUborInTheConlimFile),
            4 => Ok(VelocityProfiles::VelocityProportionalToSquareRootOfDepth),
            5 => Ok(VelocityProfiles::VelocityProportionalToSquareRootOfDepthVariant),
            _ => Err(ConfigImportErrors::UnsupportedValue {
                value: ConfigValue::from(value),
            }),
        }
    }
}
impl TryFrom<&ConfigValue> for VelocityProfiles {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => VelocityProfiles::try_from(*value),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "Integer".into(),
            }),
        }
    }
}

impl TryFrom<&ConfigValue> for Vec<VelocityProfiles> {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::IntegerCollection(values) => values
                .iter()
                .map(|value| VelocityProfiles::try_from(*value))
                .collect(),
            _ => Err(ConfigImportErrors::UnsupportedTypeConversion {
                expected: "IntegerCollection".into(),
            }),
        }
    }
}
