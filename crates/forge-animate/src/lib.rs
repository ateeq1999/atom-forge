//! Forge Animate - Animation system for Atom Forge
//! Transitions, keyframes, and interpolations

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct Animation;

impl Animation {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationDefinition {
    pub name: String,
    pub keyframes: Vec<Keyframe>,
    pub duration: u32,
    pub easing: Easing,
    pub repeat: Repeat,
    pub direction: AnimationDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keyframe {
    pub t: f32,
    pub transforms: Vec<Transform>,
    pub opacity: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Transform {
    Rotate(f32),
    Scale(f32, f32),
    Translate(f32, f32),
    Skew(f32, f32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keyframes {
    name: String,
    keyframes: Vec<Keyframe>,
    duration: u32,
    easing: Easing,
    repeat: Repeat,
    direction: AnimationDirection,
}

impl Keyframes {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            keyframes: Vec::new(),
            duration: 1000,
            easing: Easing::Linear,
            repeat: Repeat::Times(1),
            direction: AnimationDirection::Normal,
        }
    }

    pub fn named(name: &str) -> Self {
        Self {
            name: name.to_string(),
            ..Self::new()
        }
    }

    pub fn at(mut self, t: f32, f: impl Fn(&mut KeyframeBuilder)) -> Self {
        let mut builder = KeyframeBuilder::new();
        f(&mut builder);

        self.keyframes.push(Keyframe {
            t,
            transforms: builder.transforms,
            opacity: builder.opacity,
        });

        self
    }

    pub fn duration(mut self, duration: u32) -> Self {
        self.duration = duration;
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    pub fn repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    pub fn direction(mut self, direction: AnimationDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn build(self) -> AnimationDefinition {
        AnimationDefinition {
            name: self.name,
            keyframes: self.keyframes,
            duration: self.duration,
            easing: self.easing,
            repeat: self.repeat,
            direction: self.direction,
        }
    }
}

pub struct KeyframeBuilder {
    transforms: Vec<Transform>,
    opacity: Option<f32>,
}

impl KeyframeBuilder {
    fn new() -> Self {
        Self {
            transforms: Vec::new(),
            opacity: None,
        }
    }

    pub fn rotate(&mut self, degrees: f32) {
        self.transforms.push(Transform::Rotate(degrees));
    }

    pub fn scale(&mut self, x: f32, y: f32) {
        self.transforms.push(Transform::Scale(x, y));
    }

    pub fn translate(&mut self, x: f32, y: f32) {
        self.transforms.push(Transform::Translate(x, y));
    }

    pub fn skew(&mut self, x: f32, y: f32) {
        self.transforms.push(Transform::Skew(x, y));
    }

    pub fn opacity(&mut self, value: f32) {
        self.opacity = Some(value);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Easing {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    Spring {
        mass: f32,
        stiffness: f32,
        damping: f32,
    },
}

impl Default for Easing {
    fn default() -> Self {
        Easing::Linear
    }
}

impl Easing {
    pub fn calculate(&self, t: f32) -> f32 {
        match self {
            Easing::Linear => t,
            Easing::EaseIn => t * t,
            Easing::EaseOut => t * (2.0 - t),
            Easing::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    -1.0 + (4.0 - 2.0 * t) * t
                }
            }
            Easing::EaseInQuad => t * t,
            Easing::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Easing::EaseInCubic => t * t * t,
            Easing::EaseOutCubic => 1.0 - (1.0 - t).powi(3),
            Easing::EaseInOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Easing::Spring {
                mass,
                stiffness,
                damping,
            } => {
                let omega = (stiffness / mass).sqrt();
                let zeta = damping / (2.0 * (mass * stiffness).sqrt());

                if zeta < 1.0 {
                    let omega_d = omega * (1.0 - zeta * zeta).sqrt();
                    1.0 - (-zeta * omega * t).exp()
                        * ((zeta * omega / omega_d).sin() * t.cos() + omega_d * t.sin()).cos()
                } else {
                    1.0 - (1.0 + omega * t).exp() * (1.0 + omega * t)
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Repeat {
    Infinite,
    Times(u32),
}

impl Default for Repeat {
    fn default() -> Self {
        Repeat::Times(1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum AnimationDirection {
    Normal,
    Reverse,
    Alternate,
    AlternateReverse,
}

impl Default for AnimationDirection {
    fn default() -> Self {
        AnimationDirection::Normal
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transition {
    pub enter: String,
    pub exit: String,
    pub duration: u32,
    pub easing: Easing,
    pub delay: u32,
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            enter: "fade-in".to_string(),
            exit: "fade-out".to_string(),
            duration: 200,
            easing: Easing::EaseOut,
            delay: 0,
        }
    }
}

pub struct AnimationRuntime {
    animations: HashMap<String, AnimationDefinition>,
    active_animations: Vec<ActiveAnimation>,
}

#[derive(Debug, Clone)]
pub struct ActiveAnimation {
    pub id: String,
    pub definition: AnimationDefinition,
    pub start_time: std::time::Instant,
    pub state: AnimationState,
}

#[derive(Debug, Clone)]
pub enum AnimationState {
    Playing,
    Paused,
    Completed,
}

impl AnimationRuntime {
    pub fn new() -> Self {
        Self {
            animations: HashMap::new(),
            active_animations: Vec::new(),
        }
    }

    pub fn register(&mut self, definition: AnimationDefinition) {
        self.animations.insert(definition.name.clone(), definition);
    }

    pub fn play(&mut self, name: &str) -> Option<&ActiveAnimation> {
        if let Some(def) = self.animations.get(name) {
            let active = ActiveAnimation {
                id: uuid::Uuid::new_v4().to_string(),
                definition: def.clone(),
                start_time: std::time::Instant::now(),
                state: AnimationState::Playing,
            };
            self.active_animations.push(active);
            self.active_animations.last()
        } else {
            None
        }
    }

    pub fn pause(&mut self, id: &str) {
        if let Some(anim) = self.active_animations.iter_mut().find(|a| a.id == id) {
            anim.state = AnimationState::Paused;
        }
    }

    pub fn resume(&mut self, id: &str) {
        if let Some(anim) = self.active_animations.iter_mut().find(|a| a.id == id) {
            anim.state = AnimationState::Playing;
        }
    }

    pub fn stop(&mut self, id: &str) {
        self.active_animations.retain(|a| a.id != id);
    }

    pub fn tick(&mut self) -> Vec<AnimationFrame> {
        let mut frames = Vec::new();

        for anim in &self.active_animations {
            if matches!(anim.state, AnimationState::Playing) {
                let elapsed = anim.start_time.elapsed().as_millis() as f32;
                let duration = anim.definition.duration as f32;
                let progress = (elapsed / duration).min(1.0);

                let eased_progress = anim.definition.easing.calculate(progress);

                frames.push(AnimationFrame {
                    id: anim.id.clone(),
                    progress: eased_progress,
                    transforms: self
                        .interpolate_keyframes(&anim.definition.keyframes, eased_progress),
                });
            }
        }

        self.active_animations.retain(|a| {
            let elapsed = a.start_time.elapsed().as_millis() as f32;
            let duration = a.definition.duration as f32;
            elapsed < duration
        });

        frames
    }

    fn interpolate_keyframes(&self, keyframes: &[Keyframe], t: f32) -> Vec<Transform> {
        if keyframes.is_empty() {
            return Vec::new();
        }

        if keyframes.len() == 1 {
            return keyframes[0].transforms.clone();
        }

        let mut before = &keyframes[0];
        let mut after = &keyframes[keyframes.len() - 1];

        for i in 0..keyframes.len() - 1 {
            if keyframes[i].t <= t && t <= keyframes[i + 1].t {
                before = &keyframes[i];
                after = &keyframes[i + 1];
                break;
            }
        }

        let segment_t = if after.t == before.t {
            0.0
        } else {
            (t - before.t) / (after.t - before.t)
        };

        before.transforms.clone()
    }
}

impl Default for AnimationRuntime {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct AnimationFrame {
    pub id: String,
    pub progress: f32,
    pub transforms: Vec<Transform>,
}

pub struct Interpolator;

impl Interpolator {
    pub fn f32(from: f32, to: f32, t: f32) -> f32 {
        from + (to - from) * t
    }

    pub fn vec2(from: (f32, f32), to: (f32, f32), t: f32) -> (f32, f32) {
        (Self::f32(from.0, to.0, t), Self::f32(from.1, to.1, t))
    }

    pub fn color(from: (u8, u8, u8, u8), to: (u8, u8, u8, u8), t: f32) -> (u8, u8, u8, u8) {
        (
            Self::f32(from.0 as f32, to.0 as f32, t) as u8,
            Self::f32(from.1 as f32, to.1 as f32, t) as u8,
            Self::f32(from.2 as f32, to.2 as f32, t) as u8,
            Self::f32(from.3 as f32, to.3 as f32, t) as u8,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_easing_linear() {
        assert_eq!(Easing::Linear.calculate(0.0), 0.0);
        assert_eq!(Easing::Linear.calculate(0.5), 0.5);
        assert_eq!(Easing::Linear.calculate(1.0), 1.0);
    }

    #[test]
    fn test_easing_ease_in() {
        assert!(Easing::EaseIn.calculate(0.5) < 0.5);
    }

    #[test]
    fn test_easing_ease_out() {
        assert!(Easing::EaseOut.calculate(0.5) > 0.5);
    }

    #[test]
    fn test_interpolator_f32() {
        assert_eq!(Interpolator::f32(0.0, 100.0, 0.5), 50.0);
        assert_eq!(Interpolator::f32(0.0, 100.0, 0.0), 0.0);
        assert_eq!(Interpolator::f32(0.0, 100.0, 1.0), 100.0);
    }

    #[test]
    fn test_interpolator_vec2() {
        let result = Interpolator::vec2((0.0, 0.0), (100.0, 200.0), 0.5);
        assert_eq!(result, (50.0, 100.0));
    }

    #[test]
    fn test_animation_runtime_creation() {
        let runtime = AnimationRuntime::new();
        assert!(runtime.animations.is_empty());
    }

    #[test]
    fn test_keyframes_builder() {
        let keyframes = Keyframes::named("test").duration(1000).build();

        assert_eq!(keyframes.name, "test");
        assert_eq!(keyframes.duration, 1000);
    }
}
