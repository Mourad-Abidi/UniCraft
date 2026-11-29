# UniCraft Engineering Roadmap

## Milestone 1: Foundation & Workspace Unification [COMPLETED]
- [x] Establish root Cargo workspace linking all 3 engineering apps and `unicraft`.
- [x] Create `unicraft-shared` foundation crate for configuration, themes, grid, and workspace types.
- [x] Implement primary `unicraft` executable and `UniCraftApp` shell.

## Milestone 2: Navigation & Onboarding [COMPLETED]
- [x] Implement first-launch onboarding wizard.
- [x] Implement active-first top-right workspace switcher with brand icon glyphs.
- [x] Implement workspace lifecycle manager.

## Milestone 3: Central Settings & AI Assistant [COMPLETED]
- [x] Implement central UniCraft settings window with global and native app tabs.
- [x] Implement floating shared AI assistant panel with tool adapters for MCAD, ECAD, and SIMS.

## Milestone 4: GPU Acceleration & Inter-App Bridge [COMPLETED]
- [x] Integrate Wgpu viewport render state pipelines (`view_windows::prepare` / `show`) for SolidCraft 3D geometry.
- [x] Implement automatic solid body and material transfer bridge from SolidCraft to FieldCraft.
- [x] Verify compilation and execution stability across the unified workspace.
