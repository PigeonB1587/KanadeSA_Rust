//! Native IME-capable input, using the same asynchronous API as phira.
use std::{
    io,
    sync::mpsc::{self, Receiver},
};

#[derive(Default)]
pub struct NativeInput {
    pending: Option<Receiver<io::Result<Option<String>>>>,
    ignored: bool,
}

impl NativeInput {
    pub fn active(&self) -> bool {
        !self.ignored && self.pending.is_some()
    }

    pub fn cancel(&mut self) {
        self.ignored = self.pending.is_some();
    }

    pub fn open_with(&mut self, title: &str, prompt: &str, text: &str) {
        if self.pending.is_some() {
            super::notifications::error("请先关闭上一个系统输入框");
            return;
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let result = inputbox::InputBox::new()
            .title(title)
            .prompt(prompt)
            .default_text(text)
            .show_async(move |result| {
                let _ = tx.send(result);
            });
        match result {
            Ok(()) => self.pending = Some(rx),
            Err(error) => super::notifications::error(format!("无法打开系统输入框 · {error}")),
        }
    }

    pub fn poll(&mut self) -> Option<String> {
        let result = self.pending.as_ref()?.try_recv();
        match result {
            Err(mpsc::TryRecvError::Empty) => None,
            result => {
                self.pending = None;
                if std::mem::take(&mut self.ignored) {
                    return None;
                }
                match result {
                    Ok(Ok(text)) => text,
                    Ok(Err(error)) => {
                        super::notifications::error(format!("输入失败 · {error}"));
                        None
                    }
                    Err(_) => {
                        super::notifications::error("系统输入框意外关闭");
                        None
                    }
                }
            }
        }
    }
}
