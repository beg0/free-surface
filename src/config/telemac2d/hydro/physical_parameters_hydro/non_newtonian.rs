//! # Config entries for section Telemac2d / hydro / physical_parameters_hydro / non_newtonian
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

#[derive(Debug)]
pub struct NonNewtonian {
    pub bingham_option: i64,
    pub herschel_bulkley_power_law_index: f64,
    pub non_newtonian_fluid_density: f64,
    pub non_newtonian_laminar_resistance_parameter_k: f64,
    pub non_newtonian_model: i64,
    pub non_newtonian_pseudo_biphasic_model: bool,
    pub non_newtonian_viscosity: f64,
    pub non_newtonian_yield_stress: f64,
}

impl NonNewtonian {
    /// Create a NonNewtonian from a [casfile]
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
    /// let cfg = NonNewtonian::try_from_config(casfile).unwrap();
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
        let bingham_option_key = String::from("BINGHAM OPTION");
        let bingham_option = if let Some(bingham_option_config) = config.get(&bingham_option_key) {
            i64::try_from(bingham_option_config)?
        } else {
            1_i64
        };
        let herschel_bulkley_power_law_index_key = String::from("HERSCHEL-BULKLEY POWER-LAW INDEX");
        let herschel_bulkley_power_law_index =
            if let Some(herschel_bulkley_power_law_index_config) =
                config.get(&herschel_bulkley_power_law_index_key)
            {
                f64::try_from(herschel_bulkley_power_law_index_config)?
            } else {
                1_f64
            };
        let non_newtonian_fluid_density_key = String::from("NON-NEWTONIAN FLUID DENSITY");
        let non_newtonian_fluid_density = if let Some(non_newtonian_fluid_density_config) =
            config.get(&non_newtonian_fluid_density_key)
        {
            f64::try_from(non_newtonian_fluid_density_config)?
        } else {
            1000_f64
        };
        let non_newtonian_laminar_resistance_parameter_k_key =
            String::from("NON-NEWTONIAN LAMINAR RESISTANCE PARAMETER K");
        let non_newtonian_laminar_resistance_parameter_k =
            if let Some(non_newtonian_laminar_resistance_parameter_k_config) =
                config.get(&non_newtonian_laminar_resistance_parameter_k_key)
            {
                f64::try_from(non_newtonian_laminar_resistance_parameter_k_config)?
            } else {
                24_f64
            };
        let non_newtonian_model_key = String::from("NON-NEWTONIAN MODEL");
        let non_newtonian_model =
            if let Some(non_newtonian_model_config) = config.get(&non_newtonian_model_key) {
                i64::try_from(non_newtonian_model_config)?
            } else {
                0_i64
            };
        let non_newtonian_pseudo_biphasic_model_key =
            String::from("NON-NEWTONIAN PSEUDO-BIPHASIC MODEL");
        let non_newtonian_pseudo_biphasic_model =
            if let Some(non_newtonian_pseudo_biphasic_model_config) =
                config.get(&non_newtonian_pseudo_biphasic_model_key)
            {
                bool::try_from(non_newtonian_pseudo_biphasic_model_config)?
            } else {
                false
            };
        let non_newtonian_viscosity_key = String::from("NON-NEWTONIAN VISCOSITY");
        let non_newtonian_viscosity = if let Some(non_newtonian_viscosity_config) =
            config.get(&non_newtonian_viscosity_key)
        {
            f64::try_from(non_newtonian_viscosity_config)?
        } else {
            0_f64
        };
        let non_newtonian_yield_stress_key = String::from("NON-NEWTONIAN YIELD STRESS");
        let non_newtonian_yield_stress = if let Some(non_newtonian_yield_stress_config) =
            config.get(&non_newtonian_yield_stress_key)
        {
            f64::try_from(non_newtonian_yield_stress_config)?
        } else {
            0_f64
        };

        Ok(Self {
            bingham_option,
            herschel_bulkley_power_law_index,
            non_newtonian_fluid_density,
            non_newtonian_laminar_resistance_parameter_k,
            non_newtonian_model,
            non_newtonian_pseudo_biphasic_model,
            non_newtonian_viscosity,
            non_newtonian_yield_stress,
        })
    }
}
