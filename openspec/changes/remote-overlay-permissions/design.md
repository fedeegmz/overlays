# Design: Remote Overlay Permissions

## Technical Approach

### Manifest
- `OverlayMeta.remote: bool` (`#[serde(default)]`) becomes `TemplateInfo.remote`; `OverlayField.remote: bool` (`#[serde(default)]`). Both always serialized.
- Load-time warnings (`eprintln!`, like other validations): remote fields inside a non-remote overlay are ignored; a `file` field marked remote stays read-only. The flags are kept as written; the rules are applied by the domain helpers.

### Domain helpers (`domain/template.rs`, `domain/instance.rs`)
- `OverlayField::is_remote_editable()` = `remote && field_type != "file"`.
- `TemplateInfo::remote_view() -> Option<TemplateInfo>`: `None` when not remote; otherwise only remote-editable fields.
- `Manifest::remote_view()`: remote templates (projected) and only the folders that are ancestors of a remote template, so folder names of hidden overlays do not leak.
- `InstancesSnapshot::remote_view(&Manifest)`: keeps instances whose template is remote, and in each only the values of remote-editable fields. `revision` and `source` unchanged, so the phone revision guard keeps working. An instance whose template disappeared from the catalog is dropped (fail closed).

### Enforcement (`InstanceService`, only `SourceKind::Remote`)
- `show_with`, `update_with`, `hide`, `apply_preset`: template not remote -> `DomainError::RemoteTemplateForbidden { template }`, nothing changes. `hide` now reads the manifest strictly for remote sources only (desktop hide still works with an unreadable catalog).
- Patch filter: `is_remote_editable()` replaces "declared and not file".
- `start_group`: any entry whose template is missing or not remote -> whole group rejected with `RemoteTemplateForbidden`, before any mutation.

### HTTP (`infrastructure/http/remote.rs`)
- `/templates` -> `manifest.remote_view()`.
- `/state`, WS initial and change messages, and the snapshots returned by show/update/hide/preset/group -> `snapshot.remote_view(&manifest)`.
- `/presets` -> presets of remote templates, `fields` reduced to remote-editable keys.
- `/groups` -> groups whose entries are all remote templates.
- `RemoteTemplateForbidden` -> `403`, code `remote.template_forbidden`.

## Decisions
| Decision | Choice | Why |
|---|---|---|
| Where permissions live | `overlay.json` | Chosen by the user; travels with the template |
| Overlay access | explicit top-level `remote` | Allows show/hide-only overlays without remote fields |
| Non-remote fields on phone | hidden | No data leak, no read-only editor mode needed |
| Presets | applied whole | Desktop-authored content |
| Mixed groups | rejected entirely | A group start must not partially bypass permissions |
| Error code | 403 `remote.template_forbidden` | Clear UX if permissions change mid-session |

## Testing Strategy
- Domain unit tests for the helpers and serde defaults.
- `fs_template_source` tests for parsing the flags.
- `InstanceService` tests for remote vs desktop sources.
- HTTP oneshot + tungstenite tests using the bundled examples (`marco-camara` stays non-remote as fixture).
- Frontend: vitest for the session empty-state flag if logic changes; Biome + vue-tsc gate.
