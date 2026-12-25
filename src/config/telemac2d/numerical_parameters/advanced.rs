//! # Config entries for section Telemac2d / numerical_parameters / advanced
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Advanced {
    pub convergence_study: bool,
    pub finite_volume_scheme_space_order: i64,
    pub finite_volume_scheme_time_order: i64,
    pub flux_limitor_for_h_plus_z: i64,
    pub flux_limitor_for_tracers: i64,
    pub flux_limitor_for_u_and_v: i64,
    pub matrix_storage: MatrixStorage,
    pub matrix_vector_product: i64,
    pub newmark_time_integration_coefficient: f64,
    pub option_of_the_hydrostatic_reconstruction: i64,
    pub refinement_levels: i64,
    pub type_of_boundary_condition_for_kinetic_scheme: i64,
    pub zero: f64,
}

impl Advanced {
    /// Create a Advanced from a [casfile]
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
    /// let cfg = Advanced::try_from_config(casfile).unwrap();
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
        let convergence_study_key = String::from("CONVERGENCE STUDY");
        let convergence_study_config =
            config
                .get(&convergence_study_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: convergence_study_key,
                })?;
        let convergence_study = bool::try_from(convergence_study_config)?;
        let finite_volume_scheme_space_order_key = String::from("FINITE VOLUME SCHEME SPACE ORDER");
        let finite_volume_scheme_space_order_config = config
            .get(&finite_volume_scheme_space_order_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: finite_volume_scheme_space_order_key,
            })?;
        let finite_volume_scheme_space_order =
            i64::try_from(finite_volume_scheme_space_order_config)?;
        let finite_volume_scheme_time_order_key = String::from("FINITE VOLUME SCHEME TIME ORDER");
        let finite_volume_scheme_time_order_config = config
            .get(&finite_volume_scheme_time_order_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: finite_volume_scheme_time_order_key,
            })?;
        let finite_volume_scheme_time_order =
            i64::try_from(finite_volume_scheme_time_order_config)?;
        let flux_limitor_for_h_plus_z_key = String::from("FLUX LIMITOR FOR H PLUS Z");
        let flux_limitor_for_h_plus_z_config =
            config
                .get(&flux_limitor_for_h_plus_z_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: flux_limitor_for_h_plus_z_key,
                })?;
        let flux_limitor_for_h_plus_z = i64::try_from(flux_limitor_for_h_plus_z_config)?;
        let flux_limitor_for_tracers_key = String::from("FLUX LIMITOR FOR TRACERS");
        let flux_limitor_for_tracers_config =
            config
                .get(&flux_limitor_for_tracers_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: flux_limitor_for_tracers_key,
                })?;
        let flux_limitor_for_tracers = i64::try_from(flux_limitor_for_tracers_config)?;
        let flux_limitor_for_u_and_v_key = String::from("FLUX LIMITOR FOR U AND V");
        let flux_limitor_for_u_and_v_config =
            config
                .get(&flux_limitor_for_u_and_v_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: flux_limitor_for_u_and_v_key,
                })?;
        let flux_limitor_for_u_and_v = i64::try_from(flux_limitor_for_u_and_v_config)?;
        let matrix_storage_key = String::from("MATRIX STORAGE");
        let matrix_storage_config =
            config
                .get(&matrix_storage_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: matrix_storage_key,
                })?;
        let matrix_storage = MatrixStorage::try_from(matrix_storage_config)?;
        let matrix_vector_product_key = String::from("MATRIX-VECTOR PRODUCT");
        let matrix_vector_product_config =
            config
                .get(&matrix_vector_product_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: matrix_vector_product_key,
                })?;
        let matrix_vector_product = i64::try_from(matrix_vector_product_config)?;
        let newmark_time_integration_coefficient_key =
            String::from("NEWMARK TIME INTEGRATION COEFFICIENT");
        let newmark_time_integration_coefficient_config = config
            .get(&newmark_time_integration_coefficient_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: newmark_time_integration_coefficient_key,
            })?;
        let newmark_time_integration_coefficient =
            f64::try_from(newmark_time_integration_coefficient_config)?;
        let option_of_the_hydrostatic_reconstruction_key =
            String::from("OPTION OF THE HYDROSTATIC RECONSTRUCTION");
        let option_of_the_hydrostatic_reconstruction_config = config
            .get(&option_of_the_hydrostatic_reconstruction_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: option_of_the_hydrostatic_reconstruction_key,
            })?;
        let option_of_the_hydrostatic_reconstruction =
            i64::try_from(option_of_the_hydrostatic_reconstruction_config)?;
        let refinement_levels_key = String::from("REFINEMENT LEVELS");
        let refinement_levels_config =
            config
                .get(&refinement_levels_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: refinement_levels_key,
                })?;
        let refinement_levels = i64::try_from(refinement_levels_config)?;
        let type_of_boundary_condition_for_kinetic_scheme_key =
            String::from("TYPE OF BOUNDARY CONDITION FOR KINETIC SCHEME");
        let type_of_boundary_condition_for_kinetic_scheme_config = config
            .get(&type_of_boundary_condition_for_kinetic_scheme_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: type_of_boundary_condition_for_kinetic_scheme_key,
            })?;
        let type_of_boundary_condition_for_kinetic_scheme =
            i64::try_from(type_of_boundary_condition_for_kinetic_scheme_config)?;
        let zero_key = String::from("ZERO");
        let zero_config = config
            .get(&zero_key)
            .ok_or(ConfigImportErrors::MissingValue { key: zero_key })?;
        let zero = f64::try_from(zero_config)?;

        Ok(Self {
            convergence_study,
            finite_volume_scheme_space_order,
            finite_volume_scheme_time_order,
            flux_limitor_for_h_plus_z,
            flux_limitor_for_tracers,
            flux_limitor_for_u_and_v,
            matrix_storage,
            matrix_vector_product,
            newmark_time_integration_coefficient,
            option_of_the_hydrostatic_reconstruction,
            refinement_levels,
            type_of_boundary_condition_for_kinetic_scheme,
            zero,
        })
    }
}
pub enum MatrixStorage {
    /// "classical EBE"
    ClassicalEbe = 1,
    /// "Edge-based storage"
    EdgeBasedStorage = 3,
}

impl TryFrom<&ConfigValue> for MatrixStorage {
    type Error = ConfigImportErrors;
    fn try_from(config: &ConfigValue) -> Result<Self, Self::Error> {
        match config {
            ConfigValue::Integer(value) => match value {
                1 => Ok(MatrixStorage::ClassicalEbe),
                3 => Ok(MatrixStorage::EdgeBasedStorage),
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
