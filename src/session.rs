use eframe::egui;
use openocd_flash_studio::{Bundle, Catalog};
use std::{
    collections::VecDeque,
    io::{self, BufRead, BufReader, Read},
    process::{Child, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread,
};
use tempfile::TempDir;

pub struct Session {
    child: Child,
    _dir: TempDir,
    lines: Receiver<String>,
    pub log: VecDeque<String>,
    pub status: String,
    pub active: bool,
}
fn reader(pipe: impl Read + Send + 'static, sender: Sender<String>, ctx: egui::Context) {
    thread::spawn(move || {
        for mut bytes in BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
            if sender
                .send(String::from_utf8_lossy(&bytes).into_owned())
                .is_err()
            {
                break;
            }
            ctx.request_repaint();
        }
    });
}
impl Session {
    pub fn start(job: &Bundle, catalog: &Catalog, ctx: &egui::Context) -> io::Result<Self> {
        let (dir, mut cmd) = job.invocation(catalog)?;
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let (tx, rx) = mpsc::channel();
        reader(child.stdout.take().unwrap(), tx.clone(), ctx.clone());
        reader(child.stderr.take().unwrap(), tx, ctx.clone());
        Ok(Self {
            child,
            _dir: dir,
            lines: rx,
            log: VecDeque::new(),
            status: "运行中".into(),
            active: true,
        })
    }
    pub fn poll(&mut self) {
        for line in self.lines.try_iter() {
            if self.log.len() >= 1500 {
                self.log.pop_front();
            }
            self.log.push_back(line);
        }
        if self.active {
            match self.child.try_wait() {
                Ok(Some(status)) => {
                    self.active = false;
                    self.status = format!("已退出 · {}", status.code().unwrap_or(-1));
                }
                Err(e) => {
                    self.status = e.to_string();
                }
                Ok(None) => {}
            }
        }
    }
    pub fn stop(&mut self) {
        if self.active
            && let Err(e) = self.child.kill()
        {
            self.status = e.to_string();
        }
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.active {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
