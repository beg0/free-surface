//! # Config entries for section Telemac2d / hydro / boundary_conditions_others
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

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
        let elements_masked_by_user_config =
            config
                .get(&elements_masked_by_user_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: elements_masked_by_user_key,
                })?;
        let elements_masked_by_user = bool::try_from(elements_masked_by_user_config)?;
        let liquid_boundaries_file_key = String::from("LIQUID BOUNDARIES FILE");
        let liquid_boundaries_file_config =
            config
                .get(&liquid_boundaries_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: liquid_boundaries_file_key,
                })?;
        let liquid_boundaries_file = String::try_from(liquid_boundaries_file_config)?;
        let option_for_liquid_boundaries_key = String::from("OPTION FOR LIQUID BOUNDARIES");
        let option_for_liquid_boundaries_config = config
            .get(&option_for_liquid_boundaries_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_for_liquid_boundaries_key,
            })?;
        let option_for_liquid_boundaries =
            OptionForLiquidBoundaries::try_from(option_for_liquid_boundaries_config)?;
        let stage_discharge_curves_key = String::from("STAGE-DISCHARGE CURVES");
        let stage_discharge_curves_config =
            config
                .get(&stage_discharge_curves_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: stage_discharge_curves_key,
                })?;
        let stage_discharge_curves = StageDischargeCurves::try_from(stage_discharge_curves_config)?;
        let stage_discharge_curves_file_key = String::from("STAGE-DISCHARGE CURVES FILE");
        let stage_discharge_curves_file_config = config
            .get(&stage_discharge_curves_file_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: stage_discharge_curves_file_key,
            })?;
        let stage_discharge_curves_file = String::try_from(stage_discharge_curves_file_config)?;
        let stage_discharge_curves_relaxation_coefficient_key =
            String::from("STAGE-DISCHARGE CURVES RELAXATION COEFFICIENT");
        let stage_discharge_curves_relaxation_coefficient_config = config
            .get(&stage_discharge_curves_relaxation_coefficient_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: stage_discharge_curves_relaxation_coefficient_key,
            })?;
        let stage_discharge_curves_relaxation_coefficient =
            f64::try_from(stage_discharge_curves_relaxation_coefficient_config)?;
        let velocity_profiles_key = String::from("VELOCITY PROFILES");
        let velocity_profiles_config =
            config
                .get(&velocity_profiles_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: velocity_profiles_key,
                })?;
        let velocity_profiles = VelocityProfiles::try_from(velocity_profiles_config)?;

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
pub enum OptionForLiquidBoundaries {
    /// "classical"
    Classical = 1,
    /// "Thompson method based on characteristics"
    ThompsonMethodBasedOnCharacteristics = 2,
}

impl TryFrom<&ConfigValue> for OptionForLiquidBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(OptionForLiquidBoundaries::Classical),
                2 => Ok(OptionForLiquidBoundaries::ThompsonMethodBasedOnCharacteristics),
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

pub enum StageDischargeCurves {
    /// "no"
    No = 0,
    /// "Z(Q)"
    ZQ = 1,
    /// "Q(Z)"
    QZ = 2,
}

impl TryFrom<&ConfigValue> for StageDischargeCurves {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(StageDischargeCurves::No),
                1 => Ok(StageDischargeCurves::ZQ),
                2 => Ok(StageDischargeCurves::QZ),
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

impl TryFrom<&ConfigValue> for VelocityProfiles {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(VelocityProfiles::ConstantNormalProfile),
                2 => Ok(VelocityProfiles::UAndVGivenInTheConlimFile),
                3 => Ok(VelocityProfiles::NormalVelocityGivenInUborInTheConlimFile),
                4 => Ok(VelocityProfiles::VelocityProportionalToSquareRootOfDepth),
                5 => Ok(VelocityProfiles::VelocityProportionalToSquareRootOfDepthVariant),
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
