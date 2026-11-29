//! Cross-workspace event bus and notification messages.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application workspace identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkspaceType {
    SolidCraft,
    PcbCraft,
    FieldCraft,
}

impl WorkspaceType {
    pub const ALL: [WorkspaceType; 3] = [
        WorkspaceType::SolidCraft,
        WorkspaceType::PcbCraft,
        WorkspaceType::FieldCraft,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            WorkspaceType::SolidCraft => "SolidCraft",
            WorkspaceType::PcbCraft => "PCBCraft",
            WorkspaceType::FieldCraft => "FieldCraft",
        }
    }

    pub fn full_title(&self) -> &'static str {
        match self {
            WorkspaceType::SolidCraft => "MCAD — SolidCraft",
            WorkspaceType::PcbCraft => "ECAD — PCBCraft",
            WorkspaceType::FieldCraft => "SIMS — FieldCraft",
        }
    }

    pub fn subtitle(&self) -> &'static str {
        match self {
            WorkspaceType::SolidCraft => "3D Solid & Parametric Mechanical CAD",
            WorkspaceType::PcbCraft => "Schematics & Multi-layer PCB Layout",
            WorkspaceType::FieldCraft => "FEA, FEM & Multiphysics Simulation",
        }
    }
}

/// Events broadcast across UniCraft workspaces.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UniCraftEvent {
    WorkspaceSwitched {
        from: WorkspaceType,
        to: WorkspaceType,
    },
    SettingsUpdated,
    DocumentOpened {
        workspace: WorkspaceType,
        path: PathBuf,
    },
    AssistantCommand {
        target: WorkspaceType,
        command: String,
        payload_json: String,
    },
}
