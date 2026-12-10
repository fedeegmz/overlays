# Tasks: Remote Overlay Permissions

Per-phase verification: `cd src-tauri && cargo test && cargo fmt --check --all && cargo clippy -- -D warnings`; `pnpm check && pnpm exec vue-tsc --noEmit && pnpm test`.

## 1. Domain
- [ ] 1.1 RED: serde defaults for `TemplateInfo.remote` / `OverlayField.remote`; `is_remote_editable`; `Manifest::remote_view` (templates, fields, folder ancestors); `InstancesSnapshot::remote_view` (instances, values, revision kept, missing template dropped).
- [ ] 1.2 RED: `fs_template_source` parses both flags, defaults to false.
- [ ] 1.3 GREEN: fields, helpers, warnings; fix struct literals in tests.
- [ ] 1.4 `DomainError::RemoteTemplateForbidden` + `CommandError` code `remote.template_forbidden`.

## 2. Application
- [ ] 2.1 RED: remote show/update/hide/apply_preset on non-remote template -> forbidden, unchanged; desktop unaffected; patch keeps only remote-editable keys; mixed group rejected without mutation.
- [ ] 2.2 GREEN in `InstanceService`.

## 3. HTTP
- [ ] 3.1 RED: `/templates`, `/state`, WS, presets, groups filtered; 403 on control; returned snapshots projected.
- [ ] 3.2 GREEN in `http/remote.rs`; `status_for` -> 403.

## 4. Frontend
- [ ] 4.1 `remote?: boolean` in `TemplateField`/`TemplateInfo`; `remote.template_forbidden` in `commandError.ts` + i18n es/en.
- [ ] 4.2 Phone empty-state text.
- [ ] 4.3 Desktop "Remote" indicator in the overlay detail; hint in Settings > Remote control.

## 5. Docs
- [ ] 5.1 Examples: `remote: true` on lower-third-basico, titulo-centrado, barra-progreso and their content fields; marco-camara stays non-remote.
- [ ] 5.2 `AGENTS.md` overlay template contract.
- [ ] 5.3 `CHANGELOG.md` `[Unreleased]`: Added + breaking Changed.
