//! A single bounded decoder. Dropping the receiver releases a blocked sender at shutdown.
use super::{
    frame::{Frame, MOVE_ICON, Paint},
    icons,
};
use macroquad::prelude::*;
use std::{collections::HashMap, sync::mpsc};

enum Entry {
    Loading,
    Ready(Texture2D),
    Error,
}
pub(super) struct Cache {
    send: mpsc::SyncSender<String>,
    recv: mpsc::Receiver<(String, Result<Image, String>)>,
    entries: HashMap<String, (u64, Entry)>,
    generation: u64,
}
fn decode(key: &str) -> Result<Image, String> {
    let file = if let Some(icon) = key.strip_prefix('@') {
        icons::path(icon)
    } else {
        key.to_owned()
    };
    crate::assets::decode_png(file).or_else(|e| {
        if key.starts_with('@') {
            crate::assets::decode_png(icons::FALLBACK)
        } else {
            Err(e)
        }
    })
}
impl Cache {
    pub fn invalidate_thumbs(&mut self) {
        self.entries.retain(|k, _| !k.ends_with("thumbnail.png"));
    }
    pub fn new() -> std::io::Result<Self> {
        let (send, tasks) = mpsc::sync_channel::<String>(64);
        let (results, recv) = mpsc::sync_channel(8);
        // No shared mutable state. A panic closes the results channel and surfaces at pump().
        std::thread::Builder::new()
            .name("ui-images".into())
            .spawn(move || {
                for key in tasks {
                    let image = decode(&key);
                    if results.send((key, image)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            send,
            recv,
            entries: HashMap::new(),
            generation: 0,
        })
    }
    pub fn get(&self, key: &str) -> Option<&Texture2D> {
        match self.entries.get(key) {
            Some((_, Entry::Ready(t))) => Some(t),
            _ => None,
        }
    }
    pub fn pump(&mut self, f: &Frame, wardrobe: bool) -> Result<(), String> {
        self.generation += 1;
        for _ in 0..8 {
            let (key, image) = match self.recv.try_recv() {
                Ok(v) => v,
                Err(mpsc::TryRecvError::Empty) => break,
                Err(_) => return Err("Image decoder disconnected".into()),
            };
            let entry = match image {
                Ok(i) => Entry::Ready(Texture2D::from_image(&i)),
                Err(e) => {
                    tracing::warn!("{key}: {e}");
                    Entry::Error
                }
            };
            self.entries.insert(key, (self.generation, entry));
        }
        let background = wardrobe.then_some([
            "assets/ui/studio/UndergroundBGCustomize.png",
            "assets/ui/studio/UndergroundBGLab.png",
        ]);
        let keys = f.paint.iter().filter_map(|(_, p)| {
            if let Paint::Image(key, ..) = p {
                Some(key.as_str())
            } else {
                None
            }
        });
        let marker = f.move_marker.is_some().then_some(MOVE_ICON);
        for key in background.into_iter().flatten().chain(marker).chain(keys) {
            if let Some((n, _)) = self.entries.get_mut(key) {
                *n = self.generation;
                continue;
            }
            if self.send.try_send(key.to_owned()).is_ok() {
                self.entries
                    .insert(key.to_owned(), (self.generation, Entry::Loading));
            }
        }
        if self.entries.len() > 192 {
            self.entries
                .retain(|_, (n, e)| *n == self.generation || matches!(e, Entry::Loading));
        }
        Ok(())
    }
}
