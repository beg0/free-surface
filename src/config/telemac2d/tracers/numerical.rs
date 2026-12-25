//! # Config entries for section Telemac2d / tracers / numerical
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Numerical {
    pub advection_of_tracers: bool,
    pub coefficient_for_diffusion_of_tracers: f64,
    pub diffusion_of_tracers: bool,
    pub implicitation_coefficient_of_tracers: f64,
    pub mass_lumping_on_tracers: f64,
    pub option_for_the_diffusion_of_tracers: OptionForTheDiffusionOfTracers,
    pub scheme_for_advection_of_tracers: SchemeForAdvectionOfTracers,
    pub scheme_option_for_advection_of_tracers: i64,
}

impl Numerical {
    /// Create a Numerical from a [casfile]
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
    /// let cfg = Numerical::try_from_config(casfile).unwrap();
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
        let advection_of_tracers_key = String::from("ADVECTION OF TRACERS");
        let advection_of_tracers_config =
            config
                .get(&advection_of_tracers_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: advection_of_tracers_key,
                })?;
        let advection_of_tracers = bool::try_from(advection_of_tracers_config)?;
        let coefficient_for_diffusion_of_tracers_key =
            String::from("COEFFICIENT FOR DIFFUSION OF TRACERS");
        let coefficient_for_diffusion_of_tracers_config = config
            .get(&coefficient_for_diffusion_of_tracers_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: coefficient_for_diffusion_of_tracers_key,
            })?;
        let coefficient_for_diffusion_of_tracers =
            f64::try_from(coefficient_for_diffusion_of_tracers_config)?;
        let diffusion_of_tracers_key = String::from("DIFFUSION OF TRACERS");
        let diffusion_of_tracers_config =
            config
                .get(&diffusion_of_tracers_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: diffusion_of_tracers_key,
                })?;
        let diffusion_of_tracers = bool::try_from(diffusion_of_tracers_config)?;
        let implicitation_coefficient_of_tracers_key =
            String::from("IMPLICITATION COEFFICIENT OF TRACERS");
        let implicitation_coefficient_of_tracers_config = config
            .get(&implicitation_coefficient_of_tracers_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: implicitation_coefficient_of_tracers_key,
            })?;
        let implicitation_coefficient_of_tracers =
            f64::try_from(implicitation_coefficient_of_tracers_config)?;
        let mass_lumping_on_tracers_key = String::from("MASS-LUMPING ON TRACERS");
        let mass_lumping_on_tracers_config =
            config
                .get(&mass_lumping_on_tracers_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: mass_lumping_on_tracers_key,
                })?;
        let mass_lumping_on_tracers = f64::try_from(mass_lumping_on_tracers_config)?;
        let option_for_the_diffusion_of_tracers_key =
            String::from("OPTION FOR THE DIFFUSION OF TRACERS");
        let option_for_the_diffusion_of_tracers_config = config
            .get(&option_for_the_diffusion_of_tracers_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_for_the_diffusion_of_tracers_key,
            })?;
        let option_for_the_diffusion_of_tracers =
            OptionForTheDiffusionOfTracers::try_from(option_for_the_diffusion_of_tracers_config)?;
        let scheme_for_advection_of_tracers_key = String::from("SCHEME FOR ADVECTION OF TRACERS");
        let scheme_for_advection_of_tracers_config = config
            .get(&scheme_for_advection_of_tracers_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: scheme_for_advection_of_tracers_key,
            })?;
        let scheme_for_advection_of_tracers =
            SchemeForAdvectionOfTracers::try_from(scheme_for_advection_of_tracers_config)?;
        let scheme_option_for_advection_of_tracers_key =
            String::from("SCHEME OPTION FOR ADVECTION OF TRACERS");
        let scheme_option_for_advection_of_tracers_config = config
            .get(&scheme_option_for_advection_of_tracers_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: scheme_option_for_advection_of_tracers_key,
            })?;
        let scheme_option_for_advection_of_tracers =
            i64::try_from(scheme_option_for_advection_of_tracers_config)?;

        Ok(Self {
            advection_of_tracers,
            coefficient_for_diffusion_of_tracers,
            diffusion_of_tracers,
            implicitation_coefficient_of_tracers,
            mass_lumping_on_tracers,
            option_for_the_diffusion_of_tracers,
            scheme_for_advection_of_tracers,
            scheme_option_for_advection_of_tracers,
        })
    }
}
pub enum OptionForTheDiffusionOfTracers {
    /// "div( nu grad(T) )"
    DivNuGradT = 1,
    /// "1/h div ( h nu grad(T)"
    InverseOfhDivHNuGradT = 2,
}

impl TryFrom<&ConfigValue> for OptionForTheDiffusionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(OptionForTheDiffusionOfTracers::DivNuGradT),
                2 => Ok(OptionForTheDiffusionOfTracers::InverseOfhDivHNuGradT),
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

pub enum SchemeForAdvectionOfTracers {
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
    /// "LEO POSTMA FOR TIDAL FLATS"
    LeoPostmaForTidalFlats = 13,
    /// "N-SCHEME FOR TIDAL FLATS"
    NSchemeForTidalFlats = 14,
    /// "ERIA SCHEME FOR TIDAL FLATS"
    EriaSchemeForTidalFlats = 15,
}

impl TryFrom<&ConfigValue> for SchemeForAdvectionOfTracers {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                0 => Ok(SchemeForAdvectionOfTracers::NoAdvection),
                1 => Ok(SchemeForAdvectionOfTracers::Characteristics),
                2 => Ok(SchemeForAdvectionOfTracers::ExplicitPlusSupg),
                3 => Ok(SchemeForAdvectionOfTracers::ExplicitLeoPostma),
                4 => Ok(SchemeForAdvectionOfTracers::ExplicitPlusMurdSchemeN),
                5 => Ok(SchemeForAdvectionOfTracers::ExplicitPlusMurdSchemePsi),
                13 => Ok(SchemeForAdvectionOfTracers::LeoPostmaForTidalFlats),
                14 => Ok(SchemeForAdvectionOfTracers::NSchemeForTidalFlats),
                15 => Ok(SchemeForAdvectionOfTracers::EriaSchemeForTidalFlats),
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
