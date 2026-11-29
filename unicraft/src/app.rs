//! Main UniCraft application shell and eframe integration.

use crate::{
    assistant::SharedAssistantPanel, navigation::TopRightSwitcher, onboarding::OnboardingModal,
    settings::SettingsModal, workspace::WorkspaceLifecycleManager,
};
use egui::{Context, Ui};
use fieldcraft_ui_egui::ModelApp;
use pcbcraft_app::PcbApp;
use solidcraft_engine::Session as SolidSession;
use solidcraft_ui_egui::{Services as SolidServices, SolveApp};
use solidcraft_ui_kit::icons::{IconExtension, IconSet};
use std::sync::OnceLock;
use unicraft_shared::{apply_theme, UniCraftConfig, WorkspaceType};

pub fn install_unified_icons() {
    let host_painted = (
        "pcbcraft-host-painted",
        "flat",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\"></svg>",
    );

    static UNIFIED_MASTERS: OnceLock<Vec<(&'static str, &'static str, &'static str)>> = OnceLock::new();
    let masters_ref: &'static [(&'static str, &'static str, &'static str)] = UNIFIED_MASTERS.get_or_init(|| {
        let mut masters = Vec::with_capacity(fieldcraft_ui_egui::icons::MASTERS.len() + 1);
        masters.extend_from_slice(fieldcraft_ui_egui::icons::MASTERS);
        masters.push(host_painted);
        masters
    });

    static UNIFIED_SET: OnceLock<IconSet> = OnceLock::new();
    let set = UNIFIED_SET.get_or_init(|| {
        IconSet::extended(
            solidcraft_look::icons::DATA,
            IconExtension {
                masters: masters_ref,
                aliases: fieldcraft_ui_egui::icons::ALIASES,
                icon_accents: &[],
            },
        )
    });

    solidcraft_ui_kit::icons::install(set);
}

pub struct UniCraftApp {
    pub config: UniCraftConfig,
    pub lifecycle: WorkspaceLifecycleManager,
    pub switcher: TopRightSwitcher,
    pub onboarding: OnboardingModal,
    pub settings: SettingsModal,
    pub assistant: SharedAssistantPanel,

    pub solidcraft: Option<SolveApp>,
    pub pcbcraft: Option<PcbApp>,
    pub fieldcraft: Option<ModelApp>,
}

impl UniCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = UniCraftConfig::load();
        let lifecycle = WorkspaceLifecycleManager::new(&config);

        let solidcraft = if config.solidcraft_enabled && config.load_on_startup.get("SolidCraft").copied().unwrap_or(true) {
            Some(create_solidcraft_app(cc.wgpu_render_state.as_ref()))
        } else {
            None
        };

        let pcbcraft = if config.pcbcraft_enabled && config.load_on_startup.get("PCBCraft").copied().unwrap_or(true) {
            Some(PcbApp::new(cc))
        } else {
            None
        };

        let fieldcraft = if config.fieldcraft_enabled && config.load_on_startup.get("FieldCraft").copied().unwrap_or(true) {
            Some(ModelApp::new(fieldcraft_engine::Session::default()))
        } else {
            None
        };

        Self {
            config: config.clone(),
            lifecycle,
            switcher: TopRightSwitcher::new(),
            onboarding: OnboardingModal::new(&config),
            settings: SettingsModal::new(),
            assistant: SharedAssistantPanel::new(),
            solidcraft,
            pcbcraft,
            fieldcraft,
        }
    }

    pub fn ensure_workspace_initialized(&mut self, _ctx: &Context, ws: WorkspaceType) {
        match ws {
            WorkspaceType::SolidCraft => {
                if self.solidcraft.is_none() {
                    self.solidcraft = Some(create_solidcraft_app(None));
                }
            }
            WorkspaceType::PcbCraft => {}
            WorkspaceType::FieldCraft => {
                if self.fieldcraft.is_none() {
                    self.fieldcraft = Some(ModelApp::new(fieldcraft_engine::Session::default()));
                }
            }
        }
        self.lifecycle.mark_ready(ws);
    }
}

impl eframe::App for UniCraftApp {
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        apply_text(ctx, &self.config.appearance);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        apply_theme(&ctx, &self.config.appearance);

        if self.onboarding.open {
            if let Some(new_ws) = self.onboarding.ui(&ctx, &mut self.config) {
                self.lifecycle.switch_to(new_ws);
                self.ensure_workspace_initialized(&ctx, new_ws);
            }
        }

        let active_ws = self.lifecycle.active_workspace();

        if self.settings.open {
            self.settings.ui(&ctx, &mut self.config);
        }

        // Floating Shared AI Assistant window if open
        self.assistant.ui(&ctx, active_ws);

        let mut pending_switch = None;

        // Central Active Workspace Viewport taking 100% of remaining space
        match active_ws {
            WorkspaceType::SolidCraft => {
                if let Some(solve) = &mut self.solidcraft {
                    solve.embed_editor = true;
                    solve.home.open = false;
                    if solve.viewport.gpu.is_none() {
                        if let Some(rs) = frame.wgpu_render_state() {
                            init_solidcraft_gpu(solve, rs);
                        }
                    }
                    let _language = solve.prepare_text(&ctx);
                    solve.logic(&ctx);
                    solidcraft_ui_egui::view_windows::prepare(solve, &ctx);
                    solve.ui(ui);
                    if let Some(target) = solve.requested_workspace_switch.take() {
                        pending_switch = Some(target);
                    }
                    solidcraft_ui_egui::view_windows::show(solve, &ctx, frame.wgpu_render_state());
                    solve.retain_view_pictures(frame.wgpu_render_state());
                    ctx.request_repaint();
                } else {
                    ui.centered_and_justified(|ui| {
                        ui.heading("Initializing SolidCraft MCAD Workspace...");
                    });
                }
            }
            WorkspaceType::PcbCraft => {
                if let Some(pcb) = &mut self.pcbcraft {
                    pcb.ui(ui, frame);
                    if let Some(target) = pcb.requested_workspace_switch.take() {
                        pending_switch = Some(target);
                    }
                } else {
                    ui.centered_and_justified(|ui| {
                        ui.heading("PCBCraft ECAD Workspace Ready");
                    });
                }
            }
            WorkspaceType::FieldCraft => {
                if let Some(model) = &mut self.fieldcraft {
                    model.logic(&ctx);
                    model.ui(ui);
                    let title = format!("{} — FieldCraft", model.model_name());
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
                    if let Some(target) = model.requested_workspace_switch.take() {
                        pending_switch = Some(target);
                    }
                } else {
                    ui.centered_and_justified(|ui| {
                        ui.heading("Initializing FieldCraft SIMS Workspace...");
                    });
                }
            }
        }

        if let Some(target_ws) = pending_switch {
            self.lifecycle.switch_to(target_ws);
            self.ensure_workspace_initialized(&ctx, target_ws);
            self.config.active_workspace = target_ws;
            let _ = self.config.save();
        }
    }
}

fn create_solidcraft_app(rs: Option<&eframe::egui_wgpu::RenderState>) -> SolveApp {
    let mut solve = SolveApp::new(SolidSession::default(), SolidServices::default());
    solve.embed_editor = true;
    solve.home.open = false;
    if let Some(rs) = rs {
        init_solidcraft_gpu(&mut solve, rs);
    }
    solve
}

fn init_solidcraft_gpu(solve: &mut SolveApp, rs: &eframe::egui_wgpu::RenderState) {
    if solve.viewport.gpu.is_none() {
        solidcraft_ui_egui::gpu::watch_window(rs, 1);
        solidcraft_ui_egui::gpu::install_picture_renderer(rs);
        let backend = rs.adapter.get_info().backend;
        let float_depth = rs.device.features().contains(eframe::wgpu::Features::DEPTH32FLOAT_STENCIL8);
        let depth_bits = if float_depth { 32 } else { 24 };
        let depth = eframe::egui_wgpu::depth_format_from_bits(depth_bits, 0);
        let supported = solidcraft_ui_egui::gpu::supported_msaa_samples(&rs.adapter, &rs.device, rs.target_format, depth);
        let requested = solidcraft_ui_egui::gpu::scene_samples(backend, solve.preferences.msaa, &supported);
        solve.set_wgpu_split(rs, depth_bits, 0, requested);
        solve.msaa_supported = solidcraft_ui_egui::gpu::scene_sample_choices(backend, supported);
    }
}

fn apply_text(_ctx: &Context, _appearance: &unicraft_shared::AppearanceConfig) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solidcraft_app_integration_flags() {
        let app = create_solidcraft_app(None);
        assert!(app.embed_editor, "embed_editor must be enabled for UniCraft integration");
        assert!(!app.home.open, "home.open must be false so the CAD workspace is active");
    }
}
