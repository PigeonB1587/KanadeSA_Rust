use std::{
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(in crate::gui) enum Encoder {
    #[default]
    Idle,
    Checking(Receiver<Result<String, &'static str>>),
    Ready(String),
    Failed(&'static str),
}
impl Encoder {
    pub fn checking(&self) -> bool {
        matches!(self, Self::Checking(_))
    }
    pub fn blocker(&self) -> Option<&'static str> {
        match self {
            Self::Ready(_) => None,
            Self::Idle | Self::Checking(_) => Some("正在检测 FFmpeg…"),
            Self::Failed(reason) => Some(reason),
        }
    }
    pub fn start(&mut self) {
        if self.checking() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        *self = match thread::Builder::new()
            .name("ffmpeg-version".into())
            .spawn(move || {
                let _ = tx.send(probe("ffmpeg"));
            }) {
            Ok(_) => Self::Checking(rx),
            Err(_) => Self::Failed("无法启动 FFmpeg 检测"),
        };
    }
    pub fn poll(&mut self, visible: bool) {
        if visible && matches!(self, Self::Idle) {
            self.start();
        }
        if let Self::Checking(rx) = self {
            *self = match rx.try_recv() {
                Ok(Ok(version)) => Self::Ready(version),
                Ok(Err(reason)) => Self::Failed(reason),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => Self::Failed("FFmpeg 检测中断"),
            };
        }
    }
}
fn probe(program: &str) -> Result<String, &'static str> {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .arg("-version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "未找到 FFmpeg，不支持 GIF 导出"
            } else {
                "FFmpeg 无法启动，GIF 导出不可用"
            }
        })?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err("FFmpeg 异常，GIF 导出不可用"),
            Ok(None) if start.elapsed() < Duration::from_secs(4) => {
                thread::sleep(Duration::from_millis(30))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("FFmpeg 检测超时，请重试");
            }
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|_| "无法读取 FFmpeg 版本")?;
    String::from_utf8_lossy(&out.stdout)
        .trim_start()
        .strip_prefix("ffmpeg version ")
        .and_then(|v| v.split_whitespace().next())
        .map(str::to_owned)
        .ok_or("无法识别 FFmpeg 版本")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_encoder_blocks_only_gif() {
        let mut encoder = Encoder::Failed(probe("./nonexistent-kanade-ffmpeg").unwrap_err());
        assert!(encoder.blocker().unwrap().contains("不支持 GIF"));
        let (tx, rx) = mpsc::channel();
        encoder = Encoder::Checking(rx);
        tx.send(Ok("7.1".into())).unwrap();
        encoder.poll(true);
        assert_eq!(encoder.blocker(), None);
    }
}
