use std::collections::HashMap;

pub trait Integration {
    fn name(&self) -> &str;
}

pub struct IntegrationRegistry {
    integrations: HashMap<String, Box<dyn Integration + Send + Sync>>,
}

impl IntegrationRegistry {
    pub fn new() -> Self {
        Self {
            integrations: HashMap::new(),
        }
    }

    pub fn register(&mut self, integration: Box<dyn Integration + Send + Sync>) {
        let name = integration.name().to_string();
        self.integrations.insert(name, integration);
    }

    pub fn get(&self, name: &str) -> Option<&(dyn Integration + Send + Sync)> {
        self.integrations.get(name).map(|i| i.as_ref())
    }
}

impl Default for IntegrationRegistry {
    fn default() -> Self {
        Self::new()
    }
}
