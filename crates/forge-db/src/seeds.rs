//! Forge DB Seeds - Database seeding support

use std::collections::HashMap;

pub trait Seed: Send + Sync {
    fn name(&self) -> &str;
    fn run(&self) -> Result<(), String>;
}

pub struct SeedRunner {
    seeds: HashMap<String, Box<dyn Seed>>,
}

impl SeedRunner {
    pub fn new() -> Self {
        Self {
            seeds: HashMap::new(),
        }
    }

    pub fn register<S: Seed + 'static>(&mut self, seed: S) {
        self.seeds.insert(seed.name().to_string(), Box::new(seed));
    }

    pub fn run(&self, name: Option<&str>) -> Result<(), String> {
        match name {
            Some(name) => {
                if let Some(seed) = self.seeds.get(name) {
                    seed.run()
                } else {
                    Err(format!("Seed '{}' not found", name))
                }
            }
            None => {
                for seed in self.seeds.values() {
                    seed.run()?;
                }
                Ok(())
            }
        }
    }

    pub fn list(&self) -> Vec<&str> {
        self.seeds.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for SeedRunner {
    fn default() -> Self {
        Self::new()
    }
}

#[macro_export]
macro_rules! forge_seed {
    ($name:literal) => {
        pub struct Seed;

        impl $crate::migrate::Seed for Seed {
            fn name(&self) -> &str {
                $name
            }

            fn run(&self) -> Result<(), String> {
                // Implementation here
                Ok(())
            }
        }
    };
}
