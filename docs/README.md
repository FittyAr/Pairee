# Pairee — Documentation Index

Developer and design documentation for **Pairee**.  
User-facing help loaded in-app (F1) lives under [`help/`](../help/).

**Status legend**

| Badge | Meaning |
|-------|---------|
| **Implemented** | Matches current code on `master` |
| **Partial** | Code exists; gaps remain (see notes) |
| **Planned** | Design only or incomplete |
| **Historical** | Useful context; may lag the code |

---

## Improvement tracking

| Doc | Status | Notes |
|-----|--------|-------|
| [IMPROVEMENT_PLAN.md](./IMPROVEMENT_PLAN.md) | **Active** | Phases A–F closed (ES); the manual check in Windows Terminal, conhost and a Linux TTY is left |

---

## Product & process

| Doc | Status | Notes |
|-----|--------|-------|
| [CHANGELOG.md](./CHANGELOG.md) | Implemented | Releases |
| [UNRELEASED.md](./UNRELEASED.md) | Implemented | What the next release will bring |
| [PRIVACY.md](./PRIVACY.md) | Implemented | EN and ES in one file |
| [THREAT_MODEL.md](./THREAT_MODEL.md) | Implemented | Plugins, saved connections, updates, elevated helper |
| [i18n.md](./i18n.md) | Implemented | How to add a language; `scripts/check_translations.py` in lint and CI |
| [winget-submission-guide.md](./winget-submission-guide.md) | Implemented | The first pull request waits for a moderator |

---

## Technical design

| Doc | Status | Notes |
|-----|--------|-------|
| [technical/architecture_en.md](./technical/architecture_en.md) | Implemented | Main loop, modules, transfer engine, updates |
| [technical/architecture_es.md](./technical/architecture_es.md) | Implemented | Same as EN |
| [technical/transfer-engine-design.md](./technical/transfer-engine-design.md) | Historical | Original design (ES); the engine is in `src/fs/transfer/` and the only path |
| [technical/plugin-system-design.md](./technical/plugin-system-design.md) | Implemented | Reference; the code wins where they differ |
| [technical/plugin-system-design-es.md](./technical/plugin-system-design-es.md) | Implemented | Same as EN |
| [technical/plugin-roadmap.md](./technical/plugin-roadmap.md) | Historical | G1–G14 done except more events (G10); what is open is at the top |
| [technical/plugin-registry-spec.md](./technical/plugin-registry-spec.md) | Implemented | Layout, signatures, CLI |
| [plugin-dev-guide.md](./plugin-dev-guide.md) | Implemented | How to write and submit a plugin |
| [plugin-dev-guide-es.md](./plugin-dev-guide-es.md) | Implemented | Same as EN |
| [api/lua/README.md](./api/lua/README.md) | Implemented | Lua API semver **1.3.0** |
| [api/lua/v1.md](./api/lua/v1.md) | Implemented | Stable inventory of v1 |
| [technical/installer_guide.md](./technical/installer_guide.md) | Implemented | |
| [technical/microsoft-store-publishing.md](./technical/microsoft-store-publishing.md) | Implemented | 0.15.0 and 0.16.0 submitted by hand; automatic submission active from the next release |
| [technical/store-listing.md](./technical/store-listing.md) | Implemented | Text of the Store page (EN/ES) |
| [technical/keybindings-presets-plan.md](./technical/keybindings-presets-plan.md) | Historical | Presets, shortcuts dialog and plugin keys (ES) |
| [technical/mouse-support-plan.md](./technical/mouse-support-plan.md) | Historical | Mouse support plan (ES) |
| [technical/settings-audit.md](./technical/settings-audit.md) | Historical | Settings fields vs. runtime use |
| [technical/duplication-report.md](./technical/duplication-report.md) | Historical | How duplication is measured; what is left |
| [technical/audit-2026-10.md](./technical/audit-2026-10.md) | Historical | Full audit of 0.10.0 and its progress (ES) |

---

## In-app help (`help/`)

| Topic | English | Español |
|-------|---------|---------|
| Features | [help/en/features.md](../help/en/features.md) | [help/es/features.md](../help/es/features.md) |
| User guide | [help/en/user_guide.md](../help/en/user_guide.md) | [help/es/user_guide.md](../help/es/user_guide.md) |
| Keyboard | [help/en/keyboard_shortcuts.md](../help/en/keyboard_shortcuts.md) | [help/es/keyboard_shortcuts.md](../help/es/keyboard_shortcuts.md) |
| Plugins | [help/en/plugins.md](../help/en/plugins.md) | [help/es/plugins.md](../help/es/plugins.md) |
| Git | [help/en/git_integration.md](../help/en/git_integration.md) | [help/es/git_integration.md](../help/es/git_integration.md) |
| SSH/SFTP | [help/en/ssh_sftp.md](../help/en/ssh_sftp.md) | [help/es/ssh_sftp.md](../help/es/ssh_sftp.md) |
| Configuration | [help/en/configuration_details.md](../help/en/configuration_details.md) | [help/es/configuration_details.md](../help/es/configuration_details.md) |
| Coming from another program | [help/en/coming_from.md](../help/en/coming_from.md) | [help/es/coming_from.md](../help/es/coming_from.md) |
| Keys per preset | `help/en/keymap_<preset>.md` (norton, standard, neovim, yazi, vi) | `help/es/keymap_<preset>.md` |

---

## Contributing

See [CONTRIBUTING.md](../CONTRIBUTING.md) and [`.agents/AGENTS.md`](../.agents/AGENTS.md) for architecture rules (SRP, no god files, decoupled state).
