//! maki-lua's integration tests, as one test binary.
//!
//! Every test binary links all of maki, so one per file cost a few hundred MB
//! of disk and a link step each. Each file here is a module instead; a test is
//! named `<file>::<test>`, and filters such as `cargo nextest run -p maki-lua
//! task_stop::` still pick a file's tests.

mod common;

mod background_move;
mod background_task;
mod bash_background;
mod batch_policy;
mod code_execution_policy;
mod events_slots;
mod output_capture;
mod plugin_host;
mod programmatic_output;
mod provider_plugin;
mod provider_replay;
mod real_plugins_restore;
mod session_move;
mod spec;
mod task_policy;
mod task_stop;
mod treesitter_compat;
mod uv_api;
