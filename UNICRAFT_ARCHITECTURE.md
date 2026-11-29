# UniCraft Architecture Specification

## Overview

UniCraft adopts a monolithic modular workspace architecture in Rust, uniting independent engineering applications (`SolidCraft`, `PCBCraft`, `FieldCraft`) into a single high-performance native binary (`unicraft`).

```
                                       [ UniCraft Executable (:unicraft) ]
                                       /                  |              \
                                      /                   |                \
                 [ SolidCraft (:solidcraft) ]  [ PCBCraft (:pcbcraft) ]  [ FieldCraft (:fieldcraft) ]
                                      \                    |               /
                                       \                   |             /
                                      [ Shared Foundation (:unicraft-shared) ]
```

## Core Modules

1. **Application Shell (`unicraft/src/app.rs`)**:

   - Manages global `eframe` lifecycle, theme propagation, top header bar, floating AI assistant window, and active workspace viewports.
   - Integrates Wgpu render state pipelines (`view_windows::prepare`, `view_windows::show`, `retain_view_pictures`) for GPU-accelerated 3D MCAD rendering.
2. **Shared Foundation (`unicraft-shared/`)**:

   - `WorkspaceType`: Enumeration of `SolidCraft`, `PcbCraft`, `FieldCraft`.
   - `UniCraftConfig`: Persistent TOML/JSON configuration store for user preferences, appearance, grid settings, typography, and active workspace state.
   - Vector branding icon primitives (`draw_workspace_icon`).
3. **Workspace Switcher & Lifecycle (`unicraft/src/navigation/`, `unicraft/src/workspace/`)**:

   - Active-first UI ordering: active app is expanded and placed first; inactive apps are compact icons.
   - Lazy initialization and lifecycle tracking (`NotInitialized`, `Ready`, `Active`).
4. **Central Settings Hierarchy (`unicraft/src/settings/`)**:

   - Tabbed dialog presenting global preferences alongside embedded native configurations for each engineering domain.
5. **Shared AI Engineering Assistant (`unicraft/src/assistant/`)**:

   - Floating resizable AI panel with session history and domain-specific adapters for MCAD, ECAD, and SIMS.
6. **Inter-App Data Bridge**:

   - Automatic STEP geometry and material extraction when transitioning solid bodies from SolidCraft to FieldCraft simulation.
