# Delta Spec: overlay-catalog-browsing (modified capability)

## ADDED Requirements

### Requirement: Remote flags in the manifest
`overlay.json` MAY set a top-level boolean `remote` and a boolean `remote` per field; missing values MUST be read as `false` and the catalog MUST expose both on `TemplateInfo` and on each field. Fields marked remote in a non-remote overlay, and file fields marked remote, MUST be loaded but logged as ineffective.

#### Scenario: Flags parsed
- GIVEN `overlay.json` with `"remote": true` and one field with `"remote": true`
- WHEN the catalog is listed
- THEN the template has `remote: true`, that field `remote: true`, and the others `remote: false`

### Requirement: Remote indicator on the desktop
The overlay detail MUST mark a remote overlay and each of its remote-editable fields with a localized "Remote" indicator.

#### Scenario: Indicator shown
- GIVEN a remote overlay with one remote field
- WHEN the operator opens its detail
- THEN the overlay and that field show the indicator, and the other fields do not
