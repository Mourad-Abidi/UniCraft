# UniCraft Shared AI Assistant Architecture

The Shared AI Engineering Assistant (`unicraft/src/assistant/`) provides unified conversational and autonomous tool capabilities across SolidCraft (MCAD), PCBCraft (ECAD), and FieldCraft (SIMS).

## Architecture

- **Session State (`SharedAssistantSession`)**: Maintains conversation history, user prompts, assistant replies, and active workspace context.
- **Floating UI Panel (`SharedAssistantPanel`)**: Implemented as a resizable floating `egui::Window` anchored to the top-right, allowing engineers to consult the assistant while interacting with active 3D models or schematics.
- **Domain Adapters (`assistant/adapters/`)**:
   - `solidcraft.rs`: MCAD queries, parametric modeling guidance, and feature suggestions.
   - `pcbcraft.rs`: ECAD routing, layer stackup, and schematic verification.
   - `fieldcraft.rs`: SIMS physics setup, thermal analysis, and mesh convergence advice.
- **Inter-App Tool Dispatch**: Capable of executing cross-domain queries and automating workflows across all three engineering suites.
