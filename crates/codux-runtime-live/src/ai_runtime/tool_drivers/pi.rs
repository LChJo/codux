use crate::ai_runtime::tool_driver::{
    AIRuntimeLifecycleHookFormat, AIRuntimeMemoryInjectionDriver, AIRuntimeToolDriver,
    AIRuntimeToolHookDriver, NO_SCREEN_PATTERNS,
};

// Pi and Joi share the native repeatable file-valued append prompt flag,
// but have distinct commands, configuration roots and session formats.
pub const PI: AIRuntimeToolDriver = AIRuntimeToolDriver {
    id: "pi",
    aliases: &["pi"],
    process_names: &["pi"],
    wrapper_bins: &["pi"],
    initial_prompt_args: &[],
    liveness_from_process: false,
    screen_starts_idle: false,
    screen_patterns: NO_SCREEN_PATTERNS,
    hook: AIRuntimeToolHookDriver::None,
    probe: None,
    resource_paths: None,
    memory_injection: AIRuntimeMemoryInjectionDriver::AppendSystemPromptFile,
    lifecycle_hook_format: AIRuntimeLifecycleHookFormat::None,
    lifecycle_hooks: &[],
    lifecycle_config: None,
};

pub const JOI: AIRuntimeToolDriver = AIRuntimeToolDriver {
    id: "joi",
    aliases: &["joi"],
    process_names: &["joi"],
    wrapper_bins: &["joi"],
    ..PI
};
