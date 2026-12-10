# Delta Spec: remote-control-api (modified capability)

## Purpose

Limit the remote surface to the overlays and fields that their `overlay.json` marks as remote. All other requirements of the existing spec remain in force unchanged.

## ADDED Requirements

### Requirement: Remote permissions from the manifest
An overlay MUST be available remotely only when its `overlay.json` sets top-level `"remote": true`. A field MUST be editable remotely only when its overlay is remote, the field sets `"remote": true`, and its type is not `file`. Both flags MUST default to `false`.

#### Scenario: Overlay without flag
- GIVEN an overlay whose `overlay.json` has no `remote` key
- WHEN a client requests template metadata or the instance list
- THEN that overlay and its instances are absent

#### Scenario: Remote overlay without remote fields
- GIVEN an overlay with `"remote": true` and no remote field
- WHEN a client shows or hides one of its instances
- THEN the action succeeds and the overlay receives the payload

### Requirement: Remote view of reads
Template metadata, the instance list, the state WebSocket messages and the snapshot returned by every control endpoint MUST include only remote overlays, only their remote-editable fields, and only the values of those fields. Folders MUST be listed only when they contain a remote overlay. Presets MUST be listed only for remote overlays, with their values reduced to remote-editable fields. Group presets MUST be listed only when every entry's overlay is remote.

#### Scenario: Hidden field value
- GIVEN a remote overlay whose field `color` is not remote
- WHEN a client receives a snapshot
- THEN the instance carries no `color` value

#### Scenario: Mixed group hidden
- GIVEN a group with one remote and one non-remote overlay
- WHEN a client lists groups
- THEN that group is absent

### Requirement: Remote control restricted to remote overlays
Show, update, hide and apply preset on an instance of a non-remote overlay, and starting a group with any non-remote or missing overlay, MUST be rejected with HTTP 403 and a `CommandError` with code `remote.template_forbidden`, leaving the registry unchanged.

#### Scenario: Hide non-remote instance
- GIVEN an instance of a non-remote overlay
- WHEN a client calls hide
- THEN the response is 403 `remote.template_forbidden` and the instance keeps its state

#### Scenario: Mixed group start
- WHEN a client starts a group with a non-remote overlay
- THEN the response is 403 and no instance is created or changed

## MODIFIED Requirements

### Requirement: File fields read-only
Update and show requests MUST only change remote-editable fields. Any other key in a remote patch (unknown, non-remote, or of file type) MUST be ignored, leaving its current value unchanged.
(Previously: only file-type and unknown keys were ignored.)

#### Scenario: Non-remote field in update
- GIVEN a remote overlay with non-remote field `color` = C
- WHEN a remote update includes a different `color`
- THEN the field remains C

#### Scenario: File field in update
- GIVEN an instance with a file field value F, even if the field is marked remote
- WHEN a remote update includes a different value for that field
- THEN the field remains F

### Requirement: Read endpoints
The API MUST expose: the list of live instances, template metadata needed to render field editors, per-template presets, and group presets, each restricted to the remote view defined in "Remote view of reads". Template metadata MUST keep the `Manifest` shape (`templates` with `folder`, `folders`). Responses MUST reflect the registry and catalog at request time.
(Previously: template metadata was the catalog `Manifest` unchanged.)

#### Scenario: Templates include folders
- WHEN a client requests template metadata
- THEN the response has `templates` (each with `folder`) and `folders`, limited to remote overlays and their folders
