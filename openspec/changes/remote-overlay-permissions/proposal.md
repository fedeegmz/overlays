# Proposal: Remote Overlay Permissions

## Intent
A paired phone can currently see and control every overlay and edit every non-file field. Operators need to limit the remote control to some overlays and, inside each, to some fields (e.g. a volunteer edits names but cannot touch colors). The restriction is global: every paired device gets the same permissions.

## Scope
### In Scope
- `overlay.json` gains a top-level `"remote": bool` (overlay available remotely: listed, show, hide, presets) and a per-field `"remote": bool` (field editable remotely). Both default to `false`.
- Server-side enforcement on every `/remote/api` read and write, including the state WebSocket and the snapshots returned by control endpoints.
- Desktop indicator of remote overlays and fields; phone empty state when nothing is remote; new error `remote.template_forbidden`.
- Bundled examples, `AGENTS.md` and `CHANGELOG.md` updated.

### Out of Scope
- Per-device permissions, roles.
- Editing permissions from the UI (they live in `overlay.json`).
- Read-only display of non-remote fields on the phone (they are hidden).
- Pushing catalog changes to connected phones immediately (they apply on the next request; phones see them on the next state change or reconnect).
- Restricting preset contents: a preset is applied whole, since presets are authored on the desktop.

## Capabilities
### Modified Capabilities
- `remote-control-api`: read endpoints return a remote view of the catalog and registry; control endpoints reject overlays that are not remote; field patches only touch remote fields.
- `remote-control-ui`: empty state when no overlay is remote; 403 shown as an action error.
- `overlay-catalog-browsing`: manifest carries `remote` flags; the desktop marks remote overlays and fields.

## Approach
Pure projection functions in the domain (`Manifest::remote_view`, `InstancesSnapshot::remote_view`), checks in `InstanceService` for remote sources (where the remote field filter already lives), projection in the HTTP layer for every response sent to the phone.

## Risks
- **Breaking**: after updating, the phone shows nothing until overlays are marked. Mitigated by the bundled examples, an explicit phone empty state and the changelog.
- The catalog is re-read per WS message; overlays dirs are small, and an unreadable catalog yields an empty view (fails closed).

## Rollback Plan
Revert the change. Older versions ignore the new keys in `overlay.json` (unknown keys are not rejected), so templates edited for this version keep working.
