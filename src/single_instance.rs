use crate::platform::activate_existing_instance;

pub struct AppInstance {
    _guard: single_instance::SingleInstance,
}

impl AppInstance {
    pub fn acquire() -> Option<Self> {
        let guard = single_instance::SingleInstance::new("Global\\NetScope_v1_SingleInstance")
            .expect("mutex create failed");
        if !guard.is_single() {
            activate_existing_instance();
            return None;
        }
        Some(Self { _guard: guard })
    }
}
