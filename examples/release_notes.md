## v1.2.0 — 2026-12-29

**12 commits · 2 contributors · 2 breaking changes** · range `v1.1.0`...`HEAD`

### ⚠️ Breaking Changes

- **cli**: rename --out to --output (`fa70767`) — the --out flag was removed; use --output instead.
- **config**: load settings from TOML (`681c5e5`) — config.yaml is no longer read; migrate settings to config.toml.

### ✨ Added

- **api**: add json output format (`7f540ec`)
- **parser**: support configurable commit types (`9fa790c`)

### ♻️ Changed

- **core**: extract commit model (`25b0402`)

### ⚡ Performance

- **xml**: speed up release note rendering (`8f3e1d4`)

### 🐛 Fixed

- prevent crash on shallow clones (`21e4816`)
- **cli**: return exit code 2 on missing repo (`cf7a30b`)

### 📝 Documentation

- **readme**: document lint exit codes (`2fd35ef`)

### ✅ Tests

- add changelog fixtures (`075e904`)

### 🧹 Chores

- **deps**: bump dev tooling. (`52bb4ac`)

### 📦 Other Changes

- Badly formatted commit message (`43f20ac`)

**Range**: `v1.1.0`...`HEAD`
