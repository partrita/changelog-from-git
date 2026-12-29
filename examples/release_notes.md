## v1.2.0 — 2026-12-29

**12 commits · 2 contributors · 2 breaking changes** · range `v1.1.0`...`HEAD`

### ⚠️ Breaking Changes

- **cli**: rename --out to --output (`678dac2`) — the --out flag was removed; use --output instead.
- **config**: load settings from TOML (`c4f3fc0`) — config.yaml is no longer read; migrate settings to config.toml.

### ✨ Added

- **api**: add json output format (`d8f8232`)
- **parser**: support configurable commit types (`a089dcf`)

### ♻️ Changed

- **core**: extract commit model (`26a8ec3`)

### ⚡ Performance

- **xml**: speed up release note rendering (`6bab219`)

### 🐛 Fixed

- prevent crash on shallow clones (`1c4049b`)
- **cli**: return exit code 2 on missing repo (`32632ac`)

### 📝 Documentation

- **readme**: document lint exit codes (`3115838`)

### ✅ Tests

- add changelog fixtures (`3f6f332`)

### 🧹 Chores

- **deps**: bump dev tooling. (`0592d74`)

### 📦 Other Changes

- Badly formatted commit message (`e39f373`)

**Range**: `v1.1.0`...`HEAD`
