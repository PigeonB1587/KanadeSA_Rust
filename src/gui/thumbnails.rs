//! Frame-budgeted texture loading and eviction.
use macroquad::prelude::*;
use std::collections::HashMap;
#[derive(Default)]
pub struct Cache {
    textures: HashMap<(String, bool), (Option<Texture2D>, u64)>,
    tick: u64,
    loads: usize,
}
impl Cache {
    pub fn begin_frame(&mut self) {
        self.tick += 1;
        self.loads = 0;
    }
    pub fn get(
        &mut self,
        icon: &str,
        white: bool,
        load: impl FnOnce() -> Option<Texture2D>,
    ) -> Option<&Texture2D> {
        let key = (icon.to_owned(), white);
        if !self.textures.contains_key(&key) && self.loads < 2 {
            let texture = load();
            if self.textures.len() >= 128 {
                if let Some(oldest) = self
                    .textures
                    .iter()
                    .min_by_key(|(_, (_, tick))| *tick)
                    .map(|(key, _)| key.clone())
                {
                    self.textures.remove(&oldest);
                }
            }
            self.textures.insert(key.clone(), (texture, self.tick));
            self.loads += 1;
        }
        self.textures.get_mut(&key).and_then(|(texture, tick)| {
            *tick = self.tick;
            texture.as_ref()
        })
    }
}
