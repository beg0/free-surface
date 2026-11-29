# Messages for CliParseDiagnostic

cli-parse-diagnostic-read-file-failure = Can't read file: {$error}.
cli-parse-diagnostic-missing-fields = missing fields: expected {$expected} fields, found {$got}
cli-parse-diagnostic-extra-fields = too many fields: expected {$expected} fields, found {$got}, extra fields are ignored
cli-parse-diagnostic-value-parsing-error = invalid {$name} value '{$value}': {$error}
cli-parse-diagnostic-boundary-type-parsing-error = invalid {$name} boundary type '{$value}'
cli-parse-diagnostic-unaligned-local-index = Got { $got } for the local index NBOR, while expecting to be equal to number of entry { $expected }
cli-parse-diagnostic-uv-prescription-discrepancy = Boundary type for U ( '{ $u_boundary_type }' ) does not match Boundary type for V ( '{ $v_boundary_type }' )
