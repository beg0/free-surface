# Messages pour CliParseDiagnostic

cli-parse-diagnostic-read-file-failure = Impossible de lire le fichier : {$error}.
cli-parse-diagnostic-missing-fields = champs manquants : {$expected} champs attendus, {$got} trouvés
cli-parse-diagnostic-extra-fields = trop de champs : {$expected} champs attendus, {$got} trouvés ; les champs supplémentaires sont ignorés
cli-parse-diagnostic-value-parsing-error = valeur {$name} « {$value} » invalide : {$error}
cli-parse-diagnostic-boundary-type-parsing-error = type de limite {$name} « {$value} » invalide
cli-parse-diagnostic-unaligned-local-index = L'index local NBOR est { $got } alors qu'il devrait être égal au nombre d'entrées { $expected }
cli-parse-diagnostic-uv-prescription-discrepancy = Le type de bordure pour U ( « { $u_boundary_type } » ) ne correspond pas au type de bordure pour V ( « { $v_boundary_type } » )
