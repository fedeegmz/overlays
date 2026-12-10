# Delta Spec: remote-control-ui (modified capability)

## ADDED Requirements

### Requirement: Nothing remote
When the phone receives no remote instance, the empty state MUST explain that only overlays enabled for remote control appear, in Spanish and English.

#### Scenario: No remote overlay
- GIVEN no overlay sets `"remote": true`
- WHEN the phone opens the control view
- THEN it shows the localized "no overlays enabled for remote control" message

### Requirement: Forbidden action feedback
A `remote.template_forbidden` error MUST be shown as a localized action error.

#### Scenario: Permission removed mid-session
- GIVEN an overlay stops being remote while the phone still lists it
- WHEN the user taps hide
- THEN the phone shows the localized forbidden message
