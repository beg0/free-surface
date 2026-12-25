//! # Config entries for section Telemac2d / numerical_parameters / advection_info
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct AdvectionInfo {
    pub advection: bool,
    pub advection_of_h: bool,
    pub advection_of_u_and_v: bool,
    pub free_surface_gradient_compatibility: f64,
    pub mass_lumping_for_weak_characteristics: f64,
    pub mass_lumping_on_h: f64,
    pub mass_lumping_on_velocity: f64,
    pub maximum_number_of_iterations_for_advection_schemes: i64,
    pub number_of_corrections_of_distributive_schemes: i64,
    pub number_of_gauss_points_for_weak_characteristics: i64,
    pub number_of_sub_iterations_for_non_linearities: i64,
    pub number_of_sub_steps_of_distributive_schemes: i64,
    pub option_for_characteristics: OptionForCharacteristics,
    pub scheme_for_advection_of_velocities: SchemeForAdvectionOfVelocities,
    pub scheme_option_for_advection_of_velocities: i64,
    pub supg_option: i64,
    pub treatment_of_fluxes_at_the_boundaries: TreatmentOfFluxesAtTheBoundaries,
    pub type_of_advection: TypeOfAdvection,
}

impl AdvectionInfo {
    /// Create a AdvectionInfo from a [casfile]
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
    /// let cfg = AdvectionInfo::try_from_config(casfile).unwrap();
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
        let advection_key = String::from("ADVECTION");
        let advection_config = config
            .get(&advection_key)
            .ok_or(ConfigImportErrors::MissingValue { key: advection_key })?;
        let advection = bool::try_from(advection_config)?;
        let advection_of_h_key = String::from("ADVECTION OF H");
        let advection_of_h_config =
            config
                .get(&advection_of_h_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: advection_of_h_key,
                })?;
        let advection_of_h = bool::try_from(advection_of_h_config)?;
        let advection_of_u_and_v_key = String::from("ADVECTION OF U AND V");
        let advection_of_u_and_v_config =
            config
                .get(&advection_of_u_and_v_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: advection_of_u_and_v_key,
                })?;
        let advection_of_u_and_v = bool::try_from(advection_of_u_and_v_config)?;
        let free_surface_gradient_compatibility_key =
            String::from("FREE SURFACE GRADIENT COMPATIBILITY");
        let free_surface_gradient_compatibility_config = config
            .get(&free_surface_gradient_compatibility_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: free_surface_gradient_compatibility_key,
            })?;
        let free_surface_gradient_compatibility =
            f64::try_from(free_surface_gradient_compatibility_config)?;
        let mass_lumping_for_weak_characteristics_key =
            String::from("MASS-LUMPING FOR WEAK CHARACTERISTICS");
        let mass_lumping_for_weak_characteristics_config = config
            .get(&mass_lumping_for_weak_characteristics_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: mass_lumping_for_weak_characteristics_key,
            })?;
        let mass_lumping_for_weak_characteristics =
            f64::try_from(mass_lumping_for_weak_characteristics_config)?;
        let mass_lumping_on_h_key = String::from("MASS-LUMPING ON H");
        let mass_lumping_on_h_config =
            config
                .get(&mass_lumping_on_h_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: mass_lumping_on_h_key,
                })?;
        let mass_lumping_on_h = f64::try_from(mass_lumping_on_h_config)?;
        let mass_lumping_on_velocity_key = String::from("MASS-LUMPING ON VELOCITY");
        let mass_lumping_on_velocity_config =
            config
                .get(&mass_lumping_on_velocity_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: mass_lumping_on_velocity_key,
                })?;
        let mass_lumping_on_velocity = f64::try_from(mass_lumping_on_velocity_config)?;
        let maximum_number_of_iterations_for_advection_schemes_key =
            String::from("MAXIMUM NUMBER OF ITERATIONS FOR ADVECTION SCHEMES");
        let maximum_number_of_iterations_for_advection_schemes_config = config
            .get(&maximum_number_of_iterations_for_advection_schemes_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: maximum_number_of_iterations_for_advection_schemes_key,
            })?;
        let maximum_number_of_iterations_for_advection_schemes =
            i64::try_from(maximum_number_of_iterations_for_advection_schemes_config)?;
        let number_of_corrections_of_distributive_schemes_key =
            String::from("NUMBER OF CORRECTIONS OF DISTRIBUTIVE SCHEMES");
        let number_of_corrections_of_distributive_schemes_config = config
            .get(&number_of_corrections_of_distributive_schemes_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: number_of_corrections_of_distributive_schemes_key,
            })?;
        let number_of_corrections_of_distributive_schemes =
            i64::try_from(number_of_corrections_of_distributive_schemes_config)?;
        let number_of_gauss_points_for_weak_characteristics_key =
            String::from("NUMBER OF GAUSS POINTS FOR WEAK CHARACTERISTICS");
        let number_of_gauss_points_for_weak_characteristics_config = config
            .get(&number_of_gauss_points_for_weak_characteristics_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: number_of_gauss_points_for_weak_characteristics_key,
            })?;
        let number_of_gauss_points_for_weak_characteristics =
            i64::try_from(number_of_gauss_points_for_weak_characteristics_config)?;
        let number_of_sub_iterations_for_non_linearities_key =
            String::from("NUMBER OF SUB-ITERATIONS FOR NON-LINEARITIES");
        let number_of_sub_iterations_for_non_linearities_config = config
            .get(&number_of_sub_iterations_for_non_linearities_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: number_of_sub_iterations_for_non_linearities_key,
            })?;
        let number_of_sub_iterations_for_non_linearities =
            i64::try_from(number_of_sub_iterations_for_non_linearities_config)?;
        let number_of_sub_steps_of_distributive_schemes_key =
            String::from("NUMBER OF SUB-STEPS OF DISTRIBUTIVE SCHEMES");
        let number_of_sub_steps_of_distributive_schemes_config = config
            .get(&number_of_sub_steps_of_distributive_schemes_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: number_of_sub_steps_of_distributive_schemes_key,
            })?;
        let number_of_sub_steps_of_distributive_schemes =
            i64::try_from(number_of_sub_steps_of_distributive_schemes_config)?;
        let option_for_characteristics_key = String::from("OPTION FOR CHARACTERISTICS");
        let option_for_characteristics_config = config.get(&option_for_characteristics_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: option_for_characteristics_key,
            },
        )?;
        let option_for_characteristics =
            OptionForCharacteristics::try_from(option_for_characteristics_config)?;
        let scheme_for_advection_of_velocities_key =
            String::from("SCHEME FOR ADVECTION OF VELOCITIES");
        let scheme_for_advection_of_velocities_config = config
            .get(&scheme_for_advection_of_velocities_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: scheme_for_advection_of_velocities_key,
            })?;
        let scheme_for_advection_of_velocities =
            SchemeForAdvectionOfVelocities::try_from(scheme_for_advection_of_velocities_config)?;
        let scheme_option_for_advection_of_velocities_key =
            String::from("SCHEME OPTION FOR ADVECTION OF VELOCITIES");
        let scheme_option_for_advection_of_velocities_config = config
            .get(&scheme_option_for_advection_of_velocities_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: scheme_option_for_advection_of_velocities_key,
            })?;
        let scheme_option_for_advection_of_velocities =
            i64::try_from(scheme_option_for_advection_of_velocities_config)?;
        let supg_option_key = String::from("SUPG OPTION");
        let supg_option_config =
            config
                .get(&supg_option_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: supg_option_key,
                })?;
        let supg_option = i64::try_from(supg_option_config)?;
        let treatment_of_fluxes_at_the_boundaries_key =
            String::from("TREATMENT OF FLUXES AT THE BOUNDARIES");
        let treatment_of_fluxes_at_the_boundaries_config = config
            .get(&treatment_of_fluxes_at_the_boundaries_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: treatment_of_fluxes_at_the_boundaries_key,
            })?;
        let treatment_of_fluxes_at_the_boundaries = TreatmentOfFluxesAtTheBoundaries::try_from(
            treatment_of_fluxes_at_the_boundaries_config,
        )?;
        let type_of_advection_key = String::from("TYPE OF ADVECTION");
        let type_of_advection_config =
            config
                .get(&type_of_advection_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: type_of_advection_key,
                })?;
        let type_of_advection = TypeOfAdvection::try_from(type_of_advection_config)?;

        Ok(Self {
            advection,
            advection_of_h,
            advection_of_u_and_v,
            free_surface_gradient_compatibility,
            mass_lumping_for_weak_characteristics,
            mass_lumping_on_h,
            mass_lumping_on_velocity,
            maximum_number_of_iterations_for_advection_schemes,
            number_of_corrections_of_distributive_schemes,
            number_of_gauss_points_for_weak_characteristics,
            number_of_sub_iterations_for_non_linearities,
            number_of_sub_steps_of_distributive_schemes,
            option_for_characteristics,
            scheme_for_advection_of_velocities,
            scheme_option_for_advection_of_velocities,
            supg_option,
            treatment_of_fluxes_at_the_boundaries,
            type_of_advection,
        })
    }
}
pub enum OptionForCharacteristics {
    /// "strong"
    Strong = 1,
    /// "weak"
    Weak = 2,
}

impl TryFrom<&ConfigValue> for OptionForCharacteristics {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(OptionForCharacteristics::Strong),
                2 => Ok(OptionForCharacteristics::Weak),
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

pub enum SchemeForAdvectionOfVelocities {
    /// "NO ADVECTION"
    NoAdvection = 0,
    /// "CHARACTERISTICS"
    Characteristics = 1,
    /// "EXPLICIT + SUPG"
    ExplicitPlusSupg = 2,
    /// "EXPLICIT LEO POSTMA"
    ExplicitLeoPostma = 3,
    /// "EXPLICIT + MURD SCHEME N"
    ExplicitPlusMurdSchemeN = 4,
    /// "EXPLICIT + MURD SCHEME PSI"
    ExplicitPlusMurdSchemePsi = 5,
    /// "N-SCHEME FOR TIDAL FLATS"
    NSchemeForTidalFlats = 13,
    /// "N-SCHEME FOR TIDAL FLATS"
    NSchemeForTidalFlats2 = 14,
    /// "ERIA SCHEME"
    EriaScheme = 15,
}

impl TryFrom<&ConfigValue> for SchemeForAdvectionOfVelocities {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(SchemeForAdvectionOfVelocities::NoAdvection),
                1 => Ok(SchemeForAdvectionOfVelocities::Characteristics),
                2 => Ok(SchemeForAdvectionOfVelocities::ExplicitPlusSupg),
                3 => Ok(SchemeForAdvectionOfVelocities::ExplicitLeoPostma),
                4 => Ok(SchemeForAdvectionOfVelocities::ExplicitPlusMurdSchemeN),
                5 => Ok(SchemeForAdvectionOfVelocities::ExplicitPlusMurdSchemePsi),
                13 => Ok(SchemeForAdvectionOfVelocities::NSchemeForTidalFlats),
                14 => Ok(SchemeForAdvectionOfVelocities::NSchemeForTidalFlats2),
                15 => Ok(SchemeForAdvectionOfVelocities::EriaScheme),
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

pub enum TreatmentOfFluxesAtTheBoundaries {
    /// "Priority to prescribed values"
    PriorityToPrescribedValues = 1,
    /// "Priority to fluxes"
    PriorityToFluxes = 2,
}

impl TryFrom<&ConfigValue> for TreatmentOfFluxesAtTheBoundaries {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(TreatmentOfFluxesAtTheBoundaries::PriorityToPrescribedValues),
                2 => Ok(TreatmentOfFluxesAtTheBoundaries::PriorityToFluxes),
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

pub enum TypeOfAdvection {
    /// "CHARACTERISTICS"
    Characteristics = 1,
    /// "SUPG"
    Supg = 2,
    /// "CONSERVATIVE N-SCHEME LP"
    ConservativeNSchemeLp = 3,
    /// "CONSERVATIVE N-SCHEME"
    ConservativeNScheme = 4,
    /// "CONSERVATIVE PSI-SCHEME"
    ConservativePsiScheme = 5,
    /// "EDGE-BASED N-SCHEME LP"
    EdgeBasedNSchemeLp = 13,
    /// "EDGE-BASED N-SCHEME"
    EdgeBasedNScheme = 14,
    /// "ERIA SCHEME"
    EriaScheme = 15,
}

impl TryFrom<&ConfigValue> for TypeOfAdvection {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(TypeOfAdvection::Characteristics),
                2 => Ok(TypeOfAdvection::Supg),
                3 => Ok(TypeOfAdvection::ConservativeNSchemeLp),
                4 => Ok(TypeOfAdvection::ConservativeNScheme),
                5 => Ok(TypeOfAdvection::ConservativePsiScheme),
                13 => Ok(TypeOfAdvection::EdgeBasedNSchemeLp),
                14 => Ok(TypeOfAdvection::EdgeBasedNScheme),
                15 => Ok(TypeOfAdvection::EriaScheme),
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
